#![cfg(target_os = "macos")]
//! A real offscreen render through the Metal backend: it must light the scene,
//! run every pass, keep the frame bit-for-bit reproducible and change when the
//! effect switches are turned off. Small on purpose so it stays fast.

use engine::gfx::*;
use engine::math::{Mat4, Vec3};
use std::sync::Arc;

fn quad(positions: [[f32; 3]; 4], normal: [f32; 3]) -> Arc<Mesh> {
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let verts = (0..4).map(|i| MeshVertex { position: positions[i], normal, uv: uvs[i] }).collect();
    Arc::new(Mesh::from_vertices(verts, vec![0, 1, 2, 0, 2, 3]))
}

fn luma(px: &[u8]) -> f32 {
    0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32
}

#[test]
fn metal_backend_renders_deferred_pbr_deterministically() {
    let mut renderer = match Renderer::new() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("skipping the Metal render test: {e}");
            return;
        }
    };
    assert_eq!(renderer.backend_name(), "metal");
    let target = renderer.create_target(128, 80).expect("target");

    // Four quads: floor, back wall, a mirror-like metal panel, an emissive strip.
    let floor = quad([[-4.0, 0.0, -4.0], [-4.0, 0.0, 4.0], [4.0, 0.0, 4.0], [4.0, 0.0, -4.0]], [0.0, 1.0, 0.0]);
    let wall = quad([[-4.0, 0.0, -2.0], [4.0, 0.0, -2.0], [4.0, 3.0, -2.0], [-4.0, 3.0, -2.0]], [0.0, 0.0, 1.0]);
    let metal = quad([[0.6, 0.4, -1.0], [1.8, 0.4, -1.0], [1.8, 1.6, -1.0], [0.6, 1.6, -1.0]], [0.0, 0.0, 1.0]);
    let strip = quad([[-2.0, 1.2, -1.98], [-1.0, 1.2, -1.98], [-1.0, 2.2, -1.98], [-2.0, 2.2, -1.98]], [0.0, 0.0, 1.0]);

    let m_floor = Arc::new(Material::new("floor").base_color_srgb(128, 120, 104).roughness(0.55));
    let m_wall = Arc::new(Material::new("wall").base_color_srgb(190, 182, 165).roughness(0.85));
    let m_metal = Arc::new(Material::new("metal").base_color([0.9, 0.9, 0.92]).metallic(1.0).roughness(0.18));
    let m_glow = Arc::new(Material::new("strip").base_color_srgb(40, 30, 20).emissive_srgb(255, 170, 90, 6.0).roughness(0.5));

    let mut scene = Scene::new();
    scene.add(floor, m_floor, Mat4::IDENTITY);
    scene.add(wall, m_wall, Mat4::IDENTITY);
    scene.add(metal, m_metal, Mat4::IDENTITY);
    scene.add(strip, m_glow, Mat4::IDENTITY);
    scene.add_light(
        Light::spot(Vec3::new(0.5, 2.6, 0.8), Vec3::new(0.0, 0.4, -1.5), [1.0, 0.86, 0.68], 40.0, 12.0, 18.0, 34.0).with_shadow(true),
    );
    scene.add_light(Light::point(Vec3::new(-2.0, 1.2, 0.5), [0.4, 0.6, 1.0], 6.0, 7.0));
    scene.add_light(Light::directional(Vec3::new(0.3, -1.0, 0.2), [0.3, 0.4, 0.6], 0.4));
    scene.add_particles(ParticleSystem::dust(Vec3::new(0.0, 1.2, 0.0), Vec3::new(2.5, 1.2, 2.5), 200, 5));
    scene.add_particles(ParticleSystem::embers(Vec3::new(1.0, 0.1, -0.8), Vec3::new(0.4, 0.1, 0.4), 40, 9));

    let cam = Camera::look_at(Vec3::new(0.0, 1.4, 3.2), Vec3::new(0.0, 0.7, -1.2), 60.0, 0.05, 100.0);
    let settings = FrameSettings { time: 1.25, shadow_resolution: 256, ..FrameSettings::default() };

    let stats = renderer.render(&scene, &cam, &settings, target).expect("render");
    assert_eq!(stats.draw_calls, 4);
    assert_eq!(stats.triangles, 8);
    assert_eq!(stats.lights, 3);
    assert_eq!(stats.shadow_maps, 1);
    assert_eq!(stats.particles, 240);
    assert!(stats.passes >= 12, "deferred pipeline runs its passes, got {}", stats.passes);

    let img = renderer.read_target(target).expect("readback");
    assert_eq!((img.width, img.height), (128, 80));
    assert_eq!(img.data.len(), 128 * 80 * 4);
    assert!(img.data.as_chunks::<4>().0.iter().all(|p| p[3] == 255), "alpha is opaque");
    let pixels = img.data.as_chunks::<4>().0;
    let mean = pixels.iter().map(|p| luma(p)).sum::<f32>() / pixels.len() as f32;
    let max = pixels.iter().map(|p| luma(p)).fold(0.0f32, f32::max);
    assert!(mean > 5.0 && max > 80.0, "the scene is lit and tonemapped: mean {mean:.2}, max {max:.2}");
    let unique: std::collections::BTreeSet<&[u8]> = pixels.iter().map(|p| &p[..3]).collect();
    assert!(unique.len() > 200, "shading, shadows, reflections and grade produce varied pixels: {}", unique.len());

    // Same inputs, same time, same pixels.
    let again = renderer.render(&scene, &cam, &settings, target).expect("second render");
    assert_eq!(again.particles, stats.particles);
    let img2 = renderer.read_target(target).expect("second readback");
    assert_eq!(img.data, img2.data, "the Metal backend must be deterministic for identical frames");

    // Turning the effect switches off must change the picture.
    let plain = FrameSettings {
        time: 1.25,
        shadow_resolution: 256,
        shadows: false,
        ssao: false,
        ssr: false,
        volumetric_fog: false,
        ..FrameSettings::default()
    };
    renderer.render(&scene, &cam, &plain, target).expect("plain render");
    let img3 = renderer.read_target(target).expect("third readback");
    assert_ne!(img.data, img3.data, "shadows/SSAO/SSR/fog contribute to the frame");
}

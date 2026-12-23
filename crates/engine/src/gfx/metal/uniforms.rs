//! Rust-side uniform layouts matching the MSL structs in `shaders/common.metal`.
//! Every field is a float4/uint4/float4x4 so the layouts are 16-byte aligned
//! and identical in Rust and MSL.

use super::super::frame::{FrameSettings, RenderFrame};
use super::super::scene::{Material, ParticleSystem};

/// Split a column-major 4x4 matrix into its four column vectors.
pub fn cols(m: &[f32; 16]) -> [[f32; 4]; 4] {
    [[m[0], m[1], m[2], m[3]], [m[4], m[5], m[6], m[7]], [m[8], m[9], m[10], m[11]], [m[12], m[13], m[14], m[15]]]
}

fn identity_cols() -> [[f32; 4]; 4] {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// Per-draw uniforms: model matrix and inverse-transpose normal matrix.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectU {
    pub model: [[f32; 4]; 4],
    pub n0: [f32; 4],
    pub n1: [f32; 4],
    pub n2: [f32; 4],
    pub pad: [f32; 4],
}

impl ObjectU {
    pub fn new(model: &[f32; 16], normal: &[f32; 9]) -> ObjectU {
        ObjectU {
            model: cols(model),
            n0: [normal[0], normal[1], normal[2], 0.0],
            n1: [normal[3], normal[4], normal[5], 0.0],
            n2: [normal[6], normal[7], normal[8], 0.0],
            pad: [0.0; 4],
        }
    }
}

/// Per-draw PBR material uniforms.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterialU {
    pub base_color: [f32; 4],
    pub emissive: [f32; 4],
    pub params: [f32; 4],
    pub uv: [f32; 4],
}

impl MaterialU {
    pub fn new(m: &Material) -> MaterialU {
        MaterialU {
            base_color: [m.base_color[0], m.base_color[1], m.base_color[2], 1.0],
            emissive: [
                m.emissive[0] * m.emissive_strength,
                m.emissive[1] * m.emissive_strength,
                m.emissive[2] * m.emissive_strength,
                m.normal_scale,
            ],
            params: [m.roughness, m.metallic, m.occlusion, 0.0],
            uv: [m.uv_scale[0], m.uv_scale[1], m.uv_offset[0], m.uv_offset[1]],
        }
    }
}

/// Uniforms of one separable bloom blur pass.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BlurU {
    pub src_texel: [f32; 2],
    pub dir: [f32; 2],
}

/// One particle field's parameters for the stateless particle kernel.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ParticleU {
    pub origin_effect: [f32; 4],
    pub extents_count: [f32; 4],
    pub color_size: [f32; 4],
    pub motion: [f32; 4],
    pub control: [f32; 4],
}

impl ParticleU {
    pub fn new(p: &ParticleSystem, time: f32, base_offset: u32) -> ParticleU {
        ParticleU {
            origin_effect: [p.origin.x as f32, p.origin.y as f32, p.origin.z as f32, p.effect as u32 as f32],
            extents_count: [p.extents.x as f32, p.extents.y as f32, p.extents.z as f32, p.count as f32],
            color_size: [p.color[0] * p.intensity, p.color[1] * p.intensity, p.color[2] * p.intensity, p.size],
            motion: [p.speed, p.lifetime, p.gravity, p.turbulence],
            control: [p.seed as f32, time, base_offset as f32, 0.0],
        }
    }
}

pub const FLAG_SHADOWS: u32 = 1;
pub const FLAG_SSAO: u32 = 2;
pub const FLAG_SSR: u32 = 4;
pub const FLAG_FOG: u32 = 8;

/// Per-frame uniforms shared by every pass (the camera, lighting, post settings
/// and the shadow matrices of the shadowed spot lights).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameU {
    pub inv_view_proj: [[f32; 4]; 4],
    pub view: [[f32; 4]; 4],
    pub inv_view: [[f32; 4]; 4],
    pub proj: [[f32; 4]; 4],
    pub eye_time: [f32; 4],
    pub cam_right: [f32; 4],
    pub cam_up: [f32; 4],
    pub viewport: [f32; 4],
    pub ambient_sky: [f32; 4],
    pub ambient_ground: [f32; 4],
    pub fog: [f32; 4],
    pub background: [f32; 4],
    pub post: [f32; 4],
    pub grade: [f32; 4],
    pub ssr_ssao: [f32; 4],
    pub shadow_info: [f32; 4],
    pub counts: [u32; 4],
    pub counts2: [u32; 4],
    pub shadow_vp: [[[f32; 4]; 4]; 4],
    pub shadow_light: [[f32; 4]; 4],
    pub shadow_dir: [[f32; 4]; 4],
    pub shadow_color: [[f32; 4]; 4],
}

impl FrameU {
    pub fn new(frame: &RenderFrame<'_>, shadow_res: u32) -> FrameU {
        let cam = &frame.camera;
        let settings: &FrameSettings = frame.settings;
        let env = &settings.environment;
        let post = &settings.post;
        let lights = &frame.lights;
        let shadow_count = lights.shadows.len().min(4);
        let shadows_on = settings.shadows && shadow_count > 0;
        let ssao_on = settings.ssao && post.ssao_intensity > 0.0;
        let ssr_on = settings.ssr && post.ssr_intensity > 0.0;
        let fog_on = settings.volumetric_fog && env.fog_density > 0.0;
        let flags = (if shadows_on { FLAG_SHADOWS } else { 0 })
            | (if ssao_on { FLAG_SSAO } else { 0 })
            | (if ssr_on { FLAG_SSR } else { 0 })
            | (if fog_on { FLAG_FOG } else { 0 });

        let mut shadow_vp = [identity_cols(); 4];
        let mut shadow_light = [[0.0f32; 4]; 4];
        let mut shadow_dir = [[0.0f32; 4]; 4];
        let mut shadow_color = [[0.0f32; 4]; 4];
        for (slot, sh) in lights.shadows.iter().take(4).enumerate() {
            shadow_vp[slot] = cols(&sh.view_proj);
            if let Some(l) = lights.local.get(sh.light_index) {
                shadow_light[slot] = [sh.eye[0], sh.eye[1], sh.eye[2], l.pos_radius[3]];
                shadow_dir[slot] = [l.dir_outer[0], l.dir_outer[1], l.dir_outer[2], l.dir_outer[3]];
                shadow_color[slot] = [l.color_intensity[0], l.color_intensity[1], l.color_intensity[2], l.spot_shadow[0]];
            }
        }
        let inv_w = if frame.width > 0 { 1.0 / frame.width as f32 } else { 0.0 };
        let inv_h = if frame.height > 0 { 1.0 / frame.height as f32 } else { 0.0 };
        let shadow_res_f = shadow_res.max(1) as f32;
        FrameU {
            inv_view_proj: cols(&cam.inv_view_proj),
            view: cols(&cam.view),
            inv_view: cols(&cam.inv_view),
            proj: cols(&cam.proj),
            eye_time: [cam.eye[0], cam.eye[1], cam.eye[2], settings.time],
            cam_right: [cam.right[0], cam.right[1], cam.right[2], cam.tan_half_fov],
            cam_up: [cam.up[0], cam.up[1], cam.up[2], cam.aspect],
            viewport: [frame.width as f32, frame.height as f32, inv_w, inv_h],
            ambient_sky: [env.ambient_sky[0], env.ambient_sky[1], env.ambient_sky[2], env.ambient_intensity],
            ambient_ground: [env.ambient_ground[0], env.ambient_ground[1], env.ambient_ground[2], 0.0],
            fog: [env.fog_color[0], env.fog_color[1], env.fog_color[2], env.fog_density],
            background: [env.background[0], env.background[1], env.background[2], env.fog_anisotropy],
            post: [post.exposure, post.bloom_intensity, post.bloom_threshold, post.vignette],
            grade: [post.contrast, post.saturation, post.temperature, env.fog_max_distance],
            ssr_ssao: [post.ssr_intensity, post.ssao_radius, post.ssao_intensity, 0.0],
            shadow_info: [1.0 / shadow_res_f, shadow_res_f, cam.near, cam.far],
            counts: [frame.tiles_x, frame.tiles_y, lights.local.len() as u32, lights.suns.len() as u32],
            counts2: [shadow_count as u32, frame.width, frame.height, flags],
            shadow_vp,
            shadow_light,
            shadow_dir,
            shadow_color,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::scene::{Light, Scene};
    use crate::gfx::{Camera, FrameSettings};
    use crate::math::Vec3;

    #[test]
    fn uniform_layouts_match_the_shader_field_widths() {
        // 4 col-major matrices (256) + 12 float4s (192) + 2 uint4s (32) + 4 shadow matrices (256) + 12 shadow float4s (192)
        assert_eq!(std::mem::size_of::<FrameU>(), 256 + 192 + 32 + 256 + 192);
        assert_eq!(std::mem::size_of::<ObjectU>(), 128);
        assert_eq!(std::mem::size_of::<MaterialU>(), 64);
        assert_eq!(std::mem::size_of::<BlurU>(), 16);
        assert_eq!(std::mem::size_of::<ParticleU>(), 80);
    }

    #[test]
    fn frame_uniforms_carry_shadow_slots_and_feature_flags() {
        let mut scene = Scene::new();
        scene.add_light(Light::spot(Vec3::new(0.0, 2.0, 0.0), Vec3::ZERO, [1.0, 0.8, 0.6], 8.0, 10.0, 15.0, 30.0).with_shadow(true));
        scene.add_light(Light::point(Vec3::new(1.0, 1.0, 0.0), [0.5, 0.5, 1.0], 3.0, 6.0));
        let settings = FrameSettings::default();
        let cam = Camera::look_at(Vec3::new(0.0, 1.0, 4.0), Vec3::ZERO, 60.0, 0.1, 100.0);
        let f = scene.prepare(&cam, &settings, 160, 90);
        let u = FrameU::new(&f, 512);
        assert_eq!(u.counts[0], 10);
        assert_eq!(u.counts[1], 6);
        assert_eq!(u.counts[2], 2);
        assert_eq!(u.counts2[0], 1);
        assert_eq!(u.counts2[1], 160);
        assert_eq!(u.counts2[2], 90);
        assert_eq!(u.counts2[3] & FLAG_SHADOWS, FLAG_SHADOWS);
        assert_eq!(u.counts2[3] & FLAG_SSAO, FLAG_SSAO);
        assert_eq!(u.counts2[3] & FLAG_SSR, FLAG_SSR);
        assert_eq!(u.counts2[3] & FLAG_FOG, FLAG_FOG);
        assert_eq!(u.shadow_light[0], [0.0, 2.0, 0.0, 10.0]);
        assert!((u.shadow_color[0][0] - 8.0).abs() < 1e-6);
        let cos_outer = crate::dmath::DMath::dcos(30.0f64.to_radians()) as f32;
        assert!((u.shadow_dir[0][3] - cos_outer).abs() < 1e-4);
        assert!((u.shadow_info[0] - 1.0 / 512.0).abs() < 1e-7);
        let off = FrameSettings { shadows: false, ssr: false, ..FrameSettings::default() };
        let f2 = scene.prepare(&cam, &off, 160, 90);
        let u2 = FrameU::new(&f2, 512);
        assert_eq!(u2.counts2[3] & FLAG_SHADOWS, 0);
        assert_eq!(u2.counts2[3] & FLAG_SSR, 0);
        assert_eq!(u2.counts2[3] & FLAG_SSAO, FLAG_SSAO);
    }
}

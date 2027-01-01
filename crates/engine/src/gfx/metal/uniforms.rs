//! Rust-side uniform layouts matching the MSL structs in `shaders/common.metal`.
//! Every field is a float4/uint4/float4x4 so the layouts are 16-byte aligned
//! and identical in Rust and MSL.

use super::super::frame::{FrameSettings, FrameStyle, RenderFrame, ToneCurve};
use super::super::scene::{BlendMode, CullMode, Material, MaterialPatch, ParticleSystem, ShadingModel};

/// Split a column-major 4x4 matrix into its four column vectors.
pub fn cols(m: &[f32; 16]) -> [[f32; 4]; 4] {
    [[m[0], m[1], m[2], m[3]], [m[4], m[5], m[6], m[7]], [m[8], m[9], m[10], m[11]], [m[12], m[13], m[14], m[15]]]
}

fn identity_cols() -> [[f32; 4]; 4] {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// Per-draw uniforms: model matrix, inverse-transpose normal matrix, legacy
/// wear-by-use and sprite anchor/rotation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectU {
    pub model: [[f32; 4]; 4],
    pub n0: [f32; 4],
    pub n1: [f32; 4],
    pub n2: [f32; 4],
    /// Legacy use_wear: x handled, y chips, z floor height, w instance-wear flag.
    pub pad: [f32; 4],
    /// Legacy sprite: xy centre in 0..1, z rotation.
    pub sprite: [f32; 4],
}

impl ObjectU {
    pub fn new(model: &[f32; 16], normal: &[f32; 9], use_wear: [f32; 4], sprite: [f32; 4]) -> ObjectU {
        ObjectU {
            model: cols(model),
            n0: [normal[0], normal[1], normal[2], 0.0],
            n1: [normal[3], normal[4], normal[5], 0.0],
            n2: [normal[6], normal[7], normal[8], 0.0],
            pad: use_wear,
            sprite,
        }
    }
}

/// Per-draw PBR material uniforms (the first four vectors) followed by the
/// legacy-compatible surface state and patch parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterialU {
    pub base_color: [f32; 4],
    pub emissive: [f32; 4],
    pub params: [f32; 4],
    pub uv: [f32; 4],
    pub specular: [f32; 4],
    pub map_t0: [f32; 4],
    pub map_t1: [f32; 4],
    pub misc: [f32; 4],
    pub arch: [f32; 4],
    pub patch: [[f32; 4]; 4],
    pub surf: [f32; 4],
    pub sprite: [f32; 4],
    pub flags0: [f32; 4],
    pub portal: [[f32; 4]; 4],
    pub bits: [u32; 4],
    pub flags1: [u32; 4],
    /// x clearcoat, y clearcoat roughness, z/w free.
    pub coat: [f32; 4],
}

impl MaterialU {
    /// Uniforms of a PBR material (the four PBR vectors; the rest stay zero).
    pub fn new(m: &Material) -> MaterialU {
        let mut u = MaterialU::zero();
        u.base_color = [m.base_color[0], m.base_color[1], m.base_color[2], 1.0];
        u.emissive =
            [m.emissive[0] * m.emissive_strength, m.emissive[1] * m.emissive_strength, m.emissive[2] * m.emissive_strength, m.normal_scale];
        u.params = [m.roughness, m.metallic, m.occlusion, if m.water_wave { 1.0 } else { 0.0 }];
        u.coat = [m.clearcoat.clamp(0.0, 1.0), m.clearcoat_roughness.clamp(0.045, 1.0), 0.0, 0.0];
        u.uv = [m.uv_scale[0], m.uv_scale[1], m.uv_offset[0], m.uv_offset[1]];
        if m.detail_map.is_some() {
            u.map_t1 = [m.detail_scale, m.detail_strength, 0.0, 0.0];
        }
        // a thing modelled of coloured parts draws its per-vertex colours
        u.map_t1[2] = if m.vertex_colors { 1.0 } else { 0.0 };
        if let Some(w) = &m.water {
            // the water pass reads them: misc (ior, the caustic's repeat and
            // strength, the scatter's share), surf (absorption, a caustic map),
            // specular (the scattered colour)
            u.misc = [w.ior, w.caustic_repeat, w.caustic_strength, w.scatter_amount];
            u.surf = [w.absorption[0], w.absorption[1], w.absorption[2], if w.caustic.is_some() { 1.0 } else { 0.0 }];
            u.specular = [w.scatter[0], w.scatter[1], w.scatter[2], 1.0];
        }
        u
    }

    pub fn zero() -> MaterialU {
        MaterialU {
            base_color: [0.0; 4],
            emissive: [0.0; 4],
            params: [0.0; 4],
            uv: [0.0; 4],
            specular: [0.0; 4],
            map_t0: [0.0; 4],
            map_t1: [0.0; 4],
            misc: [0.0; 4],
            arch: [0.0; 4],
            patch: [[0.0; 4]; 4],
            surf: [0.0; 4],
            sprite: [0.0; 4],
            flags0: [0.0; 4],
            portal: [[0.0; 4]; 4],
            bits: [0; 4],
            flags1: [0; 4],
            coat: [0.0; 4],
        }
    }

    /// Uniforms of a legacy-compatible material. `slot` is its index in the
    /// frame material table read by the deferred lighting pass.
    pub fn from_material(m: &Material, slot: u32) -> MaterialU {
        let mut u = MaterialU::zero();
        u.base_color = [m.base_color[0], m.base_color[1], m.base_color[2], m.opacity];
        u.emissive = [m.emissive[0] * m.emissive_strength, m.emissive[1] * m.emissive_strength, m.emissive[2] * m.emissive_strength, 0.0];
        u.params = [m.roughness, m.metallic, m.occlusion, 0.0];
        u.uv = [m.uv_scale[0], m.uv_scale[1], m.uv_offset[0], m.uv_offset[1]];
        u.specular = [m.specular[0], m.specular[1], m.specular[2], m.shininess.max(1e-4)];
        u.map_t0 = [m.map_uv0[0], m.map_uv0[1], m.map_uv0[2], 0.0];
        u.map_t1 = [m.map_uv1[0], m.map_uv1[1], m.map_uv1[2], 0.0];
        u.misc = [m.alpha_test, m.size, m.bump_scale, if m.flip_y { 1.0 } else { 0.0 }];
        u.arch = m.arch;
        let mut bits = 0u32;
        if m.base_color_map.is_some() {
            bits |= 1 << 0;
        }
        if m.has_bump && m.bump_map.is_some() {
            bits |= 1 << 1;
        }
        if m.flip_y {
            bits |= 1 << 2;
        }
        if m.use_fog {
            bits |= 1 << 3;
        }
        if !m.transparent && matches!(m.blending, BlendMode::None) {
            bits |= 1 << 4;
        }
        if m.alpha_test > 0.0 {
            bits |= 1 << 5;
        }
        if matches!(m.cull, CullMode::None) {
            bits |= 1 << 6;
        }
        if matches!(m.cull, CullMode::Front) {
            bits |= 1 << 7;
        }
        if m.flat_shading {
            bits |= 1 << 8;
        }
        if m.wear > 0.0 && matches!(m.shading, ShadingModel::Lambert | ShadingModel::Phong) {
            bits |= 1 << 9;
        }
        if m.size_attenuation {
            bits |= 1 << 13;
        }
        if m.portal.is_some() {
            bits |= 1 << 15;
        }
        let shading = match m.shading {
            ShadingModel::Pbr => 0.0,
            ShadingModel::Unlit => 1.0,
            ShadingModel::Lambert => 2.0,
            ShadingModel::Phong => 3.0,
            ShadingModel::Sprite => 4.0,
            ShadingModel::Points => 5.0,
            ShadingModel::Line => 6.0,
        };
        let patch_id = match &m.patch {
            MaterialPatch::None => 0.0,
            MaterialPatch::ArchUv { detail, .. } => {
                if let Some(d) = detail {
                    u.patch[0] = [1.0 / d.metres.max(1e-3), d.tint, d.relief, 0.0];
                }
                1.0
            }
            MaterialPatch::SkinDetail { scale, shine, cavity } => {
                u.patch[0] = [*scale, *shine, *cavity, 0.0];
                2.0
            }
            MaterialPatch::SmilerEye => 3.0,
            MaterialPatch::WatcherSheet { scale } => {
                u.patch[0] = [*scale, 1.0, 0.0, 0.0];
                4.0
            }
            MaterialPatch::Shadow { edge } => {
                u.patch[0] = [m.patch_params[0], m.patch_params[1], 0.0, 0.0];
                if *edge { 6.0 } else { 5.0 }
            }
            MaterialPatch::Stairwell { .. } => 7.0,
            MaterialPatch::WindowView => {
                for i in 0..4 {
                    u.patch[i] = [m.patch_params[i * 4], m.patch_params[i * 4 + 1], m.patch_params[i * 4 + 2], m.patch_params[i * 4 + 3]];
                }
                8.0
            }
            MaterialPatch::Glass => {
                for i in 0..4 {
                    u.patch[i] = [m.patch_params[i * 4], m.patch_params[i * 4 + 1], m.patch_params[i * 4 + 2], m.patch_params[i * 4 + 3]];
                }
                9.0
            }
        };
        // water seen through, in the legacy forward pass: patch[0].x flags it,
        // patch[0].y the index of refraction, patch[1] the absorption and patch[2]
        // the scattered colour and its share
        if let Some(w) = &m.water {
            u.patch[0] = [1.0, w.ior, 0.0, 0.0];
            u.patch[1] = [w.absorption[0], w.absorption[1], w.absorption[2], w.scatter_amount];
            u.patch[2] = [w.scatter[0], w.scatter[1], w.scatter[2], 0.0];
        }
        u.surf = [m.wear, if m.tone_mapped { 1.0 } else { 0.0 }, m.wear_use, 0.0];
        u.flags0 = [shading, patch_id, 0.0, 0.0];
        if let Some(p) = &m.portal {
            for i in 0..4 {
                u.portal[i] = [p[i * 4], p[i * 4 + 1], p[i * 4 + 2], p[i * 4 + 3]];
            }
        }
        u.bits = [bits, 0, 0, 0];
        u.flags1 = [slot, 0, 0, 0];
        u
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
pub const FLAG_LEGACY: u32 = 16;

/// Per-frame uniforms shared by every pass (the camera, lighting, post settings,
/// the shadow matrices of the shadowed spot lights and the legacy style's
/// light map, grade filter and material table count).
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
    pub ambient_extra: [f32; 4],
    pub hemi_dir: [f32; 4],
    pub ll_grid: [f32; 4],
    pub ll_amb: [f32; 4],
    pub ll_sky: [f32; 4],
    pub ll_gnd: [f32; 4],
    pub ll_fog_lit: [f32; 4],
    pub ll_params: [f32; 4],
    pub ll_look: [f32; 4],
    pub style: [f32; 4],
    pub filter_n: [f32; 4],
    pub filter_m: [[f32; 4]; 12],
    /// The caustic webs' world repeats, a slot a component.
    pub caustic_rep: [f32; 4],
    /// A planar reflection of the frame: x on (1) or off, y how far a ripple
    /// bends its sample on the screen.
    pub planar: [f32; 4],
    /// The room probe: its scale (0: none, the hemisphere stands in).
    pub probe: [f32; 4],
    /// The water's phase in turns (`x`: a wave-packed surface's parts are
    /// blended by it in the vertex stage) and its ripples' drift in uv a
    /// second (`yz`).
    pub water: [f32; 4],
    /// Ripples on the water (x, z, age, amplitude), eight at most; a zero
    /// amplitude is none.
    pub ripples: [[f32; 4]; 8],
}

impl FrameU {
    pub fn new(frame: &RenderFrame<'_>, shadow_res: u32) -> FrameU {
        Self::new_full(frame, shadow_res)
    }

    /// The frame's uniforms under another camera at another size: the mirrored
    /// camera of a planar reflection, at half resolution.
    pub fn for_camera(frame: &RenderFrame<'_>, shadow_res: u32, cam: &super::super::frame::CameraFrame, width: u32, height: u32) -> FrameU {
        let mut u = FrameU::new_full(frame, shadow_res);
        u.view = cols(&cam.view);
        u.inv_view = cols(&cam.inv_view);
        u.proj = cols(&cam.proj);
        u.inv_view_proj = cols(&cam.inv_view_proj);
        u.eye_time = [cam.eye[0], cam.eye[1], cam.eye[2], frame.settings.time];
        u.cam_right = [cam.right[0], cam.right[1], cam.right[2], cam.tan_half_fov];
        u.cam_up = [cam.up[0], cam.up[1], cam.up[2], cam.aspect];
        let (inv_w, inv_h) = (1.0 / width.max(1) as f32, 1.0 / height.max(1) as f32);
        u.viewport = [width as f32, height as f32, inv_w, inv_h];
        let tiles_x = width.div_ceil(super::super::frame::TILE_SIZE).max(1);
        let tiles_y = height.div_ceil(super::super::frame::TILE_SIZE).max(1);
        u.counts[0] = tiles_x;
        u.counts[1] = tiles_y;
        u.counts2[1] = width;
        u.counts2[2] = height;
        u.counts2[3] &= !FLAG_SSAO;
        u
    }

    fn new_full(frame: &RenderFrame<'_>, shadow_res: u32) -> FrameU {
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
        let legacy = settings.style == FrameStyle::Legacy;
        let flags = (if shadows_on { FLAG_SHADOWS } else { 0 })
            | (if ssao_on { FLAG_SSAO } else { 0 })
            | (if ssr_on { FLAG_SSR } else { 0 })
            | (if fog_on { FLAG_FOG } else { 0 })
            | (if legacy { FLAG_LEGACY } else { 0 });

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

        let (ll_grid, ll_amb, ll_sky, ll_gnd, ll_fog_lit, ll_params, ll_look) = match &env.light_map {
            Some(lm) => (
                lm.grid,
                [lm.amb_d[0], lm.amb_d[1], lm.amb_d[2], 0.0],
                [lm.sky_d[0], lm.sky_d[1], lm.sky_d[2], 0.0],
                [lm.gnd_d[0], lm.gnd_d[1], lm.gnd_d[2], 0.0],
                [lm.fog_lit[0], lm.fog_lit[1], lm.fog_lit[2], 0.0],
                [if lm.on { 1.0 } else { 0.0 }, lm.scale, lm.fog_ratio, if lm.floor_gaps { 1.0 } else { 0.0 }],
                [lm.floor_occlusion, lm.corner_occlusion, lm.floor_base, lm.floor_step],
            ),
            None => ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]),
        };

        let mut filter_m = [[0.0f32; 4]; 12];
        let nf = settings.scene_filter.len().min(4);
        for (k, m) in settings.scene_filter.iter().take(4).enumerate() {
            for r in 0..3 {
                filter_m[k * 3 + r] = [m[r * 4], m[r * 4 + 1], m[r * 4 + 2], m[r * 4 + 3]];
            }
        }
        let mut caustic_rep = [1.0f32; 4];
        for (k, (_, rep)) in frame.lights.caustics.iter().enumerate().take(4) {
            caustic_rep[k] = rep.max(0.01);
        }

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
            shadow_info: [1.0 / shadow_res_f, frame.settings.shadow_softness, cam.near, cam.far],
            counts: [frame.tiles_x, frame.tiles_y, lights.local.len() as u32, lights.suns.len() as u32],
            counts2: [shadow_count as u32, frame.width, frame.height, flags],
            shadow_vp,
            shadow_light,
            shadow_dir,
            shadow_color,
            ambient_extra: [env.ambient[0], env.ambient[1], env.ambient[2], 0.0],
            hemi_dir: [env.hemisphere_dir[0], env.hemisphere_dir[1], env.hemisphere_dir[2], 0.0],
            ll_grid,
            ll_amb,
            ll_sky,
            ll_gnd,
            ll_fog_lit,
            ll_params,
            ll_look,
            // (style.z carries the post's film grain: a free slot, where growing the
            // struct by a row hung the GPU in a set's probe bake)
            style: [
                if legacy { 1.0 } else { 0.0 },
                frame.materials.len() as f32,
                post.grain,
                match post.tone {
                    ToneCurve::Aces => 0.0,
                    ToneCurve::AgX => 1.0,
                },
            ],
            filter_n: [nf as f32, 0.0, 0.0, 0.0],
            filter_m,
            caustic_rep,
            // (a water surface takes the mirror only where it lies on the plane: a
            // still sheet above it would mirror the wrong place)
            planar: [if settings.planar.is_some() { 1.0 } else { 0.0 }, 0.16, settings.planar.map_or(0.0, |p| -p[3] / p[1]), 0.0],
            probe: [settings.probe.as_ref().map_or(0.0, |(_, s)| *s), 0.0, 0.0, 0.0],
            water: [settings.water_phase, settings.water_drift[0], settings.water_drift[1], 0.0],
            ripples: {
                let mut r = [[0.0f32; 4]; 8];
                for (k, v) in settings.ripples.iter().take(8).enumerate() {
                    r[k] = *v;
                }
                r
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::frame::GpuLight as FrameLight;
    use crate::gfx::scene::{Light, MaterialPatch, Scene};
    use crate::gfx::{Camera, FrameSettings};
    use crate::math::Vec3;

    #[test]
    fn uniform_layouts_match_the_shader_field_widths() {
        // 4 col-major matrices (256) + 12 float4s (192) + 2 uint4s (32) + 4 shadow
        // matrices (256) + 12 shadow float4s (192) + 11 float4s and 12 filter rows
        // (176 + 192 = 368) + the caustic repeats and the planar flag (32) = 1328.
        assert_eq!(std::mem::size_of::<FrameU>(), 1488);
        assert_eq!(std::mem::size_of::<ObjectU>(), 144);
        assert_eq!(std::mem::size_of::<MaterialU>(), 368);
        assert_eq!(std::mem::size_of::<BlurU>(), 16);
        assert_eq!(std::mem::size_of::<ParticleU>(), 80);
        assert_eq!(std::mem::size_of::<FrameLight>(), 80);
    }

    #[test]
    fn the_coat_rides_in_the_material_uniform() {
        let plain = MaterialU::new(&Material::new("plain"));
        assert_eq!(plain.coat, [0.0, 0.08, 0.0, 0.0]);
        let glazed = MaterialU::new(&Material::new("glazed").clearcoat(0.55, 0.14));
        assert_eq!(glazed.coat[0], 0.55);
        assert!((glazed.coat[1] - 0.14).abs() < 1e-6);
        // a legacy material leaves it zero
        assert_eq!(MaterialU::from_material(&Material::new("legacy").clearcoat(1.0, 0.1), 0).coat, [0.0; 4]);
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
        assert_eq!(u.counts2[3] & FLAG_LEGACY, 0);
        assert_eq!(u.style[0], 0.0);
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

    #[test]
    fn legacy_uniforms_fill_light_map_filter_and_material_bits() {
        let mut m = Material::new("glass");
        m.shading = ShadingModel::Phong;
        m.transparent = true;
        m.blending = BlendMode::Normal;
        m.use_fog = true;
        m.flip_y = true;
        m.base_color_map = Some(std::sync::Arc::new(crate::gfx::Texture::rgba8(1, 1, vec![255; 4], false)));
        m.patch = MaterialPatch::Glass;
        m.patch_params[0] = 0.13;
        let mu = MaterialU::from_material(&m, 7);
        assert_eq!(mu.flags0[0], 3.0);
        assert_eq!(mu.flags0[1], 9.0);
        assert_eq!(mu.flags1[0], 7);
        assert_eq!(mu.bits[0] & (1 << 0), 1 << 0);
        assert_eq!(mu.bits[0] & (1 << 2), 1 << 2);
        assert_eq!(mu.bits[0] & (1 << 3), 1 << 3);
        assert_eq!(mu.bits[0] & (1 << 4), 0);
        assert!((mu.patch[0][0] - 0.13).abs() < 1e-6);
        let pbr = MaterialU::new(&crate::gfx::Material::new("pbr"));
        assert_eq!(pbr.bits[0], 0);
        assert_eq!(pbr.flags0[0], 0.0);
    }
}

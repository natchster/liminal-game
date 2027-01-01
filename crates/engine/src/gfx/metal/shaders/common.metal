#include <metal_stdlib>
using namespace metal;

constant float PI_F = 3.14159265358979323846;
// Keep in step with gfx::frame::{MAX_LIGHTS_PER_TILE, TILE_STRIDE}.
constant uint MAX_TILE_LIGHTS = 96u;
constant uint TILE_STRIDE = 97u;

struct FrameU {
    float4x4 inv_view_proj;
    float4x4 view;
    float4x4 inv_view;
    float4x4 proj;
    float4 eye_time;
    float4 cam_right;
    float4 cam_up;
    float4 viewport;
    float4 ambient_sky;
    float4 ambient_ground;
    float4 fog;
    float4 background;
    float4 post;
    float4 grade;
    float4 ssr_ssao;
    float4 shadow_info;
    uint4 counts;
    uint4 counts2;
    float4x4 shadow_vp[4];
    float4 shadow_light[4];
    float4 shadow_dir[4];
    float4 shadow_color[4];
    float4 ambient_extra;
    float4 hemi_dir;
    float4 ll_grid;
    float4 ll_amb;
    float4 ll_sky;
    float4 ll_gnd;
    float4 ll_fog_lit;
    float4 ll_params;
    float4 ll_look;
    float4 style;
    float4 filter_n;
    float4 filter_m[12];
    float4 caustic_rep;
    float4 probe;
    float4 planar;
    float4 water;
    float4 ripples[8];
};

struct ObjectU {
    float4x4 model;
    float4 n0;
    float4 n1;
    float4 n2;
    float4 pad;
    float4 sprite;
};

struct MaterialU {
    float4 base_color;
    float4 emissive;
    float4 params;
    float4 uv;
    float4 specular;
    float4 map_t0;
    float4 map_t1;
    float4 misc;
    float4 arch;
    float4 patch[4];
    float4 surf;
    float4 sprite;
    float4 flags0;
    float4 waterline;
    float4 portal[4];
    uint4 bits;
    uint4 flags1;
};

struct GpuLight {
    float4 pos_radius;
    float4 color_intensity;
    float4 dir_outer;
    float4 spot_shadow;
    float4 extra;
};

struct GpuSun {
    float4 dir;
    float4 color_intensity;
};

struct FsIn {
    float4 pos [[position]];
    float2 uv;
};

vertex FsIn fullscreen_vs(uint vid [[vertex_id]]) {
    float2 uv = float2(float((vid << 1) & 2u), float(vid & 2u));
    FsIn o;
    o.pos = float4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    o.uv = uv;
    return o;
}

static inline float3 world_from_uv_depth(float4x4 ivp, float2 uv, float depth) {
    float4 ndc = float4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, depth, 1.0);
    float4 w = ivp * ndc;
    return w.xyz / w.w;
}

static inline uint hash_u32(uint x) {
    x ^= x >> 16;
    x *= 0x7feb352dU;
    x ^= x >> 15;
    x *= 0x846ca68bU;
    x ^= x >> 16;
    return x;
}

static inline float hash_f(uint i, uint seed, uint k) {
    uint h = hash_u32(i * 0x9e3779b9U + seed * 0x85ebca6bU + k * 0xc2b2ae35U);
    return float(h & 0xffffffU) / float(0x1000000U);
}

static inline float interleaved_gradient_noise(float2 pixel) {
    return fract(52.9829189 * fract(dot(pixel, float2(0.06711056, 0.00583715))));
}

static inline float distribution_ggx(float NdotH, float a) {
    float a2 = a * a;
    float d = NdotH * NdotH * (a2 - 1.0) + 1.0;
    return a2 / (PI_F * d * d + 1e-7);
}

static inline float visibility_smith(float NdotV, float NdotL, float a) {
    float a2 = a * a;
    float gv = NdotL * sqrt(NdotV * NdotV * (1.0 - a2) + a2);
    float gl = NdotV * sqrt(NdotL * NdotL * (1.0 - a2) + a2);
    return 0.5 / max(gv + gl, 1e-5);
}

static inline float3 fresnel_schlick(float cos_t, float3 f0) {
    return f0 + (1.0 - f0) * pow(1.0 - cos_t, 5.0);
}

static inline float3 shade_direct(float3 N, float3 V, float3 L, float3 radiance, float3 albedo, float roughness, float metallic, float3 f0) {
    float NdotL = max(dot(N, L), 0.0);
    if (NdotL <= 0.0) return float3(0.0);
    float3 H = normalize(V + L);
    float NdotV = max(dot(N, V), 1e-4);
    float NdotH = max(dot(N, H), 0.0);
    float VdotH = max(dot(V, H), 0.0);
    float a = roughness * roughness;
    float D = distribution_ggx(NdotH, a);
    float Vis = visibility_smith(NdotV, NdotL, a);
    float3 F = fresnel_schlick(VdotH, f0);
    float3 spec = D * Vis * F;
    float3 kd = (1.0 - F) * (1.0 - metallic);
    return (kd * albedo / PI_F + spec) * radiance * NdotL;
}

static inline float3 env_color(float3 d, float3 sky, float3 ground, float3 fogc) {
    float t = saturate(d.y * 0.5 + 0.5);
    float3 c = mix(ground, sky, smoothstep(0.0, 1.0, t));
    c += fogc * 0.7 * exp(-abs(d.y) * 5.0);
    return c;
}

// `softness` is how far the taps spread in texels (FrameSettings::shadow_softness).
static inline float sample_shadow_map(int slot, float3 P, float4x4 vp, float texel, float softness, depth2d<float> s0, depth2d<float> s1, depth2d<float> s2, depth2d<float> s3, sampler cmp, float bias) {
    float4 sc = vp * float4(P, 1.0);
    if (sc.w <= 0.0) return 1.0;
    float3 ndc = sc.xyz / sc.w;
    float2 uv = float2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    float z = ndc.z;
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || z < 0.0 || z > 1.0) return 1.0;
    float sum = 0.0;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            float2 u = uv + float2(float(x), float(y)) * texel * softness;
            float ref = z - bias;
            float d;
            if (slot == 0) d = s0.sample_compare(cmp, u, ref);
            else if (slot == 1) d = s1.sample_compare(cmp, u, ref);
            else if (slot == 2) d = s2.sample_compare(cmp, u, ref);
            else d = s3.sample_compare(cmp, u, ref);
            sum += d;
        }
    }
    return sum / 9.0;
}


/// Value noise on a plane, for the shader-drawn waterline's wander and mottle.
static inline float wl_hash(float2 p, float seed) {
    return fract(sin(dot(p + seed, float2(127.1, 311.7))) * 43758.5453);
}

static inline float wl_noise(float2 p, float seed) {
    float2 i = floor(p);
    float2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float a = wl_hash(i, seed), b = wl_hash(i + float2(1.0, 0.0), seed);
    float c = wl_hash(i + float2(0.0, 1.0), seed), d = wl_hash(i + float2(1.0, 1.0), seed);
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

struct ParticleOut {
    float4 pos_size;
    float4 color;
};

struct ParticleU {
    float4 origin_effect;
    float4 extents_count;
    float4 color_size;
    float4 motion;
    float4 control;
};

kernel void particle_gen(uint gid [[thread_position_in_grid]], constant ParticleU& p [[buffer(0)]], device ParticleOut* out [[buffer(1)]]) {
    uint count = uint(p.extents_count.w);
    if (gid >= count) return;
    uint seed = uint(p.control.x);
    float time = p.control.y;
    uint base = uint(p.control.z);
    int effect = int(p.origin_effect.w + 0.5);
    float3 origin = p.origin_effect.xyz;
    float3 ext = p.extents_count.xyz;
    float3 col = p.color_size.rgb;
    float size0 = p.color_size.w;
    float speed = p.motion.x;
    float lifetime = max(p.motion.y, 0.05);
    float gravity = p.motion.z;
    float turb = p.motion.w;
    float3 rnd = float3(hash_f(gid, seed, 1u), hash_f(gid, seed, 2u), hash_f(gid, seed, 3u));
    float3 rnd2 = float3(hash_f(gid, seed, 4u), hash_f(gid, seed, 5u), hash_f(gid, seed, 6u));
    float3 pos;
    float alpha;
    float size;
    if (effect == 0) {
        float3 base_p = origin + (rnd * 2.0 - 1.0) * ext;
        float3 drift = (rnd2 * 2.0 - 1.0) * speed * 0.22;
        float3 q = base_p + drift * time;
        float3 lo = origin - ext;
        float3 span = max(ext * 2.0, float3(1e-4));
        float3 rel = q - lo;
        rel -= floor(rel / span) * span;
        pos = lo + rel;
        pos += turb * float3(sin(time * 0.6 + rnd.x * 6.2832), sin(time * 0.5 + rnd.y * 6.2832), sin(time * 0.7 + rnd.z * 6.2832));
        alpha = 0.5;
        size = size0 * (0.7 + 0.6 * rnd2.x);
    } else {
        float phase = fract(time / lifetime + rnd.x);
        float t = phase * lifetime;
        float3 p0 = origin + (rnd2 * 2.0 - 1.0) * ext * 0.5;
        float3 v;
        if (effect == 1) {
            v = float3((rnd.y - 0.5) * speed * 0.6, speed * 2.0 + rnd.z * speed * 0.6, (rnd2.y - 0.5) * speed * 0.6);
            alpha = sin(phase * PI_F);
            size = size0 * (0.6 + 0.8 * rnd2.z) * (1.0 - 0.4 * phase);
        } else if (effect == 2) {
            v = float3((rnd.y - 0.5) * speed * 0.5, speed * 1.5 + rnd.z * speed * 0.6, (rnd2.y - 0.5) * speed * 0.5);
            alpha = sin(phase * PI_F) * 0.4;
            size = size0 * (0.5 + 2.4 * phase) * (0.7 + 0.6 * rnd2.z);
        } else {
            float3 dir = normalize(float3(rnd.y * 2.0 - 1.0, rnd.z * 0.9 + 0.25, rnd2.y * 2.0 - 1.0));
            v = dir * speed * (0.5 + rnd2.x * 0.9);
            alpha = pow(1.0 - phase, 1.5);
            size = size0 * (0.7 + 0.6 * rnd2.z) * (1.0 - 0.5 * phase);
        }
        float3 acc = float3(0.0, -gravity, 0.0);
        pos = p0 + v * t + 0.5 * acc * t * t;
        pos += turb * float3(sin(t * 2.1 + rnd.x * 6.2832), sin(t * 1.7 + rnd.y * 6.2832), sin(t * 2.3 + rnd.z * 6.2832)) * (0.4 + phase);
    }
    ParticleOut o;
    o.pos_size = float4(pos, max(size, 1e-4));
    o.color = float4(col * alpha, alpha);
    out[base + gid] = o;
}

struct PVertexOut {
    float4 pos [[position]];
    float2 uv;
    float3 world_pos;
    float4 color;
};

vertex PVertexOut particle_vs(uint vid [[vertex_id]], uint iid [[instance_id]], device const ParticleOut* parts [[buffer(0)]], constant FrameU& f [[buffer(1)]]) {
    const float2 corners[6] = { float2(-1.0, -1.0), float2(1.0, -1.0), float2(-1.0, 1.0), float2(1.0, -1.0), float2(1.0, 1.0), float2(-1.0, 1.0) };
    ParticleOut p = parts[iid];
    float2 c = corners[vid];
    float3 wp = p.pos_size.xyz + (f.cam_right.xyz * c.x + f.cam_up.xyz * c.y) * p.pos_size.w * 0.5;
    PVertexOut o;
    o.pos = f.proj * (f.view * float4(wp, 1.0));
    o.uv = c;
    o.world_pos = wp;
    o.color = p.color;
    return o;
}

fragment float4 particle_fs(PVertexOut in [[stage_in]], constant FrameU& f [[buffer(1)]], depth2d<float, access::read> depth_tex [[texture(0)]]) {
    float r2 = dot(in.uv, in.uv);
    if (r2 > 1.0) discard_fragment();
    float shape = pow(1.0 - r2, 1.7);
    uint2 px = min(uint2(in.pos.xy), uint2(f.counts2.y - 1u, f.counts2.z - 1u));
    float sd = depth_tex.read(px);
    float2 suv = (float2(px) + 0.5) * f.viewport.zw;
    float3 far_p = f.eye_time.xyz + normalize(in.world_pos - f.eye_time.xyz) * 1000.0;
    float3 sp = sd >= 0.999999 ? far_p : world_from_uv_depth(f.inv_view_proj, suv, sd);
    float scene_dist = length(sp - f.eye_time.xyz);
    float frag_dist = length(in.world_pos - f.eye_time.xyz);
    if (frag_dist > scene_dist) discard_fragment();
    float fade = saturate((scene_dist - frag_dist) / 0.35);
    return float4(in.color.rgb * shape * fade, 1.0);
}

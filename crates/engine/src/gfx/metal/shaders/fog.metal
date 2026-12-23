fragment float4 fog_fs(FsIn in [[stage_in]], constant FrameU& f [[buffer(0)]],
    depth2d<float, access::read> depth_tex [[texture(0)]],
    depth2d<float> shadow0 [[texture(1)]],
    depth2d<float> shadow1 [[texture(2)]],
    depth2d<float> shadow2 [[texture(3)]],
    depth2d<float> shadow3 [[texture(4)]],
    sampler shadow_cmp [[sampler(0)]]) {
    float density = f.fog.w;
    if ((f.counts2.w & 8u) == 0u || density <= 0.0) return float4(0.0, 0.0, 0.0, 1.0);
    uint w = f.counts2.y;
    uint h = f.counts2.z;
    uint2 fpx = min(uint2(in.uv * float2(float(w), float(h))), uint2(w - 1u, h - 1u));
    float depth = depth_tex.read(fpx);
    float3 eye = f.eye_time.xyz;
    float3 rd;
    float fog_len;
    if (depth >= 0.999999) {
        float4 wp = f.inv_view_proj * float4(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, 0.999999, 1.0);
        float3 p = wp.xyz / wp.w;
        rd = normalize(p - eye);
        fog_len = f.grade.w;
    } else {
        float3 p = world_from_uv_depth(f.inv_view_proj, in.uv, depth);
        rd = normalize(p - eye);
        fog_len = min(length(p - eye), f.grade.w);
    }
    if (fog_len <= 0.01) return float4(0.0, 0.0, 0.0, 1.0);
    const int STEPS = 16;
    float jitter = interleaved_gradient_noise(in.pos.xy + float2(f.eye_time.w * 17.0, 0.0));
    float step_len = fog_len / float(STEPS);
    float t = step_len * jitter;
    float trans = 1.0;
    float3 scatter = float3(0.0);
    float3 fog_amb = f.fog.rgb + f.ambient_sky.rgb * f.ambient_sky.w * 0.35;
    float g = clamp(f.background.w, -0.9, 0.9);
    uint shadow_count = min(f.counts2.x, 4u);
    for (int i = 0; i < STEPS; i++) {
        float3 pos = eye + rd * t;
        float n = sin(pos.x * 0.9 + f.eye_time.w * 0.35) * sin(pos.y * 1.1 - f.eye_time.w * 0.22) * sin(pos.z * 0.8 + f.eye_time.w * 0.27);
        float sigma = density * (0.8 + 0.45 * n);
        float step_t = exp(-sigma * step_len);
        float3 ln = fog_amb;
        for (uint s = 0u; s < shadow_count; s++) {
            float3 lp = f.shadow_light[s].xyz;
            float range = f.shadow_light[s].w;
            float3 lv = lp - pos;
            float ld = length(lv);
            if (ld >= range) continue;
            float3 dir_to_light = normalize(f.shadow_dir[s].xyz);
            float cd = dot(-lv / max(ld, 1e-4), dir_to_light);
            float outer = f.shadow_dir[s].w;
            float inner = f.shadow_color[s].w;
            float cone = smoothstep(outer, inner, cd);
            if (cone <= 0.001) continue;
            float tt = ld / range;
            float win = saturate(1.0 - tt * tt * tt * tt);
            float att = (win * win) / (ld * ld + 1.0) * cone;
            float sh = 1.0;
            float4 sc = f.shadow_vp[s] * float4(pos, 1.0);
            if (sc.w > 0.0) {
                float3 ndc = sc.xyz / sc.w;
                float2 suv = float2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
                if (suv.x > 0.0 && suv.x < 1.0 && suv.y > 0.0 && suv.y < 1.0 && ndc.z > 0.0 && ndc.z < 1.0) {
                    float ref = ndc.z - 0.0015;
                    if (s == 0u) sh = shadow0.sample_compare(shadow_cmp, suv, ref);
                    else if (s == 1u) sh = shadow1.sample_compare(shadow_cmp, suv, ref);
                    else if (s == 2u) sh = shadow2.sample_compare(shadow_cmp, suv, ref);
                    else sh = shadow3.sample_compare(shadow_cmp, suv, ref);
                }
            }
            float cos_theta = dot(dir_to_light, rd);
            float g2 = g * g;
            float hg = (1.0 - g2) / (4.0 * PI_F * pow(max(1.0 + g2 - 2.0 * g * cos_theta, 1e-4), 1.5));
            float phase = hg * 0.7 + 0.3;
            ln += f.shadow_color[s].rgb * (att * sh) * phase;
        }
        scatter += ln * (trans * sigma * step_len);
        trans *= step_t;
        t += step_len;
    }
    return float4(scatter, trans);
}

fragment float4 combine_fs(FsIn in [[stage_in]], constant FrameU& f [[buffer(0)]],
    texture2d<float> hdr_tex [[texture(0)]],
    texture2d<float> ssr_tex [[texture(1)]],
    texture2d<float> fog_tex [[texture(2)]],
    sampler lin_samp [[sampler(0)]]) {
    float3 lit = hdr_tex.sample(lin_samp, in.uv).rgb;
    float3 ssr = ((f.counts2.w & 4u) != 0u) ? ssr_tex.sample(lin_samp, in.uv).rgb : float3(0.0);
    float4 fog = fog_tex.sample(lin_samp, in.uv);
    float3 color = (lit + ssr) * fog.a + fog.rgb;
    return float4(max(color, float3(0.0)), 1.0);
}

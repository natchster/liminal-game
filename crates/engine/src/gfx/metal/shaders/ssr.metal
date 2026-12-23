fragment float4 ssr_fs(FsIn in [[stage_in]], constant FrameU& f [[buffer(0)]],
    depth2d<float, access::read> depth_tex [[texture(0)]],
    texture2d<float, access::read> nrm_tex [[texture(1)]],
    texture2d<float, access::read> alb_tex [[texture(2)]],
    texture2d<float> hdr_tex [[texture(3)]],
    sampler lin_samp [[sampler(0)]]) {
    uint2 px = min(uint2(in.pos.xy), uint2(f.counts2.y - 1u, f.counts2.z - 1u));
    float intensity = f.ssr_ssao.x;
    if ((f.counts2.w & 4u) == 0u || intensity <= 0.0) return float4(0.0);
    float depth = depth_tex.read(px);
    if (depth >= 0.999999) return float4(0.0);
    float2 uv = (float2(px) + 0.5) * f.viewport.zw;
    float3 P = world_from_uv_depth(f.inv_view_proj, uv, depth);
    float4 n4 = nrm_tex.read(px);
    float3 N = normalize(n4.xyz);
    float metallic = n4.a;
    float4 a4 = alb_tex.read(px);
    float3 albedo = a4.rgb;
    float roughness = clamp(a4.a, 0.04, 1.0);
    float gloss = 1.0 - roughness;
    float weight = smoothstep(0.15, 0.55, gloss);
    if (weight <= 0.002) return float4(0.0);
    float3 V = normalize(f.eye_time.xyz - P);
    float NdotV = max(dot(N, V), 1e-4);
    float3 F0 = mix(float3(0.04), albedo, metallic);
    float3 F = F0 + (max(float3(1.0 - roughness), F0) - F0) * pow(1.0 - NdotV, 5.0);
    float3 R = reflect(-V, N);
    float j = interleaved_gradient_noise(float2(px));
    float3 up_axis = abs(N.y) < 0.99 ? float3(0.0, 1.0, 0.0) : float3(1.0, 0.0, 0.0);
    float3 T = normalize(cross(up_axis, N));
    float3 B = cross(N, T);
    float spread = roughness * 0.35;
    R = normalize(R + (T * (fract(j * 7.31) - 0.5) + B * (fract(j * 13.7) - 0.5)) * spread);
    float3 origin = P + N * (0.04 + 0.02 * j);
    float max_dist = 4.0 + 6.0 * gloss;
    float t = 0.08;
    float step_len = 0.12;
    float2 hit_uv = uv;
    bool hit = false;
    float hit_t = 0.0;
    uint fw = f.counts2.y;
    uint fh = f.counts2.z;
    for (int i = 0; i < 22; i++) {
        float3 S = origin + R * t;
        float4 clip = f.proj * (f.view * float4(S, 1.0));
        if (clip.w <= 0.0) break;
        float3 ndc = clip.xyz / clip.w;
        float2 suv = float2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
        if (suv.x < 0.01 || suv.x > 0.99 || suv.y < 0.01 || suv.y > 0.99) break;
        uint2 sp = min(uint2(suv * float2(float(fw), float(fh))), uint2(fw - 1u, fh - 1u));
        float sd = depth_tex.read(sp);
        if (sd < 0.999999) {
            float3 SP = world_from_uv_depth(f.inv_view_proj, suv, sd);
            float3 Sv = (f.view * float4(S, 1.0)).xyz;
            float3 SPv = (f.view * float4(SP, 1.0)).xyz;
            float diff_z = SPv.z - Sv.z;
            if (diff_z > 0.02 && diff_z < 0.35 + t * 0.12) {
                hit = true;
                hit_uv = suv;
                hit_t = t;
                break;
            }
        }
        t += step_len;
        step_len *= 1.12;
        if (t > max_dist) break;
    }
    if (!hit) return float4(0.0);
    float3 refl = hdr_tex.sample(lin_samp, hit_uv).rgb;
    float edge = smoothstep(0.0, 0.08, hit_uv.x) * (1.0 - smoothstep(0.92, 1.0, hit_uv.x)) * smoothstep(0.0, 0.08, hit_uv.y) * (1.0 - smoothstep(0.92, 1.0, hit_uv.y));
    float fade = 1.0 - saturate(hit_t / max_dist);
    float w = weight * fade * edge * intensity;
    return float4(refl * F * w, 0.0);
}

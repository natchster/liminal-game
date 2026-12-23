kernel void ssao_main(uint2 gid [[thread_position_in_grid]],
    constant FrameU& f [[buffer(0)]],
    depth2d<float, access::read> depth_tex [[texture(0)]],
    texture2d<float, access::read> nrm_tex [[texture(1)]],
    texture2d<float, access::write> out_tex [[texture(2)]]) {
    uint w = f.counts2.y;
    uint h = f.counts2.z;
    if (gid.x >= w || gid.y >= h) return;
    float depth = depth_tex.read(gid);
    if (depth >= 0.999999) {
        out_tex.write(float4(1.0), gid);
        return;
    }
    float2 uv = (float2(gid) + 0.5) / float2(float(w), float(h));
    float3 P = world_from_uv_depth(f.inv_view_proj, uv, depth);
    float3 N = normalize(nrm_tex.read(gid).xyz);
    float radius = f.ssr_ssao.y;
    float intensity = f.ssr_ssao.z;
    float ang = interleaved_gradient_noise(float2(gid)) * 6.2831853;
    float ca = cos(ang);
    float sa = sin(ang);
    float3 up_axis = abs(N.y) < 0.99 ? float3(0.0, 1.0, 0.0) : float3(1.0, 0.0, 0.0);
    float3 T = normalize(cross(up_axis, N));
    float3 B = cross(N, T);
    float3 Tx = T * ca + B * sa;
    float3 Bx = cross(N, Tx);
    float occ = 0.0;
    const int SAMPLES = 12;
    for (int i = 0; i < SAMPLES; i++) {
        float fi = float(i);
        float r = sqrt((fi + 0.5) / float(SAMPLES));
        float theta = fi * 2.39996323 + interleaved_gradient_noise(float2(gid) + float2(fi * 17.0, 3.0)) * 0.9;
        float hz = sqrt(max(1.0 - r * r, 0.0));
        float3 dir = Tx * (cos(theta) * r) + Bx * (sin(theta) * r) + N * hz;
        float rr = radius * (0.2 + 0.8 * fract(sin(fi * 12.9898 + float(gid.x * 3u + gid.y * 7u)) * 43758.5453));
        float3 S = P + dir * rr;
        float4 clip = f.proj * (f.view * float4(S, 1.0));
        float3 ndc = clip.xyz / clip.w;
        float2 suv = float2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
        if (suv.x <= 0.0 || suv.x >= 1.0 || suv.y <= 0.0 || suv.y >= 1.0) continue;
        uint2 sp = min(uint2(suv * float2(float(w), float(h))), uint2(w - 1u, h - 1u));
        float sd = depth_tex.read(sp);
        if (sd >= 0.999999) continue;
        float3 SP = world_from_uv_depth(f.inv_view_proj, suv, sd);
        float3 d = SP - P;
        float dist = length(d);
        if (dist < radius && dist > 0.001 && dot(d, N) > 0.025) {
            occ += smoothstep(radius, radius * 0.15, dist);
        }
    }
    float ao = 1.0 - clamp(occ / float(SAMPLES) * intensity * 2.0, 0.0, 0.92);
    out_tex.write(float4(ao, ao, ao, 1.0), gid);
}

kernel void ssao_blur(uint2 gid [[thread_position_in_grid]],
    constant FrameU& f [[buffer(0)]],
    depth2d<float, access::read> depth_tex [[texture(0)]],
    texture2d<float, access::read> ao_in [[texture(1)]],
    texture2d<float, access::write> ao_out [[texture(2)]]) {
    uint w = f.counts2.y;
    uint h = f.counts2.z;
    if (gid.x >= w || gid.y >= h) return;
    float near = f.shadow_info.z;
    float far = f.shadow_info.w;
    float d0 = depth_tex.read(gid);
    float ld0 = near * far / (far - d0 * (far - near));
    float sum = 0.0;
    float wsum = 0.0;
    for (int dy = -2; dy <= 2; dy++) {
        for (int dx = -2; dx <= 2; dx++) {
            int2 q = int2(gid) + int2(dx, dy);
            q = clamp(q, int2(0, 0), int2(int(w) - 1, int(h) - 1));
            uint2 p = uint2(q);
            float d = depth_tex.read(p);
            float ld = near * far / (far - d * (far - near));
            float spatial = exp(-float(dx * dx + dy * dy) * 0.15);
            float wd = exp(-abs(ld - ld0) * 6.0);
            float wgt = spatial * wd;
            sum += ao_in.read(p).r * wgt;
            wsum += wgt;
        }
    }
    float ao = sum / max(wsum, 1e-4);
    ao_out.write(float4(ao, ao, ao, 1.0), gid);
}

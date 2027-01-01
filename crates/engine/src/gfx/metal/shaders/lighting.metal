fragment float4 lighting_fs(FsIn in [[stage_in]], constant FrameU& f [[buffer(2)]],
    device const GpuLight* lights [[buffer(0)]],
    device const uint* grid [[buffer(1)]],
    device const GpuSun* suns [[buffer(3)]],
    texture2d<float, access::read> g_albedo [[texture(0)]],
    texture2d<float, access::read> g_normal [[texture(1)]],
    texture2d<float, access::read> g_emissive [[texture(2)]],
    depth2d<float, access::read> depth_tex [[texture(3)]],
    texture2d<float, access::read> ao_tex [[texture(4)]],
    depth2d<float> shadow0 [[texture(5)]],
    depth2d<float> shadow1 [[texture(6)]],
    depth2d<float> shadow2 [[texture(7)]],
    depth2d<float> shadow3 [[texture(8)]],
    texture2d<float> caustic0 [[texture(9)]],
    texture2d<float> caustic1 [[texture(10)]],
    texture2d<float> caustic2 [[texture(11)]],
    texture2d<float> caustic3 [[texture(12)]],
    sampler shadow_cmp [[sampler(0)]],
    sampler caustic_s0 [[sampler(1)]],
    sampler caustic_s1 [[sampler(2)]],
    sampler caustic_s2 [[sampler(3)]],
    sampler caustic_s3 [[sampler(4)]],
    texture2d<float> probe_tex [[texture(13)]],
    sampler probe_samp [[sampler(5)]],
    texture2d<float, access::read> g_coat [[texture(14)]]) {
    uint2 px = min(uint2(in.pos.xy), uint2(f.counts2.y - 1u, f.counts2.z - 1u));
    float depth = depth_tex.read(px);
    if (depth >= 0.999999) {
        return float4(f.background.rgb, 1.0);
    }
    float2 uv = (float2(px) + 0.5) * f.viewport.zw;
    float3 P = world_from_uv_depth(f.inv_view_proj, uv, depth);
    float4 a4 = g_albedo.read(px);
    float4 n4 = g_normal.read(px);
    float4 e4 = g_emissive.read(px);
    float3 albedo = a4.rgb;
    float roughness = clamp(a4.a, 0.04, 1.0);
    float3 N = normalize(n4.xyz);
    float metallic = clamp(n4.a, 0.0, 1.0);
    float3 emissive = e4.rgb;
    float mat_ao = e4.a;
    float ssao = (f.counts2.w & 2u) != 0u ? ao_tex.read(px).r : 1.0;
    float ao = clamp(mat_ao * ssao, 0.0, 1.0);
    float3 V = normalize(f.eye_time.xyz - P);
    float NdotV = max(dot(N, V), 1e-4);
    float3 F0 = mix(float3(0.04), albedo, metallic);
    // the coat (a glaze, varnish, lacquer): a dielectric lobe above the base,
    // its mirror of the room, and the base dimmed by what the coat reflects
    float4 coat4 = g_coat.read(px);
    float coat = clamp(coat4.x, 0.0, 1.0);
    float coat_r = clamp(coat4.y, 0.045, 1.0);
    float3 F_coat = fresnel_schlick(NdotV, float3(0.04)) * coat;
    float coat_ndotv = coat * (0.04 + 0.96 * pow(1.0 - NdotV, 5.0));

    float3 color = emissive;

    float3 sky = f.ambient_sky.rgb;
    float3 gnd = f.ambient_ground.rgb;
    float amb_int = f.ambient_sky.w;
    float hemi = N.y * 0.5 + 0.5;
    float3 amb_diff = mix(gnd, sky, hemi) * amb_int;
    // a diffuse face takes the room's own light too: the probe read coarse along
    // its normal — the water's teal from below, the cream walls round, the panels
    // above — at three quarters, so the hemisphere's level holds and the colours bleed
    if (f.probe.x > 0.0) {
        float2 nuv = float2(atan2(N.z, N.x) * (1.0 / (2.0 * PI_F)) + 0.5, acos(clamp(N.y, -1.0, 1.0)) * (1.0 / PI_F));
        float3 irr = probe_tex.sample(probe_samp, nuv, bias(5.0)).rgb * f.probe.x;
        amb_diff = max(amb_diff, irr * 0.75);
    }
    float3 R = reflect(-V, N);
    // what a glossy face mirrors: the room probe (the place as lit, read along
    // the reflected view) where the set baked one, the hemisphere otherwise
    float3 env;
    if (f.probe.x > 0.0) {
        float2 puv = float2(atan2(R.z, R.x) * (1.0 / (2.0 * PI_F)) + 0.5, acos(clamp(R.y, -1.0, 1.0)) * (1.0 / PI_F));
        env = probe_tex.sample(probe_samp, puv).rgb * f.probe.x;
    } else {
        env = env_color(R, sky, gnd, f.fog.rgb) * amb_int;
    }
    float3 F_env = F0 + (max(float3(1.0 - roughness), F0) - F0) * pow(1.0 - NdotV, 5.0);
    float3 amb_spec = env * F_env * (1.0 - 0.6 * roughness);
    color += albedo * (1.0 - metallic) * amb_diff * ao * (1.0 - coat_ndotv);
    color += amb_spec * mix(1.0, ao, 0.7) * (1.0 - coat_ndotv);
    if (coat > 0.0) {
        color += env * F_coat * (1.0 - 0.6 * coat_r) * mix(1.0, ao, 0.7);
    }

    bool shadows_on = (f.counts2.w & 1u) != 0u;
    float bias = 0.0008 + 0.0025 * (1.0 - NdotV);

    uint2 tile = px / 16u;
    uint off = (tile.y * f.counts.x + tile.x) * TILE_STRIDE;
    uint count = grid[off];
    for (uint i = 0u; i < count; i++) {
        uint li = grid[off + 1u + i];
        GpuLight l = lights[li];
        float3 lv = l.pos_radius.xyz - P;
        float dist = length(lv);
        float range = l.pos_radius.w;
        if (dist >= range) continue;
        float3 L = lv / max(dist, 1e-4);
        float NdotL = dot(N, L);
        if (NdotL <= 0.0) continue;
        float t = dist / range;
        float window = saturate(1.0 - t * t * t * t);
        float att = (window * window) / (dist * dist + 1.0);
        float kind = l.spot_shadow.y;
        if (kind > 0.5) {
            float cd = dot(-L, normalize(l.dir_outer.xyz));
            float outer = l.dir_outer.w;
            float inner = l.spot_shadow.x;
            float cone = smoothstep(outer, inner, cd);
            if (cone <= 0.001) continue;
            att *= cone;
            int slot = int(l.spot_shadow.z + 0.5);
            if (shadows_on && slot >= 0 && slot < 4) {
                float sh = sample_shadow_map(slot, P, f.shadow_vp[slot], f.shadow_info.x, f.shadow_info.y, shadow0, shadow1, shadow2, shadow3, shadow_cmp, bias);
                att *= sh;
            }
        }
        // light thrown through water: the web laid over what this light reaches, on
        // upward faces, the grey of the map leaving the light as it is
        if (l.extra.z >= 0.0 && l.extra.w > 0.0) {
            int cs = int(l.extra.z + 0.5);
            if (cs < 4) {
                float2 cuv = P.xz / f.caustic_rep[cs];
                float c;
                if (cs == 0) c = dot(caustic0.sample(caustic_s0, cuv).rgb, float3(1.0 / 3.0));
                else if (cs == 1) c = dot(caustic1.sample(caustic_s1, cuv).rgb, float3(1.0 / 3.0));
                else if (cs == 2) c = dot(caustic2.sample(caustic_s2, cuv).rgb, float3(1.0 / 3.0));
                else c = dot(caustic3.sample(caustic_s3, cuv).rgb, float3(1.0 / 3.0));
                att *= 1.0 + (c - 0.5) * 2.0 * l.extra.w * smoothstep(0.4, 0.85, N.y);
            }
        }
        float3 radiance = l.color_intensity.rgb * att;
        color += shade_direct(N, V, L, radiance, albedo, roughness, metallic, F0) * (1.0 - coat_ndotv);
        if (coat > 0.0) {
            float3 Hc = normalize(V + L);
            float NdotL_c = max(dot(N, L), 0.0);
            float NdotH_c = max(dot(N, Hc), 0.0);
            float VdotH_c = max(dot(V, Hc), 0.0);
            float ac = coat_r * coat_r;
            float Dc = distribution_ggx(NdotH_c, ac);
            float Vc = visibility_smith(NdotV, NdotL_c, ac);
            float3 Fc = fresnel_schlick(VdotH_c, float3(0.04)) * coat;
            color += Dc * Vc * Fc * radiance * NdotL_c;
        }
    }

    uint sun_count = f.counts.w;
    for (uint i = 0u; i < sun_count; i++) {
        float3 L = normalize(suns[i].dir.xyz);
        float3 radiance = suns[i].color_intensity.rgb;
        color += shade_direct(N, V, L, radiance, albedo, roughness, metallic, F0) * (1.0 - coat_ndotv);
        if (coat > 0.0) {
            float3 Hc = normalize(V + L);
            float NdotL_c = max(dot(N, L), 0.0);
            float NdotH_c = max(dot(N, Hc), 0.0);
            float VdotH_c = max(dot(V, Hc), 0.0);
            float ac = coat_r * coat_r;
            float Dc = distribution_ggx(NdotH_c, ac);
            float Vc = visibility_smith(NdotV, NdotL_c, ac);
            float3 Fc = fresnel_schlick(VdotH_c, float3(0.04)) * coat;
            color += Dc * Vc * Fc * radiance * NdotL_c;
        }
    }

    return float4(max(color, float3(0.0)), 1.0);
}

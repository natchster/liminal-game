struct GBufOut {
    float4 pos [[position]];
    float3 world_pos;
    float3 world_normal;
    float2 uv;
    float4 color;
};

// A water surface's mesh carries its waves in two parts: `p.y` the heights'
// cosine part, `n.x` their sine part, `n.yz` the sine part's slopes and `uv`
// the cosine part's slopes. The frame's phase in turns blends them, so the
// surface moves every frame from one mesh.
static inline void water_wave(thread float3& p, thread float3& n, thread float2& uv, constant FrameU& f) {
    float ph = 6.28318530718 * f.water.x;
    float c = cos(ph);
    float s = sin(ph);
    float yc = p.y;
    float ys = n.x;
    float2 cc = uv;
    float2 sc = n.yz;
    p.y = c * yc - s * ys;
    n = float3(c * cc.x - s * sc.x, 1.0, c * cc.y - s * sc.y);
    uv = float2(p.x, -p.z);
}

vertex GBufOut gbuf_vs(uint vid [[vertex_id]], device const float* verts [[buffer(0)]], constant ObjectU& obj [[buffer(1)]], constant FrameU& f [[buffer(2)]], constant MaterialU& m [[buffer(3)]], device const float4* cols [[buffer(4)]]) {
    device const float* v = verts + vid * 8;
    float3 p = float3(v[0], v[1], v[2]);
    float3 n = float3(v[3], v[4], v[5]);
    float2 uv = float2(v[6], v[7]);
    if (m.params.w > 0.5) {
        water_wave(p, n, uv, f);
    }
    float4 wp = obj.model * float4(p, 1.0);
    float3x3 nm = float3x3(obj.n0.xyz, obj.n1.xyz, obj.n2.xyz);
    GBufOut o;
    o.pos = f.proj * (f.view * wp);
    o.world_pos = wp.xyz;
    o.world_normal = nm * n;
    o.uv = uv;
    o.color = cols[vid];
    return o;
}

struct GBufFrag {
    float4 albedo [[color(0)]];
    float4 normal [[color(1)]];
    float4 emissive [[color(2)]];
    float4 coat [[color(3)]];
};

fragment GBufFrag gbuf_fs(GBufOut in [[stage_in]], constant MaterialU& m [[buffer(0)]],
    texture2d<float> base_tex [[texture(0)]],
    texture2d<float> nrm_tex [[texture(1)]],
    texture2d<float> orm_tex [[texture(2)]],
    texture2d<float> emis_tex [[texture(3)]],
    texture2d<float> detail_tex [[texture(4)]],
    sampler samp0 [[sampler(0)]],
    sampler samp1 [[sampler(1)]],
    sampler samp2 [[sampler(2)]],
    sampler samp3 [[sampler(3)]],
    sampler samp4 [[sampler(4)]]) {
    float2 uv = in.uv * m.uv.xy + m.uv.zw;
    // a thing modelled of coloured parts (a rubber duck) carries its colours per
    // vertex, sRGB: linear here, over the albedo
    float3 vertex_colour = float3(1.0);
    if (m.map_t1.z > 0.5) {
        float3 c = in.color.rgb;
        vertex_colour = select(c / 12.92, pow((c + 0.055) / 1.055, 2.4), c > 0.04045);
    }
    float3 albedo = base_tex.sample(samp0, uv).rgb * m.base_color.rgb * vertex_colour;
    // a slow mottling at another scale over the map, so a tiled wall does not repeat
    if (m.map_t1.y > 0.0) {
        float d = dot(detail_tex.sample(samp4, uv * m.map_t1.x).rgb, float3(1.0 / 3.0));
        albedo *= 1.0 + (d - 0.5) * 2.0 * m.map_t1.y;
    }
    float3 orm = orm_tex.sample(samp2, uv).rgb;
    float roughness = clamp(orm.g * m.params.x, 0.04, 1.0);
    float metallic = clamp(orm.b * m.params.y, 0.0, 1.0);
    float occlusion = clamp(orm.r * m.params.z, 0.0, 1.0);
    float3 N = normalize(in.world_normal);
    float3 nm = nrm_tex.sample(samp1, uv).xyz * 2.0 - 1.0;
    nm.xy *= m.emissive.a;
    float3 dp1 = dfdx(in.world_pos);
    float3 dp2 = dfdy(in.world_pos);
    float2 du1 = dfdx(uv);
    float2 du2 = dfdy(uv);
    float3 dp2perp = cross(dp2, N);
    float3 dp1perp = cross(N, dp1);
    float3 T = dp2perp * du1.x + dp1perp * du2.x;
    float3 B = dp2perp * du1.y + dp1perp * du2.y;
    float invmax = rsqrt(max(dot(T, T), dot(B, B)) + 1e-12);
    float3x3 tbn = float3x3(T * invmax, B * invmax, N);
    N = normalize(tbn * nm);
    float3 emis = m.emissive.rgb * emis_tex.sample(samp3, uv).rgb;
    GBufFrag o;
    o.albedo = float4(albedo, roughness);
    o.normal = float4(N, metallic);
    o.emissive = float4(emis, occlusion);
    o.coat = float4(clamp(m.coat.x, 0.0, 1.0), clamp(m.coat.y, 0.045, 1.0), 0.0, 0.0);
    return o;
}

struct ShadowOut {
    float4 pos [[position]];
};

vertex ShadowOut shadow_vs(uint vid [[vertex_id]], device const float* verts [[buffer(0)]], constant ObjectU& obj [[buffer(1)]], constant float4x4& vp [[buffer(2)]]) {
    device const float* v = verts + vid * 8;
    ShadowOut o;
    o.pos = vp * (obj.model * float4(v[0], v[1], v[2], 1.0));
    return o;
}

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
    // the waterline, drawn on the surface at the world's height: a tide mark fading up
    // from the level, chalk above it with a wandering lower edge, a bead at the level.
    // (Geometry rings read as a decal; a map's line no judge resolved at a distance;
    // here it is painted where the surface meets the water, at any scale.)
    float wl_rough = 0.0;
    float wl_bead = 0.0;
    float wl_glow = 0.0;
    if (m.waterline.x > 0.5) {
        float lv = m.waterline.y, band = m.waterline.z, sd = m.waterline.w;
        // (the height in the noise's coordinates: without it a vertical face's noise ran
        // in columns, and the crust read as streaky vertical striations)
        float2 wxz = float2(in.world_pos.x + in.world_pos.z * 0.35 + in.world_pos.y * 0.7, in.world_pos.z - in.world_pos.x * 0.35 - in.world_pos.y * 0.7);
        float wob = (wl_noise(wxz * 7.0, sd) - 0.5) * 0.05 + (wl_noise(wxz * 2.0, sd + 7.0) - 0.5) * 0.06;
        float up = in.world_pos.y - lv - wob;
        float n3 = wl_noise(wxz * 28.0, sd + 3.0);
        float n4 = wl_noise(wxz * 70.0, sd + 9.0);
        float n5 = wl_noise(wxz * 9.0, sd + 21.0);
        // the tide mark: a RAGGED top edge (its height wanders with the noise over the
        // band), nearly black at the level, thinned by the mottle — a fade read as
        // "contact shadow, uniform, hard-edged at top"
        // (graded into the chalk above: a hard top edge read as "a stain, terminating
        // abruptly into the white glow")
        float edge = band * (0.35 + 1.1 * n5);
        float tide = (1.0 - smoothstep(edge * 0.45, edge, up)) * smoothstep(-0.03, 0.0, up);
        float density = clamp(0.5 + 0.5 * n4 + 0.6 * (1.0 - clamp(up / band, 0.0, 1.0)), 0.0, 1.0);
        albedo = mix(albedo, float3(0.05, 0.045, 0.03) * (0.6 + 0.8 * n4), tide * density);
        // the chalk: a pale crust just above the tide with a hard upper edge, textured
        // (a smooth white blur read as bloom or splash, not calcium scale), lit only a
        // little from within (at half it blew out the line it was meant to draw)
        // (a hard upper edge — over a centimetre, not a tenth of the band — and the
        // crust's texture at half its range: a smooth white blur read as a smear)
        // (a LEVEL top edge — minerals find the water's level, not the tide's ragged one:
        // a wavy soft silhouette read as a smear — with the tide's ragged edge below)
        float top = band * 1.15 + (wl_noise(wxz * 3.0, sd + 31.0) - 0.5) * 0.02;
        // (one weathering gradient, not stacked strips: the chalk densest at the tide's
        // edge and thinning to its level top, so the seam between them dissolves)
        float grad = clamp((up - edge) / max(top - edge, 0.01), 0.0, 1.0);
        float chalk = smoothstep(edge - 0.004, edge + 0.004, up) * (1.0 - smoothstep(top - 0.004, top + 0.004, up)) * mix(1.0, 0.3, grad);
        // (pale on average, or it is not chalk: at a base of 0.35 the band went darker
        // than the tile)
        // (granular: grains seven millimetres across at half the range, and dark pits
        // where the noise dips — a smooth blend read as a smear)
        float grain = wl_noise(wxz * 140.0, sd + 41.0);
        float crust = 0.62 + 0.38 * grain + 0.15 * (n4 - 0.5);
        crust *= grain < 0.3 ? 0.55 : 1.0;
        // (the tide's grime carried up into the chalk's foot, as the crust climbs through it)
        crust *= 1.0 - 0.35 * tide;
        albedo = mix(albedo, float3(0.95, 0.94, 0.9) * crust, chalk * (0.6 + 0.4 * n3) * 0.95);
        wl_rough = max(tide * 0.7, chalk * 0.9);
        wl_glow = chalk * 0.14;
        // the bead: a hairline of light at the level, flickering
        // (above the crests: at the level the waves covered it half the time)
        // (a hairline, a centimetre: at three it read as a bar)
        // (three centimetres up: at the level the crests covered it half the time, and
        // the contact read as a soft messy transition)
        // (broken: along a straight wall a continuous bead read as a light leak; it
        // flickers at a hand's width, gone in a third of its length)
        float flick = wl_noise(wxz * 7.0, sd + 53.0);
        wl_bead = (1.0 - smoothstep(0.0, 0.009, abs(up - 0.03))) * (0.3 + 0.7 * n4) * (flick < 0.35 ? 0.15 : 0.6 + 0.8 * (flick - 0.35));
    }
    float3 orm = orm_tex.sample(samp2, uv).rgb;
    float roughness = clamp(orm.g * m.params.x, 0.04, 1.0);
    roughness = mix(roughness, 0.85, wl_rough);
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
    emis += float3(0.85, 0.97, 0.94) * wl_bead * 2.4 + float3(0.9, 0.9, 0.86) * wl_glow;
    GBufFrag o;
    o.albedo = float4(albedo, roughness);
    o.normal = float4(N, metallic);
    o.emissive = float4(emis, occlusion);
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

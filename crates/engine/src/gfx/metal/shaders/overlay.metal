// Overlay layers (HUD canvas, fills, radial gradients, chromatic aberration)
// with CSS mix-blend-mode semantics using Apple GPU framebuffer fetch.

struct QOut { float4 position [[position]]; float2 uv; };
vertex QOut vs_quad(uint vid [[vertex_id]], constant float4& rect [[buffer(0)]]) {
    float2 q = float2((vid & 1u) ? 1.0 : 0.0, (vid & 2u) ? 1.0 : 0.0);
    QOut o;
    float2 p = rect.xy + q * rect.zw;
    o.position = float4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    o.uv = q;
    return o;
}

struct OverlayP { float4 a, b, c, d, e, f, g, h, i, j; };

static float3 overlay_blendf(int mode, float3 cb, float3 cs) {
    switch (mode) {
        case 1: return cb * cs;
        case 2: return cb + cs - cb * cs;
        case 3: return min(cb + cs, float3(1.0));
        case 4: return select(1.0 - 2.0 * (1.0 - cb) * (1.0 - cs), 2.0 * cb * cs, cb <= 0.5);
        case 5: {
            float3 d = select(sqrt(cb), ((16.0 * cb - 12.0) * cb + 4.0) * cb, cb <= 0.25);
            return select(cb + (2.0 * cs - 1.0) * (d - cb), cb - (1.0 - 2.0 * cs) * cb * (1.0 - cb), cs <= 0.5);
        }
        case 6: return select(min(float3(1.0), cb / max(1.0 - cs, 1e-5)), float3(1.0), cs >= 1.0);
        case 7: return min(cb, cs);
        case 8: return max(cb, cs);
        default: return cs;
    }
}
static float4 overlay_over(int mode, float4 dst, float3 cs, float as) {
    float3 mixed = overlay_blendf(mode, dst.rgb, cs);
    return float4(mix(dst.rgb, mixed, as), 1.0);
}

fragment float4 fs_overlay_image(QOut in [[stage_in]], float4 dst [[color(0)]], texture2d<float> t [[texture(0)]], sampler s [[sampler(0)]], constant OverlayP& p [[buffer(0)]]) {
    float2 uv = in.uv * p.a.zw + p.b.xy;
    float4 c = t.sample(s, uv);
    float a = c.a * p.a.x;
    float3 straight = c.a > 0.0 ? c.rgb / c.a : float3(0.0);
    return overlay_over(int(p.a.y), dst, straight, a);
}
fragment float4 fs_overlay_fill(QOut in [[stage_in]], float4 dst [[color(0)]], constant OverlayP& p [[buffer(0)]]) {
    return overlay_over(int(p.b.x), dst, p.a.rgb, p.a.a);
}
fragment float4 fs_overlay_radial(QOut in [[stage_in]], float4 dst [[color(0)]], constant OverlayP& p [[buffer(0)]]) {
    float2 d = (in.uv - p.a.xy) / max(p.a.zw, float2(1e-5));
    float t = length(d);
    int n = int(p.b.y);
    float4 cs[4] = { p.d, p.e, p.f, p.g };
    float ts[4] = { p.c.x, p.c.y, p.c.z, p.c.w };
    float4 col = cs[0];
    if (n <= 0) return dst;
    if (t >= ts[n - 1]) col = cs[n - 1];
    else {
        for (int k = 0; k < n - 1; k++) {
            if (t >= ts[k] && t < ts[k + 1]) {
                float f = (t - ts[k]) / max(ts[k + 1] - ts[k], 1e-5);
                float4 a = float4(cs[k].rgb * cs[k].a, cs[k].a), b = float4(cs[k + 1].rgb * cs[k + 1].a, cs[k + 1].a);
                float4 m = mix(a, b, f);
                col = float4(m.a > 0.0 ? m.rgb / m.a : float3(0.0), m.a);
                break;
            }
        }
    }
    return overlay_over(int(p.b.x), dst, col.rgb, col.a * p.b.z);
}
fragment float4 fs_overlay_aberration(QOut in [[stage_in]], float4 dst [[color(0)]], texture2d<float> t [[texture(0)]], sampler s [[sampler(0)]], constant OverlayP& p [[buffer(0)]]) {
    float o = p.a.x;
    float r = t.sample(s, in.uv + float2(o, 0.0)).r;
    float b = t.sample(s, in.uv - float2(o, 0.0)).b;
    float3 shifted = float3(r, dst.g, b);
    return float4(mix(dst.rgb, shifted, p.a.y), 1.0);
}

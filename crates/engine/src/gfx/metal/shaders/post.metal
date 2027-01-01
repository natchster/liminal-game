struct BlurU {
    float2 src_texel;
    float2 dir;
};

fragment float4 bloom_extract_fs(FsIn in [[stage_in]], constant FrameU& f [[buffer(0)]], texture2d<float> src_tex [[texture(0)]], sampler lin_samp [[sampler(0)]]) {
    float2 src_texel = f.viewport.zw;
    float2 uv = in.uv;
    float3 c = src_tex.sample(lin_samp, uv + float2(-0.5, -0.5) * src_texel).rgb;
    c += src_tex.sample(lin_samp, uv + float2(0.5, -0.5) * src_texel).rgb;
    c += src_tex.sample(lin_samp, uv + float2(-0.5, 0.5) * src_texel).rgb;
    c += src_tex.sample(lin_samp, uv + float2(0.5, 0.5) * src_texel).rgb;
    c *= 0.25;
    float l = dot(c, float3(0.2126, 0.7152, 0.0722));
    float threshold = f.post.z;
    float contrib = max(l - threshold, 0.0);
    float k = contrib / max(l, 1e-4);
    return float4(c * k, 1.0);
}

fragment float4 blur_fs(FsIn in [[stage_in]], constant BlurU& b [[buffer(0)]], texture2d<float> src_tex [[texture(0)]], sampler lin_samp [[sampler(0)]]) {
    float2 d = b.src_texel * b.dir;
    float3 c = src_tex.sample(lin_samp, in.uv).rgb * 0.375;
    c += (src_tex.sample(lin_samp, in.uv + d).rgb + src_tex.sample(lin_samp, in.uv - d).rgb) * 0.25;
    c += (src_tex.sample(lin_samp, in.uv + d * 2.0).rgb + src_tex.sample(lin_samp, in.uv - d * 2.0).rgb) * 0.0625;
    return float4(c, 1.0);
}

static inline float aces_tonemap(float x) {
    float a = 2.51;
    float b = 0.03;
    float c = 2.43;
    float d = 0.59;
    float e = 0.14;
    return saturate((x * (a * x + b)) / (x * (c * x + d) + e));
}

// AgX (Sobotka): inset into its working space, a log2 range of 17 EV, a
// sigmoid, then out again — high values keep their hue instead of whitening.
static inline float3 agx_inset(float3 c) {
    return float3(
        dot(c, float3(0.842479062253094, 0.0784335999999992, 0.0792237451477643)),
        dot(c, float3(0.0423282422610123, 0.878468636469772, 0.0791661274605434)),
        dot(c, float3(0.0423756549057051, 0.0784336, 0.879142973793104)));
}

static inline float3 agx_outset(float3 c) {
    return float3(
        dot(c, float3(1.19687900512017, -0.0980208811401368, -0.0990297440797205)),
        dot(c, float3(-0.0528968517574562, 1.15190312990417, -0.0989611768448433)),
        dot(c, float3(-0.0529716355144438, -0.0980434501171241, 1.15107367264116)));
}

static inline float3 agx_contrast(float3 x) {
    float3 x2 = x * x;
    float3 x4 = x2 * x2;
    return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
}

// Returns display-linear light (the grade and the sRGB encode follow, as after
// aces_tonemap): the curve's own 2.2 encode is undone so the grade is applied
// in the same space either way.
static inline float3 agx_tonemap(float3 c) {
    c = max(agx_inset(c), 1e-10);
    c = clamp(log2(c), -12.47393, 4.026069);
    c = (c + 12.47393) / (4.026069 + 12.47393);
    c = agx_contrast(c);
    c = max(agx_outset(c), 0.0);
    return pow(c, 2.2);
}

static inline float linear_to_srgb(float x) {
    x = saturate(x);
    return x <= 0.0031308 ? x * 12.92 : 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fragment float4 composite_fs(FsIn in [[stage_in]], constant FrameU& f [[buffer(0)]], texture2d<float> hdr_tex [[texture(0)]], texture2d<float> bloom_tex [[texture(1)]], sampler lin_samp [[sampler(0)]]) {
    float2 uv = in.uv;
    float3 color = hdr_tex.sample(lin_samp, uv).rgb;
    float3 bloom = bloom_tex.sample(lin_samp, uv).rgb;
    color = (color + bloom * f.post.y) * f.post.x;
    color = f.style.w > 0.5
        ? agx_tonemap(color)
        : float3(aces_tonemap(color.r), aces_tonemap(color.g), aces_tonemap(color.b));
    float luma = dot(color, float3(0.2126, 0.7152, 0.0722));
    color = mix(float3(luma), color, f.grade.y);
    color = (color - 0.5) * f.grade.x + 0.5;
    float temp = f.grade.z;
    color.r *= 1.0 + temp * 0.12;
    color.b *= 1.0 - temp * 0.12;
    color.g *= 1.0 + temp * 0.02;
    float2 q = uv * 2.0 - 1.0;
    float vig = 1.0 - f.post.w * dot(q, q) * 0.55;
    color *= saturate(vig);
    color = saturate(color);
    // film grain: a hash a pixel a frame, a share of the range, held out of the
    // deepest darks (a photograph's grain is in its mid-tones)
    if (f.style.z > 0.0) {
        float h = fract(sin(dot(in.pos.xy + f.eye_time.w * 61.7, float2(12.9898, 78.233))) * 43758.5453);
        color += (h - 0.5) * f.style.z * (0.35 + 0.65 * saturate(1.0 - abs(luma - 0.5) * 1.4));
    }
    float3 srgb = float3(linear_to_srgb(color.r), linear_to_srgb(color.g), linear_to_srgb(color.b));
    return float4(srgb, 1.0);
}

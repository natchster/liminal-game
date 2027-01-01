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

static inline float linear_to_srgb(float x) {
    x = saturate(x);
    return x <= 0.0031308 ? x * 12.92 : 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fragment float4 composite_fs(FsIn in [[stage_in]], constant FrameU& f [[buffer(0)]], texture2d<float> hdr_tex [[texture(0)]], texture2d<float> bloom_tex [[texture(1)]], sampler lin_samp [[sampler(0)]]) {
    float2 uv = in.uv;
    float3 color = hdr_tex.sample(lin_samp, uv).rgb;
    float3 bloom = bloom_tex.sample(lin_samp, uv).rgb;
    color = (color + bloom * f.post.y) * f.post.x;
    color = float3(aces_tonemap(color.r), aces_tonemap(color.g), aces_tonemap(color.b));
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

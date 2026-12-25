// Legacy-compatible surface model shared by the game's deferred G-buffer, the
// deferred lighting pass and the forward pass: the same helper formulas as the
// old uber shader (sRGB encode, point/spot attenuation, Blinn-Phong, world
// space architecture UVs, creature skin detail, window view, light map, wear)
// plus the shared vertex stage.

static inline float3 srgbOETF(float3 v) {
    return select(pow(v, float3(0.41666)) * 1.055 - float3(0.055), v * 12.92, v <= float3(0.0031308));
}
static inline float3 srgbEOTF(float3 v) {
    return select(pow((v + float3(0.055)) / 1.055, float3(2.4)), v / 12.92, v <= float3(0.04045));
}
static inline float3 legacy_background_oetf(float3 x) {
    return float3(x.r < 0.0031308 ? x.r * 12.92 : 1.055 * pow(x.r, 0.41666) - 0.055,
                  x.g < 0.0031308 ? x.g * 12.92 : 1.055 * pow(x.g, 0.41666) - 0.055,
                  x.b < 0.0031308 ? x.b * 12.92 : 1.055 * pow(x.b, 0.41666) - 0.055);
}
static inline float pow2(float x) { return x * x; }
static inline float pow4(float x) { float x2 = x * x; return x2 * x2; }
static inline float distanceAttenuation(float d, float cutoff, float decay) {
    float f = 1.0 / max(pow(d, decay), 0.01);
    if (cutoff > 0.0) f *= pow2(saturate(1.0 - pow4(d / cutoff)));
    return f;
}
static inline float3 BRDF_Lambert(float3 c) { return 0.3183098861837907 * c; }
static inline float3 F_Schlick(float3 f0, float f90, float dotVH) {
    float fresnel = exp2((-5.55473 * dotVH - 6.98316) * dotVH);
    return f0 * (1.0 - fresnel) + (f90 * fresnel);
}
// Linear (perceptual) roughness of the GGX lobe matching a legacy Phong
// exponent n: the standard GGX alpha = sqrt(2 / (n + 2)), squared back to the
// roughness the distribution takes (alpha = roughness^2). Glossy things stay
// glossy, matte stay matte, with the lobe's width the Phong exponent asked for.
static inline float legacy_roughness(float shin) {
    return clamp(sqrt(sqrt(2.0 / (max(shin, 1.0) + 2.0))), 0.05, 1.0);
}
// The legacy surface model's highlight: energy-shaped GGX (distribution,
// Smith visibility, Schlick Fresnel), replacing the old Blinn-Phong lobe.
// The caller multiplies by the light's N.L irradiance, as for BRDF_Lambert.
static inline float3 BRDF_LegacyGGX(float3 L, float3 V, float3 N, float3 spec, float shin) {
    float dotNL = saturate(dot(N, L));
    if (dotNL <= 0.0) return float3(0.0);
    float3 H = normalize(L + V);
    float dotNH = saturate(dot(N, H));
    float dotVH = saturate(dot(V, H));
    float dotNV = max(dot(N, V), 1e-4);
    float rough = legacy_roughness(shin);
    float a = rough * rough;
    float D = distribution_ggx(dotNH, a);
    float Vis = visibility_smith(dotNV, dotNL, a);
    float3 F = fresnel_schlick(dotVH, spec);
    // Held to the old Blinn-Phong lobe's peak energy (which carried a 0.25
    // normalization): the highlights over the tunnel's wet tile and the props'
    // specular were tuned against it, and GGX's raw D*Vis*F is about 4x hotter.
    return D * Vis * F * 0.25;
}
static inline float3 inverseTransformDirection(float3 dir, float4x4 m) {
    return normalize((float4(dir, 0.0) * m).xyz);
}
static inline float hash13(float3 p) {
    p = fract(p * 0.1031);
    p += dot(p, p.zyx + 31.32);
    return fract((p.x + p.y) * p.z);
}
static inline float vnoise(float3 p) {
    float3 i = floor(p), f = fract(p);
    float3 u = f * f * (3.0 - 2.0 * f);
    float a = hash13(i), b = hash13(i + float3(1, 0, 0)), c = hash13(i + float3(0, 1, 0)), d = hash13(i + float3(1, 1, 0));
    float e = hash13(i + float3(0, 0, 1)), g = hash13(i + float3(1, 0, 1)), h = hash13(i + float3(0, 1, 1)), k = hash13(i + float3(1, 1, 1));
    return mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(h, k, u.x), u.y), u.z);
}
static inline float3 limitChroma(float3 lin) {
    float3 s = sqrt(max(lin, 0.0));
    float hi = max(s.r, max(s.g, s.b)), lo = min(s.r, min(s.g, s.b));
    float c = hi - lo;
    const float knee = 0.3, top = 0.52;
    if (c <= knee) return lin;
    float want = knee + (top - knee) * (1.0 - exp(-(c - knee) / (top - knee)));
    float l = dot(s, float3(0.2126, 0.7152, 0.0722));
    s = l + (s - l) * (want / c);
    return s * s;
}
static inline float3 filmShoulder(float3 c) {
    const float knee = 0.68;
    float3 over = max(c - knee, 0.0);
    return min(c, knee) + (1.0 - knee) * (1.0 - exp(-over / (1.0 - knee)));
}

// Legacy material flag bits (see Metal MaterialU::from_material).
static inline int legacy_kind(float shading) {
    if (shading == 4.0) return 4; // sprite
    if (shading == 5.0) return 3; // points
    if (shading == 6.0) return 5; // line
    if (shading == 2.0) return 1; // lambert
    if (shading == 3.0) return 2; // phong
    return 0; // unlit
}

static inline float llLit(float3 p, constant FrameU& F, texture2d<float> llMap, sampler llS) {
    return llMap.sample(llS, p.xz * F.ll_grid.xy + F.ll_grid.zw).r * F.ll_params.y;
}
static inline float4 llAt(float3 p, constant FrameU& F, texture2d<float> llMap, sampler llS) {
    return llMap.sample(llS, p.xz * F.ll_grid.xy + F.ll_grid.zw);
}
static inline float detH(float3 p, float3 detNrm, float scale, texture2d<float> bump, sampler bs) {
    float3 w = pow(abs(normalize(detNrm)), float3(4.0));
    w /= (w.x + w.y + w.z);
    p *= scale;
    return bump.sample(bs, p.yz).x * w.x + bump.sample(bs, p.xz).x * w.y + bump.sample(bs, p.xy).x * w.z;
}

static inline float3 windowView(float3 P, constant FrameU& F, constant MaterialU& M, texture2d<float> map, sampler mapS) {
    float3 eye = (float4(-F.view[3].xyz, 0.0) * F.view).xyz;
    float3 rd = normalize(P - eye);
    float3 O = M.patch[0].xyz;
    float yg = O.y - M.patch[0].w;
    float R = M.patch[1].z;
    float3 oc = eye - O;
    float b = dot(oc, rd);
    float t = -b + sqrt(max(b * b - (dot(oc, oc) - R * R), 0.0));
    float3 hit = eye + rd * t;
    bool ground = false;
    if (hit.y < yg && rd.y < 0.0) {
        hit = eye + rd * ((yg - eye.y) / rd.y);
        ground = true;
    }
    float3 d = normalize(hit - O);
    float2 fw = M.patch[1].xy;
    float az = atan2(d.x * -fw.y + d.z * fw.x, d.x * fw.x + d.z * fw.y);
    float el = asin(clamp(d.y, -1.0, 1.0));
    float u = clamp(0.5 + az * 0.31830989, 0.0, 1.0);
    float v = clamp((0.95993109 - el) / 2.35619449, 0.0, 1.0);
    float3 c = map.sample(mapS, float2(u, v)).rgb;
    float night = M.patch[3].x;
    float lumc = dot(c, float3(0.2126, 0.7152, 0.0722));
    c = mix(c, float3(lumc) * float3(0.85, 0.95, 1.2), 0.5 * night);
    c *= M.patch[1].w;
    float3 L = M.patch[2].xyz;
    float ls = M.patch[2].w;
    float3 sodium = float3(1.0, 0.42, 0.10);
    if (ground && ls > 0.0) {
        float3 tl = L - hit;
        float dl = length(tl);
        float E = max(tl.y, 0.0) / (dl * dl * dl);
        c += map.sample(mapS, float2(u, v)).rgb * sodium * ls * E * 6.0;
    }
    if (ls > 0.0) {
        float3 tl = L - eye;
        float cosA = dot(rd, normalize(tl));
        float a = acos(clamp(cosA, -1.0, 1.0));
        float far = length(tl);
        float halo = 0.06 / (1.0 + pow(a * far / 0.9, 2.0)) + 0.012 * exp(-a * 6.0);
        c += sodium * ls * halo * (0.6 + 0.8 * night);
    }
    return c;
}

struct LegacyVOut {
    float4 position [[position]];
    float pointSize [[point_size]];
    float3 viewPos;
    float3 normal;
    float2 uv;
    float4 color;
    float fogDepth;
    float3 llPos;
    float3 detPos;
    float3 detNrm;
    float4 extra;
    float3 smokeP;
    float portal;
    float portalDist;
    float3 useWear [[flat]];
};

struct LegacyFIn {
    float3 viewPos;
    float3 normal;
    float2 uv;
    float4 color;
    float fogDepth;
    float3 llPos;
    float3 detPos;
    float3 detNrm;
    float4 extra;
    float3 smokeP;
    float portal;
    float portalDist;
    float3 useWear [[flat]];
};

vertex LegacyVOut legacy_vs(uint vid [[vertex_id]], uint iid [[instance_id]],
                            device const float* verts [[buffer(0)]],
                            constant ObjectU& O [[buffer(1)]],
                            constant FrameU& F [[buffer(2)]],
                            device const float* rest [[buffer(3)]],
                            device const float4* colors [[buffer(4)]],
                            constant MaterialU& M [[buffer(5)]],
                            device const float4x4* instMats [[buffer(6)]],
                            device const float4* instCols [[buffer(7)]],
                            device const float4* instWear [[buffer(8)]])
{
    LegacyVOut o;
    int kind = legacy_kind(M.flags0.x);
    int patch = int(M.flags0.y + 0.5);
    bool has_map = (M.bits.x & 1u) != 0u;
    bool instanced = (M.bits.x & 1024u) != 0u;
    bool inst_color = (M.bits.x & 2048u) != 0u;
    bool size_atten = (M.bits.x & 8192u) != 0u;
    bool flip_sided = (M.bits.x & 128u) != 0u;
    bool portal = (M.bits.x & 32768u) != 0u;
    int vc = int(M.flags0.z + 0.5);
    bool vc_data = M.flags0.w > 0.5;

    float3 transformed = float3(0.0);
    float3 objectNormal = float3(0.0, 1.0, 0.0);
    float2 uv = float2(0.0);
    if (kind == 4) {
        float2 q = float2((vid & 1u) ? 0.5 : -0.5, (vid & 2u) ? 0.5 : -0.5);
        transformed = float3(q, 0.0);
        uv = q + 0.5;
    } else {
        device const float* v = verts + vid * 8u;
        transformed = float3(v[0], v[1], v[2]);
        objectNormal = float3(v[3], v[4], v[5]);
        uv = float2(v[6], v[7]);
    }
    float3 restPos = transformed;
    float3 restNrm = objectNormal;
    if (kind != 4) {
        device const float* r = rest + vid * 6u;
        restPos = float3(r[0], r[1], r[2]);
        restNrm = float3(r[3], r[4], r[5]);
    }
    // vertex colours
    float4 vColor = float4(1.0);
    if (vc == 3) vColor = vc_data ? float4(colors[vid].rgb, 1.0) : float4(0.0, 0.0, 0.0, 1.0);
    if (vc == 4) vColor = vc_data ? colors[vid] : float4(0.0, 0.0, 0.0, 1.0);
    if (inst_color) vColor.xyz *= instCols[iid].xyz;
    // House shadows: the body boils out along its normals in the dark
    o.extra = float4(0.0);
    o.smokeP = restPos;
    if (patch == 5 || patch == 6) {
        float uTime = M.patch[0].x, uSmoke = M.patch[0].y;
        float3 smN = normalize(objectNormal);
        float wisp = vColor.x;
        if (vc == 0) wisp = vc_data ? colors[vid].x : 0.0;
        float3 smQ = restPos * 11.0 + float3(0.0, -uTime * 2.2, 0.0);
        float smB = sin(smQ.x + 1.7 * sin(smQ.y * 0.7 + uTime * 1.9)) * sin(smQ.y * 0.8 + 1.3 * sin(smQ.z * 1.3 - uTime * 1.4)) * sin(smQ.z * 0.9 + smQ.x * 0.4 + uTime * 1.1);
        transformed += smN * (uSmoke * (0.004 + 0.02 * wisp) * (0.6 + 0.6 * smB) + (patch == 6 ? 0.011 * (1.0 - wisp) : 0.0));
        transformed.xz += uSmoke * wisp * wisp * 0.03 * float2(sin(uTime * 2.3 + restPos.y * 9.0), cos(uTime * 1.9 + restPos.y * 7.0));
        float3x3 nmW = float3x3(O.n0.xyz, O.n1.xyz, O.n2.xyz);
        float3 worldN = normalize(nmW * smN);
        float3 viewN = (F.view * float4(worldN, 0.0)).xyz;
        float4 smV = (F.view * O.model) * float4(transformed, 1.0);
        o.extra.y = abs(dot(normalize(viewN), normalize(-smV.xyz)));
        o.extra.z = (O.model * float4(transformed, 1.0)).y;
        o.extra.x = wisp;
    }
    // project
    float4x4 mvMat = F.view * O.model;
    float4 mvPosition;
    if (kind == 4) {
        mvPosition = mvMat * float4(0.0, 0.0, 0.0, 1.0);
        float2 scale = float2(length(O.model[0].xyz), length(O.model[1].xyz));
        if (!size_atten) scale *= -mvPosition.z;
        float2 aligned = (transformed.xy - (O.sprite.xy - float2(0.5))) * scale;
        float r = O.sprite.z;
        mvPosition.xy += float2(cos(r) * aligned.x - sin(r) * aligned.y, sin(r) * aligned.x + cos(r) * aligned.y);
    } else if (instanced) {
        mvPosition = mvMat * (instMats[iid] * float4(transformed, 1.0));
    } else {
        mvPosition = mvMat * float4(transformed, 1.0);
    }
    o.portal = 0.0;
    o.portalDist = length(mvPosition.xyz);
    o.fogDepth = -mvPosition.z;
    if (portal) {
        float3 pc = (F.view * float4(M.portal[0].xyz, 1.0)).xyz;
        float3 pn = (F.view * float4(M.portal[2].xyz, 0.0)).xyz;
        float sP = dot(mvPosition.xyz - pc, pn);
        float sE = dot(-pc, pn);
        if (sP < 0.0 && sE > 0.0) {
            float t = dot(pc, pn) / dot(mvPosition.xyz, pn);
            float dp = t * o.portalDist;
            float near = 1.0 - saturate(log(max(o.portalDist, 0.3) / 0.3) / 6.9077553);
            mvPosition.xyz *= t * (1.0 - M.portal[2].w * near / max(dp, 0.05));
            o.portal = 1.0;
        }
    }
    o.position = F.proj * mvPosition;
    o.viewPos = -mvPosition.xyz;
    o.pointSize = 1.0;
    if (kind == 3) {
        o.pointSize = M.misc.y;
        if (size_atten) o.pointSize *= (F.viewport.y * 0.5) / -mvPosition.z;
    }
    float3 tn = objectNormal;
    if (instanced) {
        float3x3 im = float3x3(instMats[iid][0].xyz, instMats[iid][1].xyz, instMats[iid][2].xyz);
        tn /= float3(dot(im[0], im[0]), dot(im[1], im[1]), dot(im[2], im[2]));
        tn = im * tn;
    }
    float3x3 nm = float3x3(O.n0.xyz, O.n1.xyz, O.n2.xyz);
    tn = nm * tn;
    if (flip_sided) tn = -tn;
    float3 vn = (F.view * float4(tn, 0.0)).xyz;
    o.normal = normalize(vn);
    float3 mt0 = M.map_t0.xyz, mt1 = M.map_t1.xyz;
    o.uv = float2(dot(mt0, float3(uv, 1.0)), dot(mt1, float3(uv, 1.0)));
    if (patch == 1 && has_map && instanced) {
        float4x4 imx = instMats[iid];
        float4 awp = O.model * imx * float4(restPos, 1.0);
        float3 an = normalize(float3x3(imx[0].xyz, imx[1].xyz, imx[2].xyz) * restNrm);
        float topY = imx[3].y + 0.5 * length(imx[1].xyz);
        float vsc = M.arch.z > 0.5 ? max(M.arch.y, topY) : M.arch.y;
        float2 wuv;
        if (abs(an.y) > 0.5) wuv = awp.xz / M.arch.x + M.arch.w;
        else if (abs(an.x) > 0.5) wuv = float2((an.x > 0.0 ? -awp.z : awp.z) / M.arch.x, awp.y / vsc);
        else wuv = float2((an.z > 0.0 ? awp.x : -awp.x) / M.arch.x, awp.y / vsc);
        o.uv = wuv;
    }
    o.color = vColor;
    o.llPos = (float4(mvPosition.xyz - F.view[3].xyz, 0.0) * F.view).xyz;
    o.detPos = restPos;
    o.detNrm = restNrm;
    o.useWear = (instanced && O.pad.w > 0.5) ? instWear[iid].xyz : O.pad.xyz;
    return o;
}

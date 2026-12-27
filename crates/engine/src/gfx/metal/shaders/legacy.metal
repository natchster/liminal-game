// Legacy pipeline: G-buffer surface prep, deferred tile-clustered lighting into
// the encoded scene buffer, the forward pass for transparents / sprites /
// points / lines, the grade + CSS filter composite and the final present blit.

// Per-draw local light list of a forward Lambert/Phong draw (nearest 96 lights
// whose reach touches the draw's bounding sphere; layout matches legacy.rs).
struct LegacyLightListU {
    uint count;
    uint pad[3];
    uint idx[96];
};

struct LegacyGBufOut {
    float4 albedo [[color(0)]];   // rgb: surface colour (diffuse * detail/wear), a: alpha
    float4 normal [[color(1)]];   // xyz: world-space shading normal
    float4 emissive [[color(2)]]; // rgb: emissive (lit) or diffuse (unlit), a: 1 lit / 0 unlit
    float4 spec [[color(3)]];     // rgb: specular colour, a: shininess
    float4 aux [[color(4)]];      // x: material slot, y: floor height, z: specular strength, w: beyond dist (-1 none)
};

fragment LegacyGBufOut legacy_gbuf_fs(LegacyFIn in [[stage_in]], bool front [[front_facing]],
    constant MaterialU& M [[buffer(0)]],
    constant FrameU& F [[buffer(2)]],
    texture2d<float> map [[texture(0)]],
    texture2d<float> bump [[texture(2)]],
    sampler mapS [[sampler(0)]],
    sampler bumpS [[sampler(2)]])
{
    int patch = int(M.flags0.y + 0.5);
    bool has_map = (M.bits.x & 1u) != 0u;
    bool has_bump = (M.bits.x & 2u) != 0u;
    bool flip_y = (M.bits.x & 4u) != 0u;
    bool alpha_test = (M.bits.x & 32u) != 0u;
    bool double_side = (M.bits.x & 64u) != 0u;
    bool flat = (M.bits.x & 256u) != 0u;
    bool wear = (M.bits.x & 512u) != 0u;
    bool inst_color = (M.bits.x & 2048u) != 0u;
    bool portal = (M.bits.x & 32768u) != 0u;
    int vc = int(M.flags0.z + 0.5);

    LegacyGBufOut o;
    o.albedo = float4(0.0);
    o.normal = float4(0.0, 1.0, 0.0, 0.0);
    o.emissive = float4(0.0);
    o.spec = float4(0.0);
    float slotF = float(M.flags1.x);
    float beyondDist = -1.0;

    if (patch == 8) {
        float3 wv = windowView(in.llPos, F, M, map, mapS);
        o.emissive = float4(wv, 1.0);
        o.aux = float4(slotF, in.useWear.z, 1.0, -1.0);
        return o;
    }

    float4 diffuseColor = M.base_color;
    float3 mapColor = float3(1.0);
    if (has_map) {
        float2 uv = in.uv;
        if (flip_y) uv.y = 1.0 - uv.y;
        float4 mapSample = map.sample(mapS, uv);
        mapColor = mapSample.rgb;
        diffuseColor *= mapSample;
    }
    if (vc == 3 || inst_color) diffuseColor.rgb *= in.color.rgb;
    if (vc == 4) diffuseColor *= in.color;
    if (patch == 5 || patch == 6) {
        float uTime = M.patch[0].x, uSmoke = M.patch[0].y;
        float wisp = in.extra.x, rim = in.extra.y, floorY = in.extra.z;
        float smFloor = mix(1.0, smoothstep(0.02, 0.4, floorY), uSmoke);
        float smWisp = mix(1.0 - smoothstep(0.0, 0.3, wisp), 1.0 - 0.85 * wisp, uSmoke);
        if (patch == 6) diffuseColor.a *= smWisp * smFloor;
        else {
            float3 sp = in.smokeP;
            float smDrift = 0.6 + 0.4 * sin(sp.x * 21.0 + uTime * 1.3 + 2.0 * sin(sp.y * 13.0 - uTime * 2.1)) * sin(sp.y * 17.0 + sp.z * 9.0 - uTime * 1.6);
            diffuseColor.a *= mix(1.0, smoothstep(0.04, 0.6, rim) * smDrift, uSmoke) * smFloor * smWisp;
        }
    }
    if (alpha_test && diffuseColor.a < M.misc.x) discard_fragment();
    bool beyond = portal && in.portal > 0.5;
    if (beyond) {
        float3 pw = in.llPos - M.portal[0].xyz;
        if (abs(dot(pw, M.portal[1].xyz)) > M.portal[0].w || abs(dot(pw - dot(pw, M.portal[2].xyz) * M.portal[2].xyz, normalize(cross(M.portal[2].xyz, M.portal[1].xyz)))) > M.portal[1].w) discard_fragment();
        beyondDist = in.portalDist;
    }

    int kind = legacy_kind(M.flags0.x);
    if (kind == 1 || kind == 2) {
        float3 totalEmissive = M.emissive.rgb;
        if (patch == 7) totalEmissive *= in.color.rgb;
        float faceDirection = front ? 1.0 : -1.0;
        float3 normal;
        if (flat) {
            float3 fdx = dfdx(in.viewPos), fdy = dfdy(in.viewPos);
            normal = normalize(cross(fdx, fdy));
        } else {
            normal = normalize(in.normal);
            if (double_side) normal *= faceDirection;
        }
        float specularStrength = 1.0;
        float detK = 1.0;
        if ((patch == 2 || patch == 4) && has_bump) {
            float sc = M.patch[0].x;
            float H = detH(in.detPos, in.detNrm, sc, bump, bumpS);
            float2 dHdxy = M.misc.z * float2(dfdx(H), dfdy(H));
            float3 surf = -in.viewPos;
            float3 sX = normalize(dfdx(surf)), sY = normalize(dfdy(surf));
            float3 R1 = cross(sY, normal), R2 = cross(normal, sX);
            float fDet = dot(sX, R1) * faceDirection;
            float3 grad = sign(fDet) * (dHdxy.x * R1 + dHdxy.y * R2);
            normal = normalize(abs(fDet) * normal - grad);
            float wet = M.patch[0].y;
            specularStrength = wet > 0.0 ? wet * mix(0.3, 1.15, smoothstep(0.42, 0.6, detH(in.detPos * 0.29, in.detNrm, sc, bump, bumpS))) : 0.0;
            detK = 1.0 - M.patch[0].z * (1.0 - smoothstep(0.3, 0.5, H));
        }
        if (patch == 1 && has_bump) {
            float3 an = abs(inverseTransformDirection(normal, F.view));
            float3 P = in.llPos;
            float2 duv = (an.y > 0.5 ? P.xz : (an.x > an.z ? P.zy : P.xy)) * M.patch[0].x;
            float H = bump.sample(bumpS, duv).r;
            float2 dHdxy = float2(dfdx(H), dfdy(H));
            detK = 1.0 + M.patch[0].y * (H - 0.5) * 2.0;
            float rel = M.patch[0].z * (1.0 - smoothstep(0.6, 2.0, length(fwidth(duv)) * float(bump.get_width())));
            float3 surf = -in.viewPos;
            float3 sX = normalize(dfdx(surf)), sY = normalize(dfdy(surf));
            float3 R1 = cross(sY, normal), R2 = cross(normal, sX);
            float fDet = dot(sX, R1) * faceDirection;
            float3 grad = sign(fDet) * (rel * dHdxy.x * R1 + rel * dHdxy.y * R2);
            normal = normalize(abs(fDet) * normal - grad);
        }
        if ((patch == 0 || patch == 1) && has_map && !flat && !(patch == 1 && has_bump)) {
            // Micro relief: the colour map's own luminance is the height field, so
            // grout, grain and seams catch the light without a second texture. It
            // fades once a texel shrinks under a pixel (where the gradient would
            // only be mip noise).
            float lum = dot(mapColor, float3(0.2126, 0.7152, 0.0722));
            float2 fw = fwidth(in.uv) * float2(float(map.get_width()), float(map.get_height()));
            float rel = 1.0 - smoothstep(0.75, 2.25, max(fw.x, fw.y));
            float2 dHdxy = (1.15 * rel) * float2(dfdx(lum), dfdy(lum));
            float3 surf = -in.viewPos;
            float3 sX = normalize(dfdx(surf)), sY = normalize(dfdy(surf));
            float3 R1 = cross(sY, normal), R2 = cross(normal, sX);
            float fDet = dot(sX, R1) * faceDirection;
            float3 grad = sign(fDet) * (dHdxy.x * R1 + dHdxy.y * R2);
            normal = normalize(abs(fDet) * normal - grad);
        }
        if (patch == 3) {
            float smEyeF = clamp(dot(normal, normalize(in.viewPos)), 0.0, 1.0);
            totalEmissive *= mix(float3(0.62, 0.64, 0.7), float3(1.0), pow(smEyeF, 1.2));
        }
        float3 wN = inverseTransformDirection(normal, F.view);
        float3 diff = diffuseColor.rgb * detK;
        float3 spec = M.specular.rgb;
        float shin = M.specular.a;
        if (wear) {
            if (has_map) diff = limitChroma(diff);
            float3 q = in.detPos;
            float3 q3 = q * 37.0 + 3.7;
            float fine = 1.0 - saturate(length(fwidth(q3)) * 0.7);
            float n = 0.5 * vnoise(q * 3.5) + 0.3 * vnoise(q * 11.0 + 7.31) + 0.2 * mix(0.5, vnoise(q3), fine);
            float m = clamp((n - 0.5) * 3.2, -1.0, 1.0);
            float w = M.surf.x;
            diff *= 1.0 + w * 0.14 * m;
            float y = in.llPos.y - in.useWear.z;
            float low = (1.0 - smoothstep(0.02, 0.55, y)) * smoothstep(-0.3, 0.0, y);
            float grime = w * saturate(0.3 * saturate(-m) + low * (0.45 + 0.3 * saturate(-m)));
            diff *= mix(float3(1.0), float3(0.74, 0.70, 0.62), grime);
            float u = M.surf.z * in.useWear.x;
            if (u > 0.0) {
                float uc = M.surf.z * in.useWear.y;
                float up = smoothstep(0.45, 0.9, wN.y);
                float side = 1.0 - smoothstep(0.3, 0.8, abs(wN.y));
                float dry = smoothstep(-0.3, 0.0, y);
                float3 Pv = -in.viewPos;
                float3 Nv = normalize(in.normal) * (double_side ? faceDirection : 1.0);
                float3 dpx = dfdx(Pv), dpy = dfdy(Pv);
                float3 dnx = dfdx(Nv), dny = dfdy(Nv);
                float curv = flat ? 0.0 : dot(dnx, dpx) / max(dot(dpx, dpx), 1e-12) + dot(dny, dpy) / max(dot(dpy, dpy), 1e-12);
                float wide = smoothstep(0.6, 1.8, 1.4 / max(abs(curv), 1.0) / max(length(fwidth(Pv)), 1e-5));
                float convex = smoothstep(40.0, 180.0, curv) * wide;
                float crease = smoothstep(40.0, 180.0, -curv) * wide;
                float lum = dot(diff, float3(0.2126, 0.7152, 0.0722));
                float sheet = double_side ? 0.0 : 1.0;
                float3 qc = q * 70.0 + 9.2;
                float chipF = 1.0 - saturate(length(fwidth(qc)) * 0.6);
                float knock = u * saturate(0.35 * (1.0 - smoothstep(0.0, 0.6, y)) * dry + convex);
                float chip = (1.0 - smoothstep(0.0, 0.03, 0.96 - 0.28 * knock - vnoise(qc))) * chipF * sheet * uc;
                float rub = u * convex * (0.35 + 0.65 * smoothstep(0.4, 0.7, n)) * sheet;
                float3 paler = min(mix(diff, float3(lum), 0.55) * 1.4 + 0.03, float3(0.75));
                float3 greyed = mix(diff, float3(lum), 0.5) * float3(0.66, 0.62, 0.56);
                diff = mix(diff, mix(paler, greyed, smoothstep(0.12, 0.35, lum)), saturate(0.8 * rub));
                diff = mix(diff, paler, chip);
                float bare = saturate(max(rub, chip));
                float3 qs = float3(q.x * 9.0, q.y * 140.0, q.z * 9.0) + 2.7;
                float scuffF = 1.0 - saturate(fwidth(qs.y) * 0.6);
                float scuff = smoothstep(0.7, 0.88, vnoise(qs)) * scuffF * side * (1.0 - smoothstep(0.12, 0.45, y)) * dry * u;
                float tide = 0.08 + 0.1 * n;
                float foot = (1.0 - smoothstep(tide - 0.03, tide, y)) * dry * (1.0 - 0.7 * up);
                float splash = (1.0 - smoothstep(0.0, 0.45, y)) * dry * side * smoothstep(0.35, 0.65, n);
                float tideLine = (1.0 - smoothstep(0.0, 0.012, abs(y - tide + 0.006))) * dry * side;
                diff *= mix(float3(1.0), float3(0.62, 0.57, 0.49), saturate(0.55 * foot + 0.25 * splash + 0.35 * tideLine + 0.45 * scuff + 0.45 * crease));
                float dust = up * (0.3 + 0.7 * smoothstep(0.3, 0.7, n));
                float film = (1.0 - up) * smoothstep(-0.5, 0.1, wN.y) * (0.6 + 0.4 * n);
                diff = mix(diff, float3(0.30, 0.285, 0.26), 0.45 * dust + 0.09 * film);
                spec *= (1.0 - 0.6 * dust) * (1.0 - 0.5 * bare);
            }
        }
        o.albedo = float4(diff, diffuseColor.a);
        o.normal = float4(wN, 0.0);
        o.emissive = float4(totalEmissive, 1.0);
        o.spec = float4(spec, shin);
        o.aux = float4(slotF, in.useWear.z, specularStrength, beyondDist);
        return o;
    }
    // unlit
    o.albedo = float4(diffuseColor.rgb, diffuseColor.a);
    o.emissive = float4(diffuseColor.rgb, 0.0);
    o.aux = float4(slotF, in.useWear.z, 1.0, beyondDist);
    return o;
}

fragment float4 legacy_lighting_fs(FsIn in [[stage_in]],
    constant FrameU& F [[buffer(2)]],
    device const GpuLight* lights [[buffer(0)]],
    device const uint* grid [[buffer(1)]],
    device const MaterialU* mats [[buffer(4)]],
    texture2d<float, access::read> g_albedo [[texture(0)]],
    texture2d<float, access::read> g_normal [[texture(1)]],
    texture2d<float, access::read> g_emissive [[texture(2)]],
    depth2d<float, access::read> depth_tex [[texture(3)]],
    texture2d<float, access::read> g_spec [[texture(4)]],
    texture2d<float, access::read> g_aux [[texture(5)]],
    texture2d<float> llMap [[texture(6)]],
    texture2d<float, access::read> ao_tex [[texture(7)]],
    sampler llS [[sampler(0)]])
{
    uint2 px = min(uint2(in.pos.xy), uint2(F.counts2.y - 1u, F.counts2.z - 1u));
    float depth = depth_tex.read(px);
    if (depth >= 0.999999) {
        return float4(legacy_background_oetf(F.background.rgb), 1.0);
    }
    float2 uv = (float2(px) + 0.5) * F.viewport.zw;
    float3 P = world_from_uv_depth(F.inv_view_proj, uv, depth);
    float3 viewP = (F.view * float4(P, 1.0)).xyz;
    float fogDepth = -viewP.z;
    float4 d0 = g_albedo.read(px);
    float4 d1 = g_normal.read(px);
    float4 d2 = g_emissive.read(px);
    float4 d3 = g_spec.read(px);
    float4 d4 = g_aux.read(px);
    uint slot = uint(d4.x + 0.5);
    MaterialU M = mats[slot];
    int patch = int(M.flags0.y + 0.5);
    int shadingId = int(M.flags0.x + 0.5);
    if (patch == 8) {
        return float4(srgbOETF(d2.rgb), 1.0);
    }
    bool opaque = (M.bits.x & 16u) != 0u;
    bool use_fog = (M.bits.x & 8u) != 0u;
    bool portal = (M.bits.x & 32768u) != 0u;
    bool beyond = portal && d4.w >= 0.0;
    float3 outgoing;
    float alpha = d0.a;
    // The surface's geometric normal from the depth buffer (derivatives taken
    // in uniform flow): micro relief perturbs wN for direct light and
    // reflections, but the light map and corner shading must see the real
    // surface or their samples shift across bright tiles.
    float3 rawGN = cross(dfdx(P), dfdy(P));
    float gLen = length(rawGN);
    float3 gN = gLen > 1e-12 ? rawGN / gLen : float3(0.0);
    if (d2.a > 0.5) {
        float3 diff = d0.rgb;
        float3 totalEmissive = d2.rgb;
        float3 spec = d3.rgb;
        float shin = d3.a;
        float specularStrength = d4.z;
        float3 wN = normalize(d1.xyz);
        if (gLen <= 1e-12) {
            gN = wN;
        } else {
            if (dot(gN, wN) < 0.0) gN = -gN;
            if (dot(gN, wN) < 0.3) gN = wN;
        }
        float occ = 1.0;
        if ((F.counts2.w & 2u) != 0u) occ = mix(1.0, ao_tex.read(px).r, 0.9);
        float3 directDiffuse = float3(0.0), directSpecular = float3(0.0);
        if (!beyond) {
            uint2 tile = px / 16u;
            uint off = (tile.y * F.counts.x + tile.x) * TILE_STRIDE;
            uint count = grid[off];
            for (uint li = 0u; li < count; li++) {
                uint k = grid[off + 1u + li];
                GpuLight l = lights[k];
                float3 lv = l.pos_radius.xyz - P;
                float dist = length(lv);
                float3 Ldir = normalize(lv);
                float3 Lcol;
                if (l.spot_shadow.y < 0.5) {
                    Lcol = l.color_intensity.rgb * distanceAttenuation(dist, l.extra.y, l.extra.x);
                } else {
                    float3 sdir = normalize(l.dir_outer.xyz);
                    float angleCos = dot(Ldir, -sdir);
                    float att = smoothstep(l.dir_outer.w, l.spot_shadow.x, angleCos);
                    if (att <= 0.0) continue;
                    Lcol = l.color_intensity.rgb * att * distanceAttenuation(dist, l.extra.y, l.extra.x);
                }
                float dotNL = saturate(dot(wN, Ldir));
                float3 irr = dotNL * Lcol;
                directDiffuse += irr * BRDF_Lambert(diff);
                if (shadingId == 3) {
                    float3 viewDir = normalize(F.eye_time.xyz - P);
                    directSpecular += irr * BRDF_LegacyGGX(Ldir, viewDir, wN, spec, shin) * specularStrength;
                }
            }
        }
        float3 irradiance = F.ambient_extra.rgb + mix(F.ambient_ground.rgb, F.ambient_sky.rgb, 0.5 * dot(gN, F.hemi_dir.xyz) + 0.5);
        float aoCorner = 1.0;
        float floorY = d4.y;
        float floorK = 1.0;
        float llK = 0.0;
        if (beyond) {
            irradiance = mix(M.portal[3].rgb * 0.3, M.portal[3].rgb, 0.5 * gN.y + 0.5);
        } else if (F.ll_params.x > 0.5) {
            float4 llO = llAt(P + gN * 0.8, F, llMap, llS);
            llK = llO.r * F.ll_params.y;
            irradiance += (1.0 - llK) * (F.ll_amb.rgb + mix(F.ll_gnd.rgb, F.ll_sky.rgb, 0.5 * gN.y + 0.5));
            bool gaps = F.ll_params.w > 0.5;
            float have = gaps ? llO.b : 1.0;
            float floorCode = llO.a * 255.0 / max(have, 1.0 / 255.0);
            bool held = have * 255.0 > 0.5 && floorCode > 0.5;
            float mapY = floorCode * F.ll_look.w + F.ll_look.z;
            if (M.surf.z > 0.0) {
                if (held && !gaps) floorY = min(floorY, mapY);
            } else if (held) {
                floorY = mapY;
                floorK = smoothstep(0.0, 0.5, have);
            } else {
                floorY = -1.0e4;
            }
            if (patch <= 2 && F.ll_look.y > 0.0) {
                float open = smoothstep(0.0, 1.0, llO.g);
                float under = 1.0 - smoothstep(0.3, 0.8, abs(gN.y));
                float toCeil = llO.b * 10.0 - P.y;
                float top = mix(1.0, smoothstep(-0.05, 0.6, toCeil), under);
                aoCorner = mix(1.0, mix(0.45, 1.0, open) * mix(0.6, 1.0, top), F.ll_look.y);
            }
        }
        float ao = 1.0;
        if (patch <= 2) {
            float overFloor = P.y - floorY;
            ao = mix(0.55, 1.0, max(smoothstep(0.0, 0.45, overFloor), smoothstep(0.0, 0.25, -overFloor)));
            ao = mix(1.0, ao, F.ll_look.x * floorK * (1.0 - smoothstep(0.3, 0.8, gN.y)));
        }
        float3 indirectDiffuse = irradiance * BRDF_Lambert(diff) * ao * aoCorner * occ;
        // Glossy ambient: the hemisphere/light map seen along the reflected view
        // ray, Fresnel-weighted and held back on rough surfaces, so glazed tile,
        // paint and props carry the place's light in their sheen.
        float3 ambientSpec = float3(0.0);
        if (shadingId == 3 && !beyond) {
            float3 viewDir = normalize(F.eye_time.xyz - P);
            float NdotV = saturate(dot(wN, viewDir));
            float rough = legacy_roughness(shin);
            float3 F0 = spec * specularStrength;
            float3 Fs = F0 + (max(float3(1.0 - rough), F0) - F0) * pow(1.0 - NdotV, 5.0);
            float3 R = reflect(-viewDir, wN);
            float3 env = (1.0 - llK) * (F.ll_amb.rgb + mix(F.ll_gnd.rgb, F.ll_sky.rgb, 0.5 * R.y + 0.5));
            env += F.ambient_extra.rgb * 0.35 + mix(F.ambient_ground.rgb, F.ambient_sky.rgb, 0.5 * R.y + 0.5);
            ambientSpec = env * Fs * ((1.0 - 0.65 * rough) * ao * aoCorner * occ * 0.6);
        }
        outgoing = directDiffuse + indirectDiffuse + directSpecular + totalEmissive + ambientSpec;
        if (patch == 4) {
            float3 over = max(outgoing - 0.5, 0.0);
            outgoing = min(outgoing, 0.5) + 0.143 * log(1.0 + over / 0.143);
        } else if (patch <= 2 && M.surf.y > 0.5) {
            outgoing = filmShoulder(outgoing);
        }
    } else {
        outgoing = d2.rgb;
    }
    if (opaque) alpha = 1.0;
    float4 col = float4(srgbOETF(outgoing), alpha);
    if (beyond) {
        float hz = 1.0 - exp(-M.portal[3].w * d4.w);
        col.rgb = mix(col.rgb, srgbOETF(M.portal[3].rgb * 0.6), hz);
    } else if (use_fog) {
        float llFogK = (F.ll_params.x > 0.5) ? llAt(P, F, llMap, llS).r * F.ll_params.y : 0.0;
        float d = F.fog.a * mix(1.0, F.ll_params.z, llFogK);
        float fogFactor = 1.0 - exp(-d * d * fogDepth * fogDepth);
        float3 fogCol = mix(F.fog.rgb, F.ll_fog_lit.rgb, llFogK);
        col.rgb = mix(col.rgb, fogCol, fogFactor);
    }
    return float4(col.rgb, 1.0);
}

// Screen-space mirror trace through the opaque depth buffer, shared by the
// opaque SSR pass and the forward pass's translucent Phong surfaces. Returns
// the linear reflection to add to the lit colour (zero on a miss).
static inline float3 legacy_ssr_reflect(constant FrameU& F, float3 P, float3 N, float3 V, float3 specular, float rough, float2 frag_xy,
    depth2d<float, access::read> depth_tex, texture2d<float> scene_tex, sampler lin_samp)
{
    float intensity = F.ssr_ssao.x;
    if ((F.counts2.w & 4u) == 0u || intensity <= 0.0) return float3(0.0);
    float gloss = 1.0 - rough;
    float weight = smoothstep(0.42, 0.62, gloss);
    if (weight <= 0.002) return float3(0.0);
    if (max(specular.r, max(specular.g, specular.b)) < 0.012) return float3(0.0);
    float NdotV = max(dot(N, V), 1e-4);
    float3 F0 = specular;
    float3 Fs = F0 + (max(float3(1.0 - rough), F0) - F0) * pow(1.0 - NdotV, 5.0);
    float3 R = reflect(-V, N);
    float2 px = floor(frag_xy);
    float j = interleaved_gradient_noise(px);
    float3 up_axis = abs(N.y) < 0.99 ? float3(0.0, 1.0, 0.0) : float3(1.0, 0.0, 0.0);
    float3 T = normalize(cross(up_axis, N));
    float3 B = cross(N, T);
    float spread = rough * 0.22;
    R = normalize(R + (T * (fract(j * 7.31) - 0.5) + B * (fract(j * 13.7) - 0.5)) * spread);
    float3 origin = P + N * (0.03 + 0.02 * j);
    float max_dist = 6.0 + 12.0 * gloss;
    float t = 0.05 + 0.04 * fract(j * 5.7);
    float step_len = 0.07;
    float2 hit_uv = float2(0.0);
    bool hit = false;
    float hit_t = 0.0;
    uint fw = F.counts2.y;
    uint fh = F.counts2.z;
    for (int i = 0; i < 32; i++) {
        float3 S = origin + R * t;
        float4 clip = F.proj * (F.view * float4(S, 1.0));
        if (clip.w <= 0.0) break;
        float3 ndc = clip.xyz / clip.w;
        float2 suv = float2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
        if (suv.x < 0.01 || suv.x > 0.99 || suv.y < 0.01 || suv.y > 0.99) break;
        uint2 sp = min(uint2(suv * float2(float(fw), float(fh))), uint2(fw - 1u, fh - 1u));
        float sd = depth_tex.read(sp);
        if (sd < 0.999999) {
            float3 SP = world_from_uv_depth(F.inv_view_proj, suv, sd);
            float3 Sv = (F.view * float4(S, 1.0)).xyz;
            float3 SPv = (F.view * float4(SP, 1.0)).xyz;
            float diff_z = SPv.z - Sv.z;
            if (diff_z > 0.02 && diff_z < 0.3 + t * 0.12) {
                hit = true;
                hit_uv = suv;
                hit_t = t;
                break;
            }
        }
        t += step_len;
        step_len *= 1.11;
        if (t > max_dist) break;
    }
    if (!hit) return float3(0.0);
    float edge = smoothstep(0.0, 0.08, hit_uv.x) * (1.0 - smoothstep(0.92, 1.0, hit_uv.x)) * smoothstep(0.0, 0.08, hit_uv.y) * (1.0 - smoothstep(0.92, 1.0, hit_uv.y));
    float fade = 1.0 - saturate(hit_t / max_dist);
    float w = weight * fade * edge * intensity;
    float3 refl = srgbEOTF(scene_tex.sample(lin_samp, hit_uv).rgb);
    return refl * Fs * w;
}

fragment float4 legacy_forward_fs(LegacyFIn in [[stage_in]], bool front [[front_facing]], float2 pc [[point_coord]], float4 fragPos [[position]],
    constant FrameU& F [[buffer(2)]],
    constant MaterialU& M [[buffer(5)]],
    device const GpuLight* lights [[buffer(0)]],
    constant LegacyLightListU& LL [[buffer(6)]],
    texture2d<float> map [[texture(0)]],
    texture2d<float> llMap [[texture(1)]],
    texture2d<float> bump [[texture(2)]],
    depth2d<float, access::read> depth_tex [[texture(3)]],
    texture2d<float> scene_tex [[texture(4)]],
    sampler mapS [[sampler(0)]],
    sampler llS [[sampler(1)]],
    sampler bumpS [[sampler(2)]],
    sampler lin_samp [[sampler(3)]])
{
    int patch = int(M.flags0.y + 0.5);
    bool has_map = (M.bits.x & 1u) != 0u;
    bool has_bump = (M.bits.x & 2u) != 0u;
    bool flip_y = (M.bits.x & 4u) != 0u;
    bool use_fog = (M.bits.x & 8u) != 0u;
    bool opaque = (M.bits.x & 16u) != 0u;
    bool alpha_test = (M.bits.x & 32u) != 0u;
    bool double_side = (M.bits.x & 64u) != 0u;
    bool flat = (M.bits.x & 256u) != 0u;
    bool wear = (M.bits.x & 512u) != 0u;
    bool inst_color = (M.bits.x & 2048u) != 0u;
    bool portal = (M.bits.x & 32768u) != 0u;
    int vc = int(M.flags0.z + 0.5);
    int kind = legacy_kind(M.flags0.x);

    if (patch == 8) {
        return float4(srgbOETF(windowView(in.llPos, F, M, map, mapS)), 1.0);
    }
    float4 diffuseColor = M.base_color;
    if (has_map) {
        float2 uv = in.uv;
        if (kind == 3) {
            float2 p = float2(pc.x, 1.0 - pc.y);
            uv = float2(dot(M.map_t0.xyz, float3(p, 1.0)), dot(M.map_t1.xyz, float3(p, 1.0)));
        }
        if (flip_y) uv.y = 1.0 - uv.y;
        diffuseColor *= map.sample(mapS, uv);
    }
    if (vc == 3 || inst_color) diffuseColor.rgb *= in.color.rgb;
    if (vc == 4) diffuseColor *= in.color;
    if (patch == 5 || patch == 6) {
        float uTime = M.patch[0].x, uSmoke = M.patch[0].y;
        float wisp = in.extra.x, rim = in.extra.y, floorY = in.extra.z;
        float smFloor = mix(1.0, smoothstep(0.02, 0.4, floorY), uSmoke);
        float smWisp = mix(1.0 - smoothstep(0.0, 0.3, wisp), 1.0 - 0.85 * wisp, uSmoke);
        if (patch == 6) diffuseColor.a *= smWisp * smFloor;
        else {
            float3 sp = in.smokeP;
            float smDrift = 0.6 + 0.4 * sin(sp.x * 21.0 + uTime * 1.3 + 2.0 * sin(sp.y * 13.0 - uTime * 2.1)) * sin(sp.y * 17.0 + sp.z * 9.0 - uTime * 1.6);
            diffuseColor.a *= mix(1.0, smoothstep(0.04, 0.6, rim) * smDrift, uSmoke) * smFloor * smWisp;
        }
    }
    if (alpha_test && diffuseColor.a < M.misc.x) discard_fragment();
    bool beyond = portal && in.portal > 0.5;
    if (beyond) {
        float3 pw = in.llPos - M.portal[0].xyz;
        if (abs(dot(pw, M.portal[1].xyz)) > M.portal[0].w || abs(dot(pw - dot(pw, M.portal[2].xyz) * M.portal[2].xyz, normalize(cross(M.portal[2].xyz, M.portal[1].xyz)))) > M.portal[1].w) discard_fragment();
    }

    float3 outgoing;
    if (kind == 1 || kind == 2) {
        float3 totalEmissive = M.emissive.rgb;
        if (patch == 7) totalEmissive *= in.color.rgb;
        float faceDirection = front ? 1.0 : -1.0;
        float3 normal;
        if (flat) {
            float3 fdx = dfdx(in.viewPos), fdy = dfdy(in.viewPos);
            normal = normalize(cross(fdx, fdy));
        } else {
            normal = normalize(in.normal);
            if (double_side) normal *= faceDirection;
        }
        float specularStrength = 1.0;
        float glassDirt = 0.0;
        if (patch == 9) {
            glassDirt = saturate((has_map ? diffuseColor.r : 1.0) * M.patch[2].x);
            diffuseColor.rgb = M.patch[2].yzw;
        }
        float detK = 1.0;
        if ((patch == 2 || patch == 4) && has_bump) {
            float sc = M.patch[0].x;
            float H = detH(in.detPos, in.detNrm, sc, bump, bumpS);
            float2 dHdxy = M.misc.z * float2(dfdx(H), dfdy(H));
            float3 surf = -in.viewPos;
            float3 sX = normalize(dfdx(surf)), sY = normalize(dfdy(surf));
            float3 R1 = cross(sY, normal), R2 = cross(normal, sX);
            float fDet = dot(sX, R1) * faceDirection;
            float3 grad = sign(fDet) * (dHdxy.x * R1 + dHdxy.y * R2);
            normal = normalize(abs(fDet) * normal - grad);
            float wet = M.patch[0].y;
            specularStrength = wet > 0.0 ? wet * mix(0.3, 1.15, smoothstep(0.42, 0.6, detH(in.detPos * 0.29, in.detNrm, sc, bump, bumpS))) : 0.0;
            detK = 1.0 - M.patch[0].z * (1.0 - smoothstep(0.3, 0.5, H));
        }
        if (patch == 1 && has_bump) {
            float3 an = abs(inverseTransformDirection(normal, F.view));
            float3 P = in.llPos;
            float2 duv = (an.y > 0.5 ? P.xz : (an.x > an.z ? P.zy : P.xy)) * M.patch[0].x;
            float H = bump.sample(bumpS, duv).r;
            float2 dHdxy = float2(dfdx(H), dfdy(H));
            detK = 1.0 + M.patch[0].y * (H - 0.5) * 2.0;
            float rel = M.patch[0].z * (1.0 - smoothstep(0.6, 2.0, length(fwidth(duv)) * float(bump.get_width())));
            float3 surf = -in.viewPos;
            float3 sX = normalize(dfdx(surf)), sY = normalize(dfdy(surf));
            float3 R1 = cross(sY, normal), R2 = cross(normal, sX);
            float fDet = dot(sX, R1) * faceDirection;
            float3 grad = sign(fDet) * (rel * dHdxy.x * R1 + rel * dHdxy.y * R2);
            normal = normalize(abs(fDet) * normal - grad);
        }
        if (patch == 3) {
            float smEyeF = clamp(dot(normal, normalize(in.viewPos)), 0.0, 1.0);
            totalEmissive *= mix(float3(0.62, 0.64, 0.7), float3(1.0), pow(smEyeF, 1.2));
        }
        float3 geometryPosition = -in.viewPos;
        float3 geometryNormal = normal;
        float3 geometryViewDir = normalize(in.viewPos);
        float3 wN = inverseTransformDirection(geometryNormal, F.view);
        float3 Pw = in.llPos;
        float3 worldViewDir = normalize(F.eye_time.xyz - Pw);
        float3 directDiffuse = float3(0.0), directSpecular = float3(0.0);
        float3 diff = diffuseColor.rgb * detK;
        float3 spec = M.specular.rgb;
        float shin = M.specular.a;
        if (wear) {
            if (has_map) diff = limitChroma(diff);
            float3 q = in.detPos;
            float3 q3 = q * 37.0 + 3.7;
            float fine = 1.0 - saturate(length(fwidth(q3)) * 0.7);
            float n = 0.5 * vnoise(q * 3.5) + 0.3 * vnoise(q * 11.0 + 7.31) + 0.2 * mix(0.5, vnoise(q3), fine);
            float m = clamp((n - 0.5) * 3.2, -1.0, 1.0);
            float w = M.surf.x;
            diff *= 1.0 + w * 0.14 * m;
            float y = in.llPos.y - in.useWear.z;
            float low = (1.0 - smoothstep(0.02, 0.55, y)) * smoothstep(-0.3, 0.0, y);
            float grime = w * saturate(0.3 * saturate(-m) + low * (0.45 + 0.3 * saturate(-m)));
            diff *= mix(float3(1.0), float3(0.74, 0.70, 0.62), grime);
            float u = M.surf.z * in.useWear.x;
            if (u > 0.0) {
                float uc = M.surf.z * in.useWear.y;
                float up = smoothstep(0.45, 0.9, wN.y);
                float side = 1.0 - smoothstep(0.3, 0.8, abs(wN.y));
                float dry = smoothstep(-0.3, 0.0, y);
                float3 Pv = -in.viewPos;
                float3 Nv = normalize(in.normal) * (double_side ? faceDirection : 1.0);
                float3 dpx = dfdx(Pv), dpy = dfdy(Pv);
                float3 dnx = dfdx(Nv), dny = dfdy(Nv);
                float curv = flat ? 0.0 : dot(dnx, dpx) / max(dot(dpx, dpx), 1e-12) + dot(dny, dpy) / max(dot(dpy, dpy), 1e-12);
                float wide = smoothstep(0.6, 1.8, 1.4 / max(abs(curv), 1.0) / max(length(fwidth(Pv)), 1e-5));
                float convex = smoothstep(40.0, 180.0, curv) * wide;
                float crease = smoothstep(40.0, 180.0, -curv) * wide;
                float lum = dot(diff, float3(0.2126, 0.7152, 0.0722));
                float sheet = double_side ? 0.0 : 1.0;
                float3 qc = q * 70.0 + 9.2;
                float chipF = 1.0 - saturate(length(fwidth(qc)) * 0.6);
                float knock = u * saturate(0.35 * (1.0 - smoothstep(0.0, 0.6, y)) * dry + convex);
                float chip = (1.0 - smoothstep(0.0, 0.03, 0.96 - 0.28 * knock - vnoise(qc))) * chipF * sheet * uc;
                float rub = u * convex * (0.35 + 0.65 * smoothstep(0.4, 0.7, n)) * sheet;
                float3 paler = min(mix(diff, float3(lum), 0.55) * 1.4 + 0.03, float3(0.75));
                float3 greyed = mix(diff, float3(lum), 0.5) * float3(0.66, 0.62, 0.56);
                diff = mix(diff, mix(paler, greyed, smoothstep(0.12, 0.35, lum)), saturate(0.8 * rub));
                diff = mix(diff, paler, chip);
                float bare = saturate(max(rub, chip));
                float3 qs = float3(q.x * 9.0, q.y * 140.0, q.z * 9.0) + 2.7;
                float scuffF = 1.0 - saturate(fwidth(qs.y) * 0.6);
                float scuff = smoothstep(0.7, 0.88, vnoise(qs)) * scuffF * side * (1.0 - smoothstep(0.12, 0.45, y)) * dry * u;
                float tide = 0.08 + 0.1 * n;
                float foot = (1.0 - smoothstep(tide - 0.03, tide, y)) * dry * (1.0 - 0.7 * up);
                float splash = (1.0 - smoothstep(0.0, 0.45, y)) * dry * side * smoothstep(0.35, 0.65, n);
                float tideLine = (1.0 - smoothstep(0.0, 0.012, abs(y - tide + 0.006))) * dry * side;
                diff *= mix(float3(1.0), float3(0.62, 0.57, 0.49), saturate(0.55 * foot + 0.25 * splash + 0.35 * tideLine + 0.45 * scuff + 0.45 * crease));
                float dust = up * (0.3 + 0.7 * smoothstep(0.3, 0.7, n));
                float film = (1.0 - up) * smoothstep(-0.5, 0.1, wN.y) * (0.6 + 0.4 * n);
                diff = mix(diff, float3(0.30, 0.285, 0.26), 0.45 * dust + 0.09 * film);
                spec *= (1.0 - 0.6 * dust) * (1.0 - 0.5 * bare);
            }
        }
        uint nlights = beyond ? 0u : min(LL.count, 96u);
        for (uint k = 0u; k < nlights; k++) {
            GpuLight l = lights[LL.idx[k]];
            float3 lv = l.pos_radius.xyz - Pw;
            float dist = length(lv);
            float3 Ldir = normalize(lv);
            float3 Lcol;
            if (l.spot_shadow.y < 0.5) {
                Lcol = l.color_intensity.rgb * distanceAttenuation(dist, l.extra.y, l.extra.x);
            } else {
                float3 sdir = normalize(l.dir_outer.xyz);
                float angleCos = dot(Ldir, -sdir);
                float att = smoothstep(l.dir_outer.w, l.spot_shadow.x, angleCos);
                if (att <= 0.0) continue;
                Lcol = l.color_intensity.rgb * att * distanceAttenuation(dist, l.extra.y, l.extra.x);
            }
            float dotNL = saturate(dot(wN, Ldir));
            float3 irr = dotNL * Lcol;
            directDiffuse += irr * BRDF_Lambert(diff);
            if (kind == 2) directSpecular += irr * BRDF_LegacyGGX(Ldir, worldViewDir, wN, spec, shin) * specularStrength;
        }
        float3 irradiance = F.ambient_extra.rgb + mix(F.ambient_ground.rgb, F.ambient_sky.rgb, 0.5 * dot(wN, F.hemi_dir.xyz) + 0.5);
        float aoCorner = 1.0;
        float floorY = in.useWear.z;
        float floorK = 1.0;
        if (beyond) {
            irradiance = mix(M.portal[3].rgb * 0.3, M.portal[3].rgb, 0.5 * wN.y + 0.5);
        } else if (F.ll_params.x > 0.5) {
            float4 llO = llAt(in.llPos + wN * 0.8, F, llMap, llS);
            float llK = llO.r * F.ll_params.y;
            irradiance += (1.0 - llK) * (F.ll_amb.rgb + mix(F.ll_gnd.rgb, F.ll_sky.rgb, 0.5 * wN.y + 0.5));
            bool gaps = F.ll_params.w > 0.5;
            float have = gaps ? llO.b : 1.0;
            float floorCode = llO.a * 255.0 / max(have, 1.0 / 255.0);
            bool held = have * 255.0 > 0.5 && floorCode > 0.5;
            float mapY = floorCode * F.ll_look.w + F.ll_look.z;
            if (M.surf.z > 0.0) {
                if (held && !gaps) floorY = min(floorY, mapY);
            } else if (held) {
                floorY = mapY;
                floorK = smoothstep(0.0, 0.5, have);
            } else {
                floorY = -1.0e4;
            }
            if (patch <= 2 && F.ll_look.y > 0.0) {
                float open = smoothstep(0.0, 1.0, llO.g);
                float under = 1.0 - smoothstep(0.3, 0.8, abs(wN.y));
                float toCeil = llO.b * 10.0 - in.llPos.y;
                float top = mix(1.0, smoothstep(-0.05, 0.6, toCeil), under);
                aoCorner = mix(1.0, mix(0.45, 1.0, open) * mix(0.6, 1.0, top), F.ll_look.y);
            }
        }
        float ao = 1.0;
        if (patch <= 2) {
            float overFloor = in.llPos.y - floorY;
            ao = mix(0.55, 1.0, max(smoothstep(0.0, 0.45, overFloor), smoothstep(0.0, 0.25, -overFloor)));
            ao = mix(1.0, ao, F.ll_look.x * floorK * (1.0 - smoothstep(0.3, 0.8, wN.y)));
        }
        float3 indirectDiffuse = irradiance * BRDF_Lambert(diff) * ao * aoCorner;
        outgoing = directDiffuse + indirectDiffuse + directSpecular + totalEmissive;
        // Translucent Phong surfaces (the pool's water, a bottle's glass) reflect
        // the opaque room in front of them through the screen-space trace.
        if (kind == 2 && !opaque && patch == 0 && !beyond && max(diffuseColor.r, max(diffuseColor.g, diffuseColor.b)) > 0.02) {
            float3 add = legacy_ssr_reflect(F, Pw, wN, worldViewDir, spec * specularStrength, legacy_roughness(shin), fragPos.xy, depth_tex, scene_tex, lin_samp);
            outgoing += add / max(diffuseColor.a, 0.1);
        }
        if (patch == 9) {
            float cosT = saturate(abs(dot(geometryNormal, geometryViewDir)));
            float fr = M.patch[3].y + (1.0 - M.patch[3].y) * pow(1.0 - cosT, 5.0);
            float dirt = glassDirt;
            float2 dm = (in.uv - M.patch[1].xy) / max(M.patch[1].z, 1e-3);
            float mist = M.patch[1].w * (1.0 - smoothstep(0.35, 1.0, length(dm * float2(1.0, 1.3))));
            float milk = M.patch[3].x;
            float3 room = irradiance * M.patch[0].x;
            float3 back = M.patch[0].yzw;
            float3 dust = directDiffuse + indirectDiffuse + back * diff * 0.6;
            float a = saturate(dirt + milk + mist * 0.7 + fr * (1.0 - dirt));
            float3 prem = dust * dirt + (back * 0.8 + room * 0.3) * milk + back * mist * 0.55 + room * fr * (1.0 - dirt) + directSpecular;
            outgoing = prem / max(a, 1e-3);
            diffuseColor.a = a;
        }
        if (patch == 4) {
            float3 over = max(outgoing - 0.5, 0.0);
            outgoing = min(outgoing, 0.5) + 0.143 * log(1.0 + over / 0.143);
        } else if (patch <= 2 && M.surf.y > 0.5) {
            outgoing = filmShoulder(outgoing);
        }
    } else {
        outgoing = diffuseColor.rgb;
    }
    if (opaque) diffuseColor.a = 1.0;
    float4 col = float4(srgbOETF(outgoing), diffuseColor.a);
    if (beyond) {
        float hz = 1.0 - exp(-M.portal[3].w * in.portalDist);
        col.rgb = mix(col.rgb, srgbOETF(M.portal[3].rgb * 0.6), hz);
    } else if (use_fog) {
        float llFogK = (F.ll_params.x > 0.5) ? llLit(in.llPos, F, llMap, llS) : 0.0;
        float d = F.fog.a * mix(1.0, F.ll_params.z, llFogK);
        float fogFactor = 1.0 - exp(-d * d * in.fogDepth * in.fogDepth);
        float3 fogCol = mix(F.fog.rgb, F.ll_fog_lit.rgb, llFogK);
        col.rgb = mix(col.rgb, fogCol, fogFactor);
    }
    // Water seen through: the lit scene behind the surface is read where a ray
    // bent by the surface meets the bottom's plane (the depth behind), absorbed
    // along that path and filled with the water's colour; the pixel's own scene
    // is taken out of what the blend would keep, so the blend lands the bent
    // sample. (The scene texture is the lit buffer, bound when reflections are.)
    if (!opaque && patch == 0 && M.patch[0].x > 0.5 && diffuseColor.a > 0.05 && scene_tex.get_width() > 1) {
        float2 suv = fragPos.xy * F.viewport.zw;
        uint2 px = min(uint2(fragPos.xy), uint2(F.counts2.y - 1u, F.counts2.z - 1u));
        float db = depth_tex.read(px);
        float3 bottom = world_from_uv_depth(F.inv_view_proj, suv, db);
        float3 Pw = in.llPos;
        float3 Vw = normalize(F.eye_time.xyz - Pw);
        float3 wN = inverseTransformDirection(normalize(in.normal), F.view);
        if (dot(wN, Vw) < 0.0) wN = -wN;
        float3 refr = refract(-Vw, wN, 1.0 / max(M.patch[0].y, 1.01));
        if (dot(refr, refr) < 1e-6) refr = -Vw;
        // the bottom's plane taken for the basin's; a ray that would run far
        // through it (a grazing view) meets a wall first, and is not bent: the
        // scene straight behind is taken, absorbed along the straight path
        float t = refr.y < -1e-4 ? (bottom.y - Pw.y) / refr.y : 1.0e4;
        float3 Q = Pw + refr * min(t, 2.5);
        float4 qc = F.proj * (F.view * float4(Q, 1.0));
        float2 quv = qc.w > 0.0 ? float2(qc.x / qc.w * 0.5 + 0.5, 0.5 - qc.y / qc.w * 0.5) : suv;
        float4 sc = F.proj * (F.view * float4(Pw, 1.0));
        float ds = sc.z / sc.w;
        uint2 qp = min(uint2(quv * float2(F.counts2.y, F.counts2.z)), uint2(F.counts2.y - 1u, F.counts2.z - 1u));
        bool bent = t <= 2.5 && quv.x > 0.0 && quv.x < 1.0 && quv.y > 0.0 && quv.y < 1.0 && depth_tex.read(qp) > ds;
        if (!bent) {
            quv = suv;
            t = length(bottom - Pw);
        }
        float3 behind = scene_tex.sample(lin_samp, quv).rgb;
        float3 here = scene_tex.sample(lin_samp, suv).rgb;
        float3 trans = exp(-max(M.patch[1].rgb, 0.0) * t);
        float3 body = behind * trans + M.patch[2].rgb * M.patch[1].w * (1.0 - trans);
        col.rgb += (body - here) * (1.0 - diffuseColor.a) / diffuseColor.a;
        col.rgb = max(col.rgb, 0.0);
    }
    return col;
}

// Screen-space reflections for the legacy surface model: a mirror ray walked
// through the opaque depth buffer from every glossy Phong pixel (glazed tile,
// wet floors, paint, chrome), tinted by the material's specular colour and
// Fresnel, added to the lit scene. Pixels that do not reflect are copied whole.
fragment float4 legacy_ssr_fs(FsIn in [[stage_in]],
    constant FrameU& F [[buffer(0)]],
    device const MaterialU* mats [[buffer(1)]],
    depth2d<float, access::read> depth_tex [[texture(0)]],
    texture2d<float, access::read> g_normal [[texture(1)]],
    texture2d<float, access::read> g_emissive [[texture(2)]],
    texture2d<float, access::read> g_spec [[texture(3)]],
    texture2d<float, access::read> g_aux [[texture(4)]],
    texture2d<float> scene_tex [[texture(5)]],
    sampler lin_samp [[sampler(0)]])
{
    uint2 px = min(uint2(in.pos.xy), uint2(F.counts2.y - 1u, F.counts2.z - 1u));
    float2 uv = (float2(px) + 0.5) * F.viewport.zw;
    float3 base = scene_tex.sample(lin_samp, uv).rgb;
    if ((F.counts2.w & 4u) == 0u || F.ssr_ssao.x <= 0.0) return float4(base, 1.0);
    float depth = depth_tex.read(px);
    if (depth >= 0.999999) return float4(base, 1.0);
    if (g_emissive.read(px).a <= 0.5) return float4(base, 1.0);
    float4 aux = g_aux.read(px);
    if (aux.w >= 0.0) return float4(base, 1.0);
    uint slot = uint(aux.x + 0.5);
    if (slot >= uint(F.style.y)) return float4(base, 1.0);
    MaterialU M = mats[slot];
    int shadingId = int(M.flags0.x + 0.5);
    if (shadingId != 3) return float4(base, 1.0);
    int patch = int(M.flags0.y + 0.5);
    if (patch == 3 || patch == 5 || patch == 6 || patch == 8 || patch == 9) return float4(base, 1.0);
    float4 sp = g_spec.read(px);
    float3 specular = sp.rgb * aux.z;
    float rough = legacy_roughness(sp.a);
    if ((1.0 - rough) <= 0.42) return float4(base, 1.0);
    float3 P = world_from_uv_depth(F.inv_view_proj, uv, depth);
    float3 N = normalize(g_normal.read(px).xyz);
    float3 V = normalize(F.eye_time.xyz - P);
    float3 add = legacy_ssr_reflect(F, P, N, V, specular, rough, float2(px) + 0.5, depth_tex, scene_tex, lin_samp);
    if (add.r + add.g + add.b <= 0.0) return float4(base, 1.0);
    float3 cur = srgbEOTF(base) + add;
    return float4(srgbOETF(min(cur, float3(1.0))), 1.0);
}

static inline float3 legacy_grade(float3 c, float2 uv, float aspect) {
    float l = dot(c, float3(0.2126, 0.7152, 0.0722));
    c = mix(float3(l), c, 0.9);
    c = mix(c, c * c * (3.0 - 2.0 * c), 0.2);
    c = 0.018 + c * (1.0 - 0.018);
    float2 d = (uv - 0.5) * float2(aspect, 1.0);
    float r = length(d) / length(float2(aspect, 1.0) * 0.5);
    return c * (1.0 - 0.22 * smoothstep(0.25, 1.0, r * r));
}

static inline float fxaaLuma(float3 c) {
    return dot(c, float3(0.299, 0.587, 0.114));
}

// A light FXAA edge resolve on the single-sampled scene: the old 4x MSAA kept
// hard edges from sparking on a sub-pixel camera turn; this does the same in
// the composite pass without multisampled G-buffer targets.
static inline float3 legacyFxaa(float2 uv, texture2d<float> t, sampler s) {
    float2 rcp = 1.0 / float2(float(t.get_width()), float(t.get_height()));
    float3 rgbNW = t.sample(s, uv + float2(-1.0, -1.0) * rcp).rgb;
    float3 rgbNE = t.sample(s, uv + float2(1.0, -1.0) * rcp).rgb;
    float3 rgbSW = t.sample(s, uv + float2(-1.0, 1.0) * rcp).rgb;
    float3 rgbSE = t.sample(s, uv + float2(1.0, 1.0) * rcp).rgb;
    float3 rgbM = t.sample(s, uv).rgb;
    float lumaM = fxaaLuma(rgbM);
    float lumaNW = fxaaLuma(rgbNW), lumaNE = fxaaLuma(rgbNE);
    float lumaSW = fxaaLuma(rgbSW), lumaSE = fxaaLuma(rgbSE);
    float lumaMin = min(lumaM, min(min(lumaNW, lumaNE), min(lumaSW, lumaSE)));
    float lumaMax = max(lumaM, max(max(lumaNW, lumaNE), max(lumaSW, lumaSE)));
    float2 dir = float2(-((lumaNW + lumaNE) - (lumaSW + lumaSE)), (lumaNW + lumaSW) - (lumaNE + lumaSE));
    float dirReduce = max((lumaNW + lumaNE + lumaSW + lumaSE) * (0.25 * 0.25), 1.0 / 128.0);
    float rcpDirMin = 1.0 / (min(abs(dir.x), abs(dir.y)) + dirReduce);
    dir = clamp(dir * rcpDirMin, float2(-8.0), float2(8.0)) * rcp;
    float3 rgbA = 0.5 * (t.sample(s, uv + dir * (1.0 / 3.0 - 0.5)).rgb + t.sample(s, uv + dir * (2.0 / 3.0 - 0.5)).rgb);
    float3 rgbB = rgbA * 0.5 + 0.25 * (t.sample(s, uv + dir * -0.5).rgb + t.sample(s, uv + dir * 0.5).rgb);
    float lumaB = fxaaLuma(rgbB);
    if (lumaB < lumaMin || lumaB > lumaMax) return rgbA;
    return rgbB;
}

fragment float4 legacy_composite_fs(FsIn in [[stage_in]], constant FrameU& F [[buffer(0)]],
    texture2d<float> t [[texture(0)]], sampler s [[sampler(0)]])
{
    float aspect = float(t.get_width()) / float(max(t.get_height(), 1u));
    float3 c = legacy_grade(legacyFxaa(in.uv, t, s), in.uv, aspect);
    int n = int(F.filter_n.x);
    for (int k = 0; k < n; k++) {
        float4 c4 = float4(c, 1.0);
        c = clamp(float3(dot(F.filter_m[k * 3], c4), dot(F.filter_m[k * 3 + 1], c4), dot(F.filter_m[k * 3 + 2], c4)), 0.0, 1.0);
    }
    return float4(c, 1.0);
}

fragment float4 present_fs(FsIn in [[stage_in]], texture2d<float> src [[texture(0)]], sampler s [[sampler(0)]]) {
    return float4(src.sample(s, in.uv).rgb, 1.0);
}

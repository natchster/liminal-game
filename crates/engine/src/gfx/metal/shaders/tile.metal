kernel void tile_cull(uint2 gid [[thread_position_in_grid]],
    constant FrameU& f [[buffer(0)]],
    device const GpuLight* lights [[buffer(1)]],
    device uint* grid [[buffer(2)]],
    depth2d<float, access::read> depth_tex [[texture(0)]]) {
    if (gid.x >= f.counts.x || gid.y >= f.counts.y) return;
    uint w = f.counts2.y;
    uint h = f.counts2.z;
    uint base_x = gid.x * 16u;
    uint base_y = gid.y * 16u;
    float dmin = 1.0;
    float dmax = 0.0;
    bool any = false;
    for (uint sy = 0u; sy < 4u; sy++) {
        for (uint sx = 0u; sx < 4u; sx++) {
            uint px = min(base_x + sx * 4u + 2u, w - 1u);
            uint py = min(base_y + sy * 4u + 2u, h - 1u);
            float d = depth_tex.read(uint2(px, py));
            if (d < 0.999999) {
                any = true;
                dmin = min(dmin, d);
                dmax = max(dmax, d);
            }
        }
    }
    uint off = (gid.y * f.counts.x + gid.x) * TILE_STRIDE;
    if (!any) {
        grid[off] = 0u;
        return;
    }
    float2 suv0 = float2(float(base_x), float(base_y)) / float2(float(w), float(h));
    float2 suv1 = float2(float(min(base_x + 16u, w)), float(min(base_y + 16u, h))) / float2(float(w), float(h));
    float3 mn = float3(1e9);
    float3 mx = float3(-1e9);
    for (uint k = 0u; k < 4u; k++) {
        float2 c = float2((k & 1u) ? suv1.x : suv0.x, (k & 2u) ? suv1.y : suv0.y);
        float3 a = world_from_uv_depth(f.inv_view_proj, c, dmin);
        float3 b = world_from_uv_depth(f.inv_view_proj, c, dmax);
        mn = min(mn, min(a, b));
        mx = max(mx, max(a, b));
    }
    float3 center = (mn + mx) * 0.5;
    float radius = length(mx - mn) * 0.5 + 0.01;
    uint count = 0u;
    uint n = f.counts.z;
    for (uint i = 0u; i < n && count < MAX_TILE_LIGHTS; i++) {
        float3 lp = lights[i].pos_radius.xyz;
        float lr = lights[i].pos_radius.w;
        float3 dv = lp - center;
        float reach = lr + radius;
        if (dot(dv, dv) <= reach * reach) {
            grid[off + 1u + count] = i;
            count++;
        }
    }
    grid[off] = count;
}

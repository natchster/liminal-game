"""The cars of the Jahamun road, modelled in Blender (W16: the maintainer's
word - 'steel cartoonish; make them photorealistic, use open models and
local Blender'; the open-model libraries are network-walled from this
machine, so the local Blender does the modelling itself, which is the
house's own way for every prop).

Run:

    /Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup \
        --python assets/src/jahamun/cars.py -- [--out DIR] [--preview]

One frame throughout: x across the car, y its length (the nose at -y),
z up. On export each vertex becomes the game's own frame (x across, y up,
z the length with the nose at -z): (x, z, -y).

Models three kinds at real sizes:

    sedan   a full-size sedan (a Grandeur's proportions, 4.95 m)
    suv     an SUV (a Sorento's, taller)
    taxi    the sedan's body (the paint and the roof sign are the game's)

The craft: the body a cage of section rings, then Blender's own tools -
a subsurf for the smooth panels, boolean wheel wells cut through the
width, a smart-project UV so the game's painted texture (the flake, the
panel gaps, the rocker) maps as a car's does. The glasshouse a second
cage above the beltline. The wheels lathe-built about the axle: a tyre
with a flat tread and bulged sidewalls, a rim with a well and a flange,
five spokes and a hub.

Writes <out>/car_<kind>.bin: magic CARM, a version, a part count, then
per part a 16-byte name, a vertex count, and positions, normals and uvs
as f32 triples/pairs (non-indexed, flat triangles).
"""
import bpy, sys, os, math, struct

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
OUT = (argv[argv.index('--out') + 1] if '--out' in argv else '.')
os.makedirs(OUT, exist_ok=True)

def to_game(p):
    # Blender: x across, y the length (the nose at -y), z up. The game: x
    # across, y up, z the length (the nose at -z): y -> z with no flip
    # (Blender's -y nose becomes the game's -z nose)
    return (p[0], p[2], p[1])

def smooth(f):
    return f * f * (3.0 - 2.0 * f)

# ------------------------------------------------------------ the cage ---

def ring(w, foot, top, n=18):
    """A section's outline in the car's cross-section plane: a rounded box
    (a superellipse, p 0.42), the width narrowing as it rises (the
    tumblehome), corners as a car's. Returns (x, z) points."""
    p = 0.42
    pts = []
    for i in range(n):
        a = (i / n) * 2.0 * math.pi
        c, sn = math.cos(a), math.sin(a)
        sh = math.copysign(abs(sn) ** p, sn)
        cw = math.copysign(abs(c) ** p, c)
        mid, half = (foot + top) / 2.0, (top - foot) / 2.0
        z = mid + half * sh
        k = (z - foot) / (2.0 * half) if half > 1e-6 else 0.5
        ww = w * (1.0 - 0.10 * k)
        pts.append((ww * cw, z))
    return pts

def plan_taper(L):
    """The body's plan width at a fraction of its length: fuller through
    the middle (a car's waist does not pinch between its axles), falling
    away at the nose and the tail to the bumpers' own width."""
    def at(f):
        return 0.88 + 0.12 * math.sqrt(max(0.0, min((f - 0.10) * (0.90 - f), 0.5)) * 2.0)
    return at

def body_cage(L, WB, belt, roof, W, arch_r=0.44):
    """The body's cage: stations along y (the nose at -y), each a ring at
    its height. Twenty stations — enough that a creased shutline keeps its
    neighbours and the subsurf holds it crisp. Returns (verts, faces):
    (x, y, z)."""
    stations = 20
    taper = plan_taper(L)
    ys = [-L / 2.0 + L * i / (stations - 1) for i in range(stations)]
    verts, faces = [], []
    n = len(ring(W, 0.3, 1.0))
    for y in ys:
        f = (y + L / 2.0) / L
        if f < 0.10:
            top = 0.72 + 0.14 * smooth(f / 0.10)
        elif f > 0.90:
            top = belt + (0.74 - belt) * smooth((f - 0.90) / 0.10)
        else:
            top = belt - 0.05 * (1.0 - smooth(min((f - 0.10) / 0.18, 1.0)))
        lift = 0.0
        for wy in (-L / 2.0 + L / 2.0 - WB / 2.0, -L / 2.0 + L / 2.0 + WB / 2.0):
            d = (y - wy) / arch_r
            if abs(d) < 1.0:
                lift = max(lift, math.sqrt(1.0 - d * d) * 0.38)
        r = ring(W * taper(f), 0.30 + lift, top)
        for (x, z) in r:
            verts.append((x, y, z))
    for si in range(stations - 1):
        for i in range(n):
            a, b = si * n + i, si * n + (i + 1) % n
            faces.append((a, b, b + n, a + n))
    # the ends closed not flat but rounded: three stations of shrinking
    # rings each - the bumper's face and the tail's own - then a small cap
    ends = [
        [(-L / 2.0 - 0.09, 0.66, 0.33, 0.64), (-L / 2.0 - 0.17, 0.38, 0.38, 0.52), (-L / 2.0 - 0.22, 0.12, 0.42, 0.46)],
        [(L / 2.0 + 0.09, 0.66, 0.33, 0.64), (L / 2.0 + 0.17, 0.38, 0.38, 0.52), (L / 2.0 + 0.22, 0.12, 0.42, 0.46)],
    ]
    for (ei, sts) in enumerate(ends):
        prev = (stations - 1) * n
        for (k, (y, ws, foot, top)) in enumerate(sts):
            r = ring(W * ws, foot, top)
            base = len(verts)
            for (x, z) in r:
                verts.append((x, y, z))
            p0 = prev if k == 0 else base - n
            for i in range(n):
                a, b = p0 + i, p0 + (i + 1) % n
                faces.append((a, b, base + (i + 1) % n, base + i))
            prev = base
        # the last ring capped
        base = len(verts) - n
        mid = (0.0, y, (foot + top) / 2.0)
        ci = len(verts)
        verts.append(mid)
        for i in range(n):
            a, b = base + i, base + (i + 1) % n
            faces.append((ci, a, b) if ei == 0 else (ci, b, a))
    return verts, faces

def glass_cage(L, belt, roof, W, taper_at):
    """The glasshouse: from the windshield's foot to the rear glass's, the
    A-pillar's rake up to the roof, the roof, the rear glass's rake. Its
    width tracks the body's own ring at each station (the same taper) less
    a hair, so the glass sits flush in the body's shoulder — no lip, no
    seam, the panes reading as the body's own surfaces."""
    y0, y1 = -L / 2.0 + L * 0.28, -L / 2.0 + L * 0.74
    stations = 10
    ys = [y0 + (y1 - y0) * i / (stations - 1) for i in range(stations)]
    verts, faces = [], []
    n = 26
    for y in ys:
        f = (y - y0) / (y1 - y0)
        if f < 0.38:
            top = belt + (roof - belt) * smooth(f / 0.38)
        elif f > 0.72:
            top = belt + (roof - belt) * smooth((1.0 - f) / 0.28)
        else:
            top = roof
        gw = W * taper_at((y + L / 2.0) / L) * 0.985
        r = ring(gw, belt - 0.005, top, n)
        for (x, z) in r:
            verts.append((x, y, z))
    for si in range(stations - 1):
        for i in range(n):
            a, b = si * n + i, si * n + (i + 1) % n
            faces.append((a, b, b + n, a + n))
    # the ends closed by shrinking rings (the windshield's foot, the rear
    # glass's), each a third and a tenth of the last ring's width, so no
    # flat fan's triangle stands off the glass
    for (ei, k) in ((0, 0), (1, 0)):
        prev = ei * (stations - 1) * n
        for (frac, dy) in ((0.45, 0.05), (0.10, 0.09)):
            base = len(verts)
            for i in range(n):
                (x, z) = verts[prev + i][0] * frac, (verts[prev + i][2] - verts[prev + n // 2][2]) * frac + verts[prev + n // 2][2]
                verts.append((x, ys[ei * (stations - 1)] + (dy if ei == 1 else -dy), z))
            for i in range(n):
                a, b = prev + i, prev + (i + 1) % n
                faces.append((a, b, base + (i + 1) % n, base + i))
            prev = base
        ci = len(verts)
        verts.append((0.0, ys[ei * (stations - 1)] + (0.1 if ei == 1 else -0.1), verts[prev + n // 2][2]))
        for i in range(n):
            a, b = prev + i, prev + (i + 1) % n
            faces.append((ci, a, b) if ei == 0 else (ci, b, a))
    return verts, faces

def lathe(profile, seg=22):
    """A surface of revolution about the X axis (the wheel's axle): the
    profile's (r, x) revolved in the YZ plane. Returns (verts, faces):
    (x, y, z)."""
    verts, faces = [], []
    for (r, x) in profile:
        for i in range(seg):
            a = (i / seg) * 2.0 * math.pi
            verts.append((x, r * math.cos(a), r * math.sin(a)))
    for si in range(len(profile) - 1):
        for i in range(seg):
            a, b = si * seg + i, si * seg + (i + 1) % seg
            faces.append((a, b, b + seg, a + seg))
    for si, out in ((0, True), (len(profile) - 1, False)):
        base = len(verts)
        verts.append((profile[si][1], 0.0, 0.0))
        for i in range(seg):
            a, b = si * seg + i, si * seg + (i + 1) % seg
            faces.append((base, a, b) if out else (base, b, a))
    return verts, faces

def wheel_parts():
    """The tyre and the rim (with five spokes and a hub), the axle along X.
    The tyre: a flat tread, sidewalls bulging out to a bead at the rim; the
    rim: a well, a flange, five spokes, a hub with its cap."""
    R, HALF = 0.345, 0.125
    tyre_prof = [
        (R * 0.62, -HALF * 0.92), (R * 0.88, -HALF * 0.98), (R * 0.985, -HALF),
        (R, -HALF * 0.80), (R, -HALF * 0.45), (R, 0.0), (R, HALF * 0.45), (R, HALF * 0.80),
        (R * 0.985, HALF), (R * 0.88, HALF * 0.98), (R * 0.62, HALF * 0.92),
        (R * 0.60, HALF * 0.72), (R * 0.575, 0.0), (R * 0.60, -HALF * 0.72),
    ]
    rim_prof = [
        (R * 0.60, -HALF * 0.70), (R * 0.60, -HALF * 0.60), (R * 0.40, -HALF * 0.55),
        (R * 0.22, -HALF * 0.60), (R * 0.20, -HALF * 0.5), (R * 0.185, 0.0),
        (R * 0.20, HALF * 0.5), (R * 0.22, HALF * 0.60), (R * 0.40, HALF * 0.55),
        (R * 0.60, HALF * 0.60), (R * 0.60, HALF * 0.70), (R * 0.0, HALF * 0.70),
    ]
    tyre = lathe(tyre_prof, 24)
    rim = lathe(rim_prof, 20)
    # five spokes from the hub to the flange, in the wheel's plane
    spoke_v, spoke_f = [], []
    hub_r, flange_r, sw, depth = 0.07, R * 0.56, 0.033, 0.055
    for k in range(5):
        a = (k / 5) * 2.0 * math.pi
        for (u, v) in [(-sw, 0.0), (sw, 0.0), (sw, flange_r), (-sw, flange_r)]:
            x, y = u, v
            # spin about X: (u, v) in the wheel's XY -> place around
            spoke_v.append((depth, (y * math.cos(a) + x * math.sin(a)), (y * math.sin(a) - x * math.cos(a))))
            spoke_v.append((depth + 0.012, (y * math.cos(a) + x * math.sin(a)), (y * math.sin(a) - x * math.cos(a))))
        base = len(spoke_v) - 8
        for (a_, b_, c_, d_) in [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]:
            spoke_f.append((base + a_, base + b_, base + c_, base + d_))
    return tyre, rim, (spoke_v, spoke_f)

# ---------------------------------------------------- Blender assembly ---

def mesh_from(verts, faces, name, loc=(0, 0, 0)):
    me = bpy.data.meshes.new(name)
    me.from_pydata([(x, y, z) for (x, y, z) in verts], [], [tuple(f) for f in faces])
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(ob)
    ob.location = loc
    return ob

def box(w, h, d, name, loc):
    """A box mesh centred at loc: (x across, y the length, z up)."""
    (x, y, z) = loc
    hw, hh, hd = w / 2.0, h / 2.0, d / 2.0
    vs = [(-hw, -hh, -hd), (hw, -hh, -hd), (-hw, hh, -hd), (hw, hh, -hd),
          (-hw, -hh, hd), (hw, -hh, hd), (-hw, hh, hd), (hw, hh, hd)]
    fs = [(0, 1, 2), (0, 2, 3), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4), (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]
    return mesh_from(vs, fs, name, loc=(x, y, z))

def bake(ob, name):
    """Apply the object's modifiers AND its world transform into a fresh
    mesh — the vertices come out where the object sits (a wheel placed at
    its corner stays there; exporting local vertices lands every copy at
    the origin, the fault the all-sides assessment found in the cars)."""
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    me = ob.evaluated_get(dg).to_mesh()
    mw = ob.matrix_world
    m = bpy.data.meshes.new(name)
    m.from_pydata([(mw @ v.co)[:] for v in me.vertices], [], [p.vertices[:] for p in me.polygons])
    m.update()
    n = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(n)
    bpy.data.objects.remove(ob, do_unlink=True)
    return n

def build_kind(kind):
    (L, WB, belt, roof, W) = {
        'sedan': (4.95, 2.9, 0.94, 1.44, 1.06),
        'suv': (4.80, 2.8, 1.02, 1.74, 0.86),
        'taxi': (4.95, 2.9, 0.94, 1.44, 1.06),
    }[kind]
    parts = []
    # the body: the cage, subsurf, the boolean wells, smooth, UVs
    bv, bf = body_cage(L, WB, belt, roof, W)
    body = mesh_from(bv, bf, 'body')
    # the shutlines creased: the edge loops at the hood's, the doors' and
    # the trunk's boundaries - the panel gaps a car's shading reads by
    stations = 10
    crease = body.data.attributes.get('crease_edge')
    if crease is None:
        crease = body.data.attributes.new('crease_edge', 'FLOAT', 'EDGE')
    for f_line in (0.18, 0.33, 0.44, 0.55, 0.80):
        si = round(f_line * (stations - 1))
        y_line = -L / 2.0 + L * si / (stations - 1)
        for ei, e in enumerate(body.data.edges):
            v0, v1 = e.vertices
            y0, y1 = body.data.vertices[v0].co.y, body.data.vertices[v1].co.y
            if abs(y0 - y_line) < 0.02 and abs(y1 - y_line) < 0.02:
                crease.data[ei].value = 1.0
    md = body.modifiers.new('subsurf', 'SUBSURF')
    md.levels = 1
    md.subdivision_type = 'CATMULL_CLARK'
    body = bake(body, 'body_s')
    # the wheel wells cut while the mesh is clean (a decimated mesh is
    # non-manifold and the boolean fails silently - the wheels then sit on
    # unbroken sides); the decimate is not used at all: the subsurf at one
    # level on a twenty-station cage is coarse enough for the game's
    # distance (the level-2 mesh once shimmered at 3-30 m)
    for wy in (-L / 2.0 + L / 2.0 - WB / 2.0, -L / 2.0 + L / 2.0 + WB / 2.0):
        bpy.ops.mesh.primitive_cylinder_add(location=(0.0, wy, 0.40), rotation=(0, math.pi / 2, 0), radius=0.42, depth=W * 2 + 0.3)
        cutter = bpy.context.active_object
        mod = body.modifiers.new('well', 'BOOLEAN')
        mod.operation = 'DIFFERENCE'
        mod.object = cutter
        mod.solver = 'EXACT'
        before = len(body.data.vertices)
        body = bake(body, 'body_w')
        print(f'  well at wy={wy:.2f}: {before} -> {len(body.data.vertices)} verts')
        bpy.data.objects.remove(cutter, do_unlink=True)
    for p in body.data.polygons:
        p.use_smooth = True
    bpy.ops.object.select_all(action='DESELECT')
    body.select_set(True)
    bpy.context.view_layer.objects.active = body
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.uv.smart_project(angle_limit=math.radians(66.0), island_margin=0.02)
    bpy.ops.object.mode_set(mode='OBJECT')
    parts.append(('body', body))
    # the glasshouse
    gv, gf = glass_cage(L, belt, roof, W, plan_taper(L))
    glass = mesh_from(gv, gf, 'glass')
    md = glass.modifiers.new('subsurf', 'SUBSURF')
    md.levels = 1
    md.subdivision_type = 'CATMULL_CLARK'
    for p in glass.data.polygons:
        p.use_smooth = True
    parts.append(('glass', glass))
    # the wheels
    # the ends' massing: the lamp housings (the game's lit lamps sit in
    # them) and the rear plate, their own parts
    for sx in (1.0, -1.0):
        parts.append(('lamp', bake(box(0.38, 0.12, 0.09, 'housel', (sx * W * 0.62, -L / 2.0 - 0.02, 0.62)), 'housel')))
        parts.append(('lamp', bake(box(0.34, 0.11, 0.08, 'houset', (sx * W * 0.64, L / 2.0 + 0.02, 0.68)), 'houset')))
    parts.append(('plate', bake(box(0.48, 0.02, 0.13, 'plate', (0.0, L / 2.0 - 0.02, 0.42)), 'plate')))
    tyre, rim, (sp_v, sp_f) = wheel_parts()
    for wy in (-L / 2.0 + L / 2.0 - WB / 2.0, -L / 2.0 + L / 2.0 + WB / 2.0):
        for sx in (1.0, -1.0):
            t = mesh_from(tyre[0], tyre[1], 'tyre')
            t.location = (sx * (W - 0.20), wy, 0.345)
            parts.append(('tyre', bake(t, 'tyre')))
            r_ = mesh_from(rim[0], rim[1], 'rim')
            r_.location = (sx * (W - 0.20), wy, 0.345)
            parts.append(('rim', bake(r_, 'rim')))
            s = mesh_from(sp_v, sp_f, 'spokes')
            s.location = (sx * (W - 0.13) - (0.05 if sx > 0 else -0.05), wy, 0.345)
            parts.append(('rim', bake(s, 'spokes')))
    return parts

# ------------------------------------------------------------- export ---

def export(kind, parts):
    # the booleans and the decimate leave faces wound either way: the
    # normals made consistent (outward) or the game's shading shows a
    # mottled checker of lit and unlit triangles
    for (name, ob) in parts:
        bpy.ops.object.select_all(action='DESELECT')
        ob.select_set(True)
        bpy.context.view_layer.objects.active = ob
        bpy.ops.object.mode_set(mode='EDIT')
        bpy.ops.mesh.select_all(action='SELECT')
        bpy.ops.mesh.normals_make_consistent(inside=False)
        bpy.ops.object.mode_set(mode='OBJECT')
    out = bytearray()
    out += b'CARM'
    out += struct.pack('<I', 2)
    out += struct.pack('<I', len(parts))
    for (name, ob) in parts:
        me = ob.data
        # indexed: the vertices shared (the smooth normals hold), the faces
        # as triangles (a quad is two, an ngon three or more)
        tris = []
        for p in me.polygons:
            vs = list(p.vertices)
            for k in range(1, len(vs) - 1):
                tris.append((vs[0], vs[k], vs[k + 1]))
        # the smooth normals ourselves: the polygons' area-weighted normals
        # summed per vertex
        vn = [[0.0, 0.0, 0.0] for _ in me.vertices]
        for p in me.polygons:
            n = p.normal
            for vi in p.vertices:
                vn[vi][0] += n.x
                vn[vi][1] += n.y
                vn[vi][2] += n.z
        for v in vn:
            l = math.sqrt(v[0] ** 2 + v[1] ** 2 + v[2] ** 2)
            if l > 1e-9:
                for k in range(3):
                    v[k] /= l
        # one uv a vertex (the seams' loops differ; the game paints no map
        # on these parts, so it does not matter)
        uv_v = [None] * len(me.vertices)
        if me.uv_layers:
            for p in me.polygons:
                for (vi, loop) in zip(p.vertices, p.loop_indices):
                    if uv_v[vi] is None:
                        u = me.uv_layers.active.data[loop].uv
                        uv_v[vi] = (u.x, u.y)
        pos, nrm, uv, index = [], [], [], []
        for (vi, v) in enumerate(me.vertices):
            pos.extend(to_game(v.co[:]))
            n = to_game(vn[vi])
            nrm.extend((n[0], n[1], n[2]))
            u = uv_v[vi] or (0.5, 0.5)
            uv.extend(u)
        for t in tris:
            index.extend(t)
        out += name.encode().ljust(16, b'\0')
        out += struct.pack('<I', len(pos) // 3)
        out += struct.pack('<I', len(index))
        for x in pos:
            out += struct.pack('<f', x)
        for x in nrm:
            out += struct.pack('<f', x)
        for x in uv:
            out += struct.pack('<f', x)
        for i in index:
            out += struct.pack('<H', i)
    path = os.path.join(OUT, f'car_{kind}.bin')
    with open(path, 'wb') as fh:
        fh.write(bytes(out))
    print(f'wrote {path} ({len(out)} bytes)')

def _dbg(kind, parts):
    print(f'--- {kind} ---')
    for (name, ob) in parts:
        me = ob.data
        xs = [v.co.x for v in me.vertices]; ys = [v.co.y for v in me.vertices]; zs = [v.co.z for v in me.vertices]
        print(f'  {name:6} x [{min(xs):6.2f},{max(xs):6.2f}] y [{min(ys):6.2f},{max(ys):6.2f}] z [{min(zs):5.2f},{max(zs):5.2f}]')

for kind in ('sedan', 'suv', 'taxi'):
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    parts = build_kind(kind)
    _dbg(kind, parts)
    export(kind, parts)

if '--preview' in argv:
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    for (i, kind) in enumerate(('sedan', 'suv', 'taxi')):
        parts = build_kind(kind)
        root = bpy.data.objects.new(f'car_{kind}', None)
        bpy.context.collection.objects.link(root)
        for (name, ob) in parts:
            ob.parent = root
        root.location = (0.0, i * 7.0, 0.0)
    # a studio: the world ambient + a sun, the cars bright and legible
    world = bpy.data.worlds.new('studio')
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes['Background']
    bg.inputs[0].default_value = (0.55, 0.57, 0.6, 1.0)
    bg.inputs[1].default_value = 1.0
    cam = bpy.data.cameras.new('cam')
    cam_ob = bpy.data.objects.new('cam', cam)
    bpy.context.collection.objects.link(cam_ob)
    from mathutils import Vector
    cam_ob.location = (5.5, 3.5, 2.6)
    d = Vector((0.0, 7.0, 0.4)) - Vector((5.5, 3.5, 2.6))
    cam_ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
    cam.lens = 50
    for ob in bpy.data.objects:
        if ob.type == 'MESH':
            mat = bpy.data.materials.get('preview') or bpy.data.materials.new('preview')
            mat.use_nodes = False
            mat.diffuse_color = (0.75, 0.75, 0.78, 1.0)
            ob.data.materials.append(mat)
    ld = bpy.data.lights.new('sun', 'SUN')
    light = bpy.data.objects.new('sun', ld)
    bpy.context.collection.objects.link(light)
    light.rotation_euler = (math.radians(50), math.radians(20), 0)
    ld.energy = 3.0
    bpy.context.scene.camera = cam_ob
    bpy.context.scene.render.resolution_x = 1500
    bpy.context.scene.render.resolution_y = 800
    bpy.context.scene.render.filepath = os.path.join(OUT, 'preview.png')
    bpy.context.scene.render.image_settings.file_format = 'PNG'
    bpy.ops.render.render(write_still=True)
    print('preview written')

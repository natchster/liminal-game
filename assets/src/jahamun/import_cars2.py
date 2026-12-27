"""Import the open car models (W21) and make the game's cars of them: the
parts merged by material, grouped as the game draws them (the body, the
glass, the tyres, the rims, the chrome, the lamps, the tail lamps, the
plate), scaled and oriented to the game's frame, decimated to the game's
budget, and exported in the CARM format with the per-part base colours the
model carries.

Sources (CC-BY, Sketchfab via Objaverse, downloaded to
target/carmodels2/):
  the SUV   Kia Sportage (SL 2011-2014)  f15205a444fb42f7a2ebf6765a36026a
  the sedan Kia Optima K5 2021           98b27f2c284146b7b64698f094c0f7d5
  (the sedan's wheels: the Sportage's own, transplanted — the K5 exports
  without them)

Run:

    /Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup \
        --python assets/src/jahamun/import_cars2.py -- [--src FILE] [--kind suv|sedan] [--out DIR]
"""
import bpy, sys, os, math, struct, re

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
SRC = argv[argv.index('--src') + 1]
KIND = argv[argv.index('--kind') + 1]
OUT = (argv[argv.index('--out') + 1] if '--out' in argv else '.')
WHEELS_SRC = argv[argv.index('--wheels') + 1] if '--wheels' in argv else None
os.makedirs(OUT, exist_ok=True)

# the real car's size (m): length, the Sportage SL / the K5 2021
REAL = {'suv': (4.48, 1.85, 1.635), 'sedan': (4.90, 1.86, 1.445)}

# how a material's name maps to the game's part, and the part's own
# material: (the game part, the base colour to tint, the specular, the
# shininess, the emissive). The K5 exports one material for everything
# (insta_ua1k), so the object's own name decides there: the suffixes
# _w/_windo (the windows), _i (the interior).
def part_of(mat_name, mat, ob_name=''):
    n = ((mat_name or '') + ' ' + (ob_name or '')).lower()
    keys = {k.identifier for k in mat.node_tree.nodes['Principled BSDF'].inputs} if mat.use_nodes else set()
    alpha = 1.0
    if mat.use_nodes:
        bsdf = next((x for x in mat.node_tree.nodes if x.type == 'BSDF_PRINCIPLED'), None)
        if bsdf and 'Alpha' in {k.identifier for k in bsdf.inputs}:
            alpha = bsdf.inputs['Alpha'].default_value
    # the K5's own naming (one material for all): the window and interior
    # suffixes on the object's name
    if '_windo' in n or n.endswith('_w') or '_wind' in n:
        return ('glass', (0.06, 0.09, 0.12), 0.9, 0.05, (0.01, 0.012, 0.016))
    if n.endswith('_i') or '_inter' in n:
        return ('interior', (0.05, 0.05, 0.055), 0.05, 0.9, (0.0, 0.0, 0.0))
    if 'rubber' in n or 'tyre' in n or 'tire' in n:
        return ('tyre', (0.02, 0.02, 0.025), 0.05, 0.35, (0.0, 0.0, 0.0))
    if 'glass' in n or 'window' in n or (alpha < 0.9):
        return ('glass', (0.06, 0.09, 0.12), 0.9, 0.05, (0.01, 0.012, 0.016))
    # (the tail lamps before the brightwork: the K5's are its own
    # light_rear_chrome objects, and chrome first took them - the game's red
    # boxes then had only the headlamps' bounds to sit by)
    if ('light' in n or 'lamp' in n) and ('rear' in n or 'tail' in n):
        return ('tail', (0.05, 0.05, 0.06), 0.7, 0.1, (0.10, 0.095, 0.085))
    if 'chrome' in n or 'metal' in n:
        return ('chrome', (0.55, 0.57, 0.60), 1.0, 0.06, (0.03, 0.03, 0.032))
    if 'light' in n or 'lamp' in n or 'head' in n or 'tail' in n:
        return ('lamp', (0.05, 0.05, 0.06), 0.7, 0.1, (0.10, 0.095, 0.085))
    if 'wheel' in n or 'rim' in n or 'alloy' in n:
        return ('rim', (0.28, 0.30, 0.33), 0.9, 0.08, (0.05, 0.05, 0.052))
    if 'plate' in n or 'license' in n:
        return ('plate', (0.75, 0.73, 0.68), 0.3, 0.5, (0.05, 0.05, 0.045))
    if 'interior' in n or 'seat' in n or 'bottom' in n or 'under' in n or 'shadow' in n:
        return ('interior', (0.05, 0.05, 0.055), 0.05, 0.9, (0.0, 0.0, 0.0))
    return ('body', None, 0.55, 0.30, (0.02, 0.02, 0.022))

# ----------------------------------------------------------------- import --
for ob in list(bpy.data.objects):
    bpy.data.objects.remove(ob, do_unlink=True)
bpy.ops.import_scene.gltf(filepath=SRC)
meshes = [o for o in bpy.data.objects if o.type == 'MESH']
print(f'imported {len(meshes)} meshes')

# the model's whole bounds, in its own frame (the up is +z for both)
ws = [o.matrix_world @ v.co for o in meshes for v in o.data.vertices]
bx = sorted((p.x for p in ws)); by = sorted((p.y for p in ws)); bz = sorted((p.z for p in ws))
(L, Wd, H) = (bx[-1] - bx[0], by[-1] - by[0], bz[-1] - bz[0])
print(f'bounds x {bx[0]:.1f}..{bx[-1]:.1f} y {by[0]:.1f}..{by[-1]:.1f} z {bz[0]:.1f}..{bz[-1]:.1f}')
scale = REAL[KIND][0] / max(L, Wd)
print(f'scale {scale:.5f} (the real {REAL[KIND][0]} m; the model {L:.1f} x {Wd:.1f} x {H:.1f})')
# the model's nose: both sources' at their -y (the K5's own headlamp
# objects and the low end of its hood sit there, its light_rear and
# bumper_rear at +y; the Sportage's headlamps likewise), and the shipped
# files agreed: with NOSE = +1 the mirrors, the headlamps' part and the
# long low hood all sat at +z - every car drove tail first (W22 took the
# lamps W21 had found at -y for rear lamps). NOSE is the sign of the nose
# along the model's y, as the game's frame takes it (the nose at -z).
NOSE = -1

# ------------------------------------------------------- merge by material --
groups = {}
for o in meshes:
    for (mi, slot) in enumerate(o.material_slots):
        m = slot.material
        if m is None:
            continue
        (game_part, base, spec, shin, emit) = part_of(m.name, m, o.name)
        if '--debug-map' in argv:
            print(f'   map: {game_part:9} <- mat {m.name!r} ob {o.name[:40]!r}')
        key = (game_part, m.name)
        groups.setdefault(key, []).append((o, mi))

def merged_part(key, obs_mis, name):
    """Join the meshes that use one material into one object, keeping the
    material's polygons only (the join by material slot)."""
    obs = []
    for (o, mi) in obs_mis:
        me = o.data
        # the polygons of this slot
        polys = [p for p in me.polygons if p.material_index == mi]
        if not polys:
            continue
        # extract: a new mesh of just these polygons, in world space
        sel = set(p.vertices[0] for p in polys)
        vmap = {}
        verts, faces = [], []
        for p in polys:
            tri = []
            vs = list(p.vertices)
            for k in range(1, len(vs) - 1):
                for vi in (vs[0], vs[k], vs[k + 1]):
                    if vi not in vmap:
                        vmap[vi] = len(verts)
                        w = o.matrix_world @ me.vertices[vi].co
                        verts.append((w.x, w.y, w.z))
                    tri.append(vmap[vi])
                faces.append(tuple(tri))
                tri = []
        me2 = bpy.data.meshes.new(f'{name}')
        me2.from_pydata(verts, [], faces)
        me2.update()
        ob2 = bpy.data.objects.new(f'{name}', me2)
        bpy.context.collection.objects.link(ob2)
        obs.append(ob2)
    return obs

parts = []
for (key, obs_mis) in sorted(groups.items()):
    (game_part, mat_name) = key
    obs = merged_part(key, obs_mis, f'p_{game_part}_{mat_name[:20]}')
    if not obs:
        continue
    # join them
    if len(obs) > 1:
        bpy.ops.object.select_all(action='DESELECT')
        for o in obs:
            o.select_set(True)
        bpy.context.view_layer.objects.active = obs[0]
        bpy.ops.object.join()
        ob = bpy.context.active_object
        # (the join removes the joined-away objects itself)
    else:
        ob = obs[0]
    # the decimation: the whole car to the game's own budget (~50k tris —
    # the detail is the point of these models: the panel lines, the lamps'
    # housings, the wheels' spokes; the bench and the VIEW cull the judge)
    if game_part in ('body', 'glass', 'tyre'):
        mod = ob.modifiers.new('dec', 'DECIMATE')
        mod.ratio = 1.0
    elif game_part in ('rim', 'chrome', 'lamp', 'tail', 'plate'):
        mod = ob.modifiers.new('dec', 'DECIMATE')
        mod.ratio = 0.75
    elif game_part == 'interior':
        mod = ob.modifiers.new('dec', 'DECIMATE')
        mod.ratio = 0.3
    else:
        mod = None
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    me = ob.evaluated_get(dg).to_mesh()
    m = bpy.data.meshes.new(f'{game_part}_{mat_name[:16]}')
    m.from_pydata([v.co[:] for v in me.vertices], [], [p.vertices[:] for p in me.polygons])
    m.update()
    n = bpy.data.objects.new(f'{game_part}_{mat_name[:16]}', m)
    bpy.context.collection.objects.link(n)
    # the join removed the joined-away objects; only the joined one (and any
    # single) is left to take away
    bpy.data.objects.remove(ob, do_unlink=True)
    parts.append((game_part, mat_name, n))
    print(f'  {game_part:9} {mat_name[:24]:24} {len(m.polygons):6} tris')

# -------------------------------------------------- the scale and the frame --
# the game's frame: x across, y up, z the length with the nose at -z. The
# model's: x across, z up, y the length (the nose by NOSE). To the game:
# (NOSE*x, z, -NOSE*y), scaled, the wheels to the ground - a rotation
# either way (x turns with z: a model whose nose is at -y is turned about
# to the game's frame, never mirrored, so its faces keep their winding and
# its left side stays its left).
total_tris = sum(len(o.data.polygons) for (_, _, o) in parts)
print(f'total {total_tris} tris in {len(parts)} parts')

# the model centred: x about 0 (across), y about its middle, z from 0 (the
# ground), before the game's frame
cx, cy = (bx[0] + bx[-1]) / 2.0, (by[0] + by[-1]) / 2.0
def to_game(p):
    x = NOSE * (p[0] - cx) * scale
    y = (p[2] - bz[0]) * scale
    z = -NOSE * (p[1] - cy) * scale
    return (x, y, z)

# the ground: the lowest vertex (the model's wheels' bottom)
all_game = [to_game(v.co[:]) for (_, _, o) in parts for v in o.data.vertices]
y_min = min(p[1] for p in all_game)

# ----------------------------------------------------------------- export --
# CARM v2 (the format the game loads): the parts in the game's frame,
# non-indexed... no: indexed (see assets.rs): name(16), n(4), tri(4),
# pos f32 x3, nrm, uv, idx u16
out = bytearray()
out += b'CARM'
out += struct.pack('<I', 2)
flat = []
for (game_part, mat_name, ob) in parts:
    me = ob.data
    # the smooth normals: the area-weighted face normals per vertex
    vn = [[0.0, 0.0, 0.0] for _ in me.vertices]
    for p in me.polygons:
        nn = p.normal
        for vi in p.vertices:
            vn[vi][0] += nn.x; vn[vi][1] += nn.y; vn[vi][2] += nn.z
    for v in vn:
        l = math.sqrt(sum(x * x for x in v))
        if l > 1e-9:
            for k in range(3):
                v[k] /= l
    pos, nrm, uv, index = [], [], [], []
    for (vi, v) in enumerate(me.vertices):
        g = to_game(v.co[:])
        pos.extend((g[0], g[1] - y_min, g[2]))
        # (the normal turned with the position: the same rotation, or the
        # game's lights fall on a roof that faces along the road)
        nrm.extend((NOSE * vn[vi][0], vn[vi][2], -NOSE * vn[vi][1]))
        uv.extend((0.5, 0.5))
    for p in me.polygons:
        vs = list(p.vertices)
        for k in range(1, len(vs) - 1):
            index.extend((vs[0], vs[k], vs[k + 1]))
    flat.append((game_part, mat_name, len(me.vertices), pos, nrm, uv, index))

out += struct.pack('<I', len(flat))
for (game_part, mat_name, n, pos, nrm, uv, index) in flat:
    out += game_part.encode().ljust(16, b'\0')
    out += struct.pack('<I', n)
    out += struct.pack('<I', len(index))
    for x in pos:
        out += struct.pack('<f', x)
    for x in nrm:
        out += struct.pack('<f', x)
    for x in uv:
        out += struct.pack('<f', x)
    for i in index:
        out += struct.pack('<H', i)

path = os.path.join(OUT, f'car_{KIND}.bin')
with open(path, 'wb') as fh:
    fh.write(bytes(out))
print(f'wrote {path} ({len(out)} bytes)')

# the parts' report (the audit: the bounds in the game's frame)
for (game_part, mat_name, n, pos, _, _, _) in flat:
    xs = [pos[i] for i in range(0, len(pos), 12)]
    ys = [pos[i + 1] for i in range(0, len(pos), 12)]
    zs = [pos[i + 2] for i in range(0, len(pos), 12)]
    print(f'  {game_part:9} {n:6} v  x[{min(xs):6.2f},{max(xs):6.2f}] y[{min(ys):5.2f},{max(ys):5.2f}] z[{min(zs):6.2f},{max(zs):6.2f}]  <- {mat_name[:28]}')

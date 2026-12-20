"""Import Kenney's CC0 Car Kit models (the sedan, the SUV, the taxi), process
them in the local Blender, and write the game's CARM format (W16: the
maintainer's word — photorealistic cars from open models through the local
Blender).

Run:

    /Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup \
        --python assets/src/jahamun/import_cars.py -- [--src DIR] [--out DIR] [--preview]

The source: Kenney's Car Kit 3.1 (CC0, creativecommons.org/publicdomain/zero/1.0),
`Models/GLB format/{sedan,suv,taxi}.glb`, a single-colourmap kit whose parts
(the body, the windows, the wheels, the tyres, the lamps) are separate
meshes with palette-mapped UVs. Here each is imported, scaled to its real
size, oriented to the game's frame (x across, y the length with the nose at
-y, z up), its parts merged into the game's own set (the body, the glass,
the tyre, the rim), the wheels placed at their own four corners, and the
whole exported as car_<kind>.bin in the same CARM format the game loads
(indexed, version 2; see `cars.py`).
"""
import bpy, sys, os, math, struct

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
SRC = (argv[argv.index('--src') + 1] if '--src' in argv else
       'lab/cars/models/carkit/Models/GLB format')
OUT = (argv[argv.index('--out') + 1] if '--out' in argv else '.')
os.makedirs(OUT, exist_ok=True)

def to_game(p):
    return (p[0], p[2], p[1])

# Kenney's kits are modelled at about a real metre scale, their cars'
# forward along -Y (glTF's convention) and up +Z: the game wants the same,
# so the import needs no turn, only a real-size check and the nose's sign
# (Kenney's cars face -Y: the nose at -y, as the game draws it).
KINDS = {
    'sedan': ('sedan.glb', 4.7),
    'suv': ('suv-luxury.glb', 4.8),
    'taxi': ('taxi.glb', 4.7),
}

def bake(ob, name):
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    me = ob.evaluated_get(dg).to_mesh()
    m = bpy.data.meshes.new(name)
    m.from_pydata([v.co[:] for v in me.vertices], [], [p.vertices[:] for p in me.polygons])
    if me.uv_layers:
        m.uv_layers.new(name='uv')
        dst = m.uv_layers.active.data
        src = me.uv_layers.active.data
        for p_src, p_dst in zip(me.polygons, m.polygons):
            for ls, ld in zip(p_src.loop_indices, p_dst.loop_indices):
                dst[ld].uv = src[ls].uv
    m.update()
    n = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(n)
    bpy.data.objects.remove(ob, do_unlink=True)
    return n

def export(kind, parts):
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
    out += struct.pack('<I', 3)
    out += struct.pack('<I', len(parts))
    for (name, ob) in parts:
        me = ob.data
        tris = []
        for p in me.polygons:
            vs = list(p.vertices)
            for k in range(1, len(vs) - 1):
                tris.append((vs[0], vs[k], vs[k + 1]))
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
        # non-indexed, a vertex a loop: the palette-mapped kit needs each
        # face its own UV (its own colour cell), so the vertices split at
        # the cells' seams — and each carries its original vertex's smooth
        # normal, so the panels shade smooth however the loops split
        pos, nrm, uv = [], [], []
        for p in me.polygons:
            vs = list(p.vertices)
            for k in range(1, len(vs) - 1):
                for (vi, loop) in [(vs[0], p.loop_indices[0]), (vs[k], p.loop_indices[k]), (vs[k + 1], p.loop_indices[k + 1])]:
                    v = me.vertices[vi]
                    pos.extend(to_game(v.co[:]))
                    n = to_game(vn[vi])
                    nrm.extend((n[0], n[1], n[2]))
                    if me.uv_layers:
                        u = me.uv_layers.active.data[loop].uv
                        uv.extend((u.x, u.y))
                    else:
                        uv.extend((0.5, 0.5))
        out += name.encode().ljust(16, b'\0')
        out += struct.pack('<I', len(pos) // 3)
        for x in pos:
            out += struct.pack('<f', x)
        for x in nrm:
            out += struct.pack('<f', x)
        for x in uv:
            out += struct.pack('<f', x)
        print(f'  {kind}/{name}: {len(pos)//3} verts')
    path = os.path.join(OUT, f'car_{kind}.bin')
    with open(path, 'wb') as fh:
        fh.write(bytes(out))
    print(f'wrote {path} ({len(out)} bytes)')

for kind, (file, real_len) in KINDS.items():
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    bpy.ops.import_scene.gltf(filepath=os.path.join(SRC, file))
    # the parts: name them by what Kenney called them, mapped to the game's
    # four (body, glass, tyre, rim); the kit's own names carry the sense
    parts = []
    all_obs = [o for o in bpy.data.objects if o.type == 'MESH']
    # the whole car's size: scale to the real length
    lo = [min(v.co[k] for o in all_obs for v in o.data.vertices) for k in range(3)]
    hi = [max(v.co[k] for o in all_obs for v in o.data.vertices) for k in range(3)]
    size = [hi[k] - lo[k] for k in range(3)]
    length = max(size[0], size[1])
    scale = real_len / length
    ground = min(v.co[2] for o in all_obs for v in o.data.vertices)
    for o in all_obs:
        o.scale = (scale, scale, scale)
        bpy.context.view_layer.update()
        o.location = (o.location.x * 0, o.location.y * 0, 0.0)
        # lift so the wheels touch z 0
    bpy.context.view_layer.update()
    lo = [min(v.co.k for o in [x for x in bpy.data.objects if x.type == 'MESH'] for v in [(v.co) for v in o.data.vertices]) for k in range(3)] if False else None
    # after scaling, re-measure and lift the whole to the ground
    def measure():
        obs = [o for o in bpy.data.objects if o.type == 'MESH']
        zs = [v.co.z for o in obs for v in o.data.vertices]
        ys = [v.co.y for o in obs for v in o.data.vertices]
        xs = [v.co.x for o in obs for v in o.data.vertices]
        return min(xs), max(xs), min(ys), max(ys), min(zs), max(zs)
    x0, x1, y0, y1, z0, z1 = measure()
    for o in [o for o in bpy.data.objects if o.type == 'MESH']:
        o.location.z -= z0
    bpy.context.view_layer.update()
    x0, x1, y0, y1, z0, z1 = measure()
    # the nose: Kenney's cars face -Y (the nose at min y): the game's nose
    # at -y too, nothing to turn. Centre across x.
    for o in [o for o in bpy.data.objects if o.type == 'MESH']:
        o.location.x -= (x0 + x1) / 2.0
    bpy.context.view_layer.update()
    # map the parts' names to the game's
    for o in [o for o in bpy.data.objects if o.type == 'MESH']:
        nm = o.name.lower()
        if 'window' in nm or 'glass' in nm or 'windshield' in nm:
            part = 'glass'
        elif 'tire' in nm or 'tyre' in nm or 'wheel' in nm:
            part = 'tyre'
        elif 'rim' in nm or 'hub' in nm:
            part = 'rim'
        else:
            part = 'body'
        parts.append((part, bake(o, part)))
    # the wheels' rims: Kenney's wheels are one mesh each; split off the
    # rim as its own darker part if the kit has one, else the wheel is the
    # tyre whole
    export(kind, parts)

if '--preview' in argv:
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    for (i, kind) in enumerate(('sedan', 'suv', 'taxi')):
        bpy.ops.import_scene.gltf(filepath=os.path.join(SRC, KINDS[kind][0]))
        root = bpy.data.objects.new(f'car_{kind}', None)
        bpy.context.collection.objects.link(root)
        for o in [o for o in bpy.data.objects if o.type == 'MESH']:
            o.parent = root
            s = KINDS[kind][1] / max(max(v.co[k] for v in o.data.vertices) - min(v.co[k] for v in o.data.vertices) for k in range(3))
        obs = [o for o in bpy.data.objects if o.type == 'MESH']
        length = max(max(v.co[k] for o in obs for v in o.data.vertices) - min(v.co[k] for o in obs for v in o.data.vertices) for k in range(3))
        for o in obs:
            o.scale = (KINDS[kind][1] / length,) * 3
        bpy.context.view_layer.update()
        zs = [v.co.z for o in obs for v in o.data.vertices]
        for o in obs:
            o.location.z -= min(zs)
        for o in obs:
            o.location.y += i * 7.0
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
    cam_ob.location = (7.0, 5.0, 4.0)
    d = Vector((0.0, 7.0, 0.6)) - Vector((7.0, 5.0, 4.0))
    cam_ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
    cam.lens = 45
    bpy.context.scene.camera = cam_ob
    bpy.context.scene.render.resolution_x = 1500
    bpy.context.scene.render.resolution_y = 800
    bpy.context.scene.render.filepath = os.path.join(OUT, 'preview.png')
    bpy.context.scene.render.image_settings.file_format = 'PNG'
    bpy.ops.render.render(write_still=True)
    print('preview written')

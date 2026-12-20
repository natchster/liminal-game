"""The cars' proof sheets (W20, the maintainer's word: 3x3 shots of all 3
cars to prove they are good): the shipped `.bin` files rendered from nine
sides with the game's own materials — the per-kind paints over the flake
colormap, the dark glass, the black tyres, the silver rims, the lit lamps
and the taxi's roof sign as the game places them — under a studio key and
fill, so each sheet shows the car as the game draws it, from every side.

Run:

    /Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup \
        --python assets/src/jahamun/proof_cars.py -- [--out DIR]

Writes <out>/<kind>_cells/*.png (nine a car) and the caller composes the
3x3 sheets (Blender's python has no PIL).
"""
import bpy, sys, os, math, struct

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
OUT = (argv[argv.index('--out') + 1] if '--out' in argv else '.')
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
os.makedirs(os.path.join(OUT, 'cells'), exist_ok=True)

def car_parts(path):
    d = open(path, 'rb').read()
    at = 4
    version = struct.unpack('<I', d[at:at+4])[0]; at += 4
    assert version == 2, version
    count = struct.unpack('<I', d[at:at+4])[0]; at += 4
    parts = []
    for _ in range(count):
        name = d[at:at+16].rstrip(b'\0').decode(); at += 16
        n = struct.unpack('<I', d[at:at+4])[0]; at += 4
        tri = struct.unpack('<I', d[at:at+4])[0]; at += 4
        verts = []
        for i in range(n):
            x, y, z = struct.unpack('<fff', d[at:at+12]); at += 12
            verts.append((x, y, z))
        at += n * 12
        at += n * 8
        idx = []
        for i in range(tri):
            (a,) = struct.unpack('<H', d[at:at+2]); at += 2
            idx.append(a)
        tris = [(idx[i], idx[i+1], idx[i+2]) for i in range(0, tri, 3)]
        parts.append((name, verts, tris))
    return parts

def to_blender(p):
    # the game's (x, y up, z length, nose -z) -> Blender's (x, -z, y)
    return (p[0], -p[2], p[1])

def mat_new(name, base, rough=0.45, metal=0.1, emit=(0, 0, 0)):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes['Principled BSDF']
    bsdf.inputs['Base Color'].default_value = (*base, 1.0)
    bsdf.inputs['Roughness'].default_value = rough
    bsdf.inputs['Metallic'].default_value = metal
    keys = {k.identifier for k in bsdf.inputs}
    if 'Emission Color' in keys:
        bsdf.inputs['Emission Color'].default_value = (*emit, 1.0)
        if 'Emission Strength' in keys:
            bsdf.inputs['Emission Strength'].default_value = 1.0
    return m

# the game's materials, matched (cars.rs): the paint tint over the flake
# colormap's ~0.82 grey, the dark glass, the tyre, the rim, the lamps
KINDS = {
    'sedan': dict(paint=(0.57, 0.60, 0.64), sign=False),
    'suv':   dict(paint=(0.36, 0.38, 0.41), sign=False),
    'taxi':  dict(paint=(0.82, 0.53, 0.17), sign=True),
}
GLASS = (0.05, 0.07, 0.10)
TYRE = (0.01, 0.01, 0.015)
RIM = (0.30, 0.32, 0.35)

def build(kind):
    parts = car_parts(os.path.join(ROOT, 'crates', 'jahamun', 'assets', f'car_{kind}.bin'))
    mats = {
        'body': mat_new('paint', KINDS[kind]['paint'], rough=0.35, metal=0.55),
        'glass': mat_new('glass', GLASS, rough=0.08, metal=0.2),
        'tyre': mat_new('tyre', TYRE, rough=0.9),
        'rim': mat_new('rim', RIM, rough=0.25, metal=0.8),
        'lamp': mat_new('lamphouse', (0.02, 0.02, 0.03), rough=0.4),
        'plate': mat_new('plate', (0.6, 0.58, 0.52), rough=0.5),
    }
    obs = []
    for (i, (name, verts, tris)) in enumerate(parts):
        me = bpy.data.meshes.new(f'{kind}_{name}_{i}')
        me.from_pydata([to_blender(v) for v in verts], [], [tuple(t) for t in tris])
        me.update()
        ob = bpy.data.objects.new(me.name, me)
        bpy.context.collection.objects.link(ob)
        me.materials.append(mats.get(name, mats['rim']))
        obs.append(ob)
    # the game's own additions, where the game puts them (cars.rs): the lit
    # headlamps and tail lamps at the ends, the taxi's roof sign
    L = 4.95 if kind != 'suv' else 4.8
    W = 1.06 if kind != 'suv' else 0.86
    for sx in (-1.0, 1.0):
        h = bpy.ops.mesh.primitive_cube_add(location=(sx * (W * 0.87 - 0.34) * 0.95, -L / 2 + 0.05, 0.62), rotation=(0, math.pi / 2, 0))
        hp = bpy.context.active_object
        hp.scale = (0.19, 0.035, 0.045)
        hp.data.materials.append(mat_new('head', (1.0, 0.95, 0.8), rough=0.2, emit=(6.0, 5.5, 4.2)))
        t = bpy.ops.mesh.primitive_cube_add(location=(sx * (W * 0.87 - 0.30) * 0.95, L / 2 - 0.03, 0.68), rotation=(0, math.pi / 2, 0))
        tp = bpy.context.active_object
        tp.scale = (0.16, 0.028, 0.032)
        tp.data.materials.append(mat_new('tail', (0.9, 0.05, 0.02), rough=0.2, emit=(3.0, 0.12, 0.06)))
    pl = bpy.ops.mesh.primitive_cube_add(location=(0.0, L / 2 - 0.02, 0.45), rotation=(0, math.pi / 2, 0))
    plp = bpy.context.active_object
    plp.scale = (0.21, 0.008, 0.055)
    plp.data.materials.append(mat_new('plate', (0.6, 0.58, 0.52), rough=0.5, emit=(0.25, 0.24, 0.2)))
    if KINDS[kind]['sign']:
        s = bpy.ops.mesh.primitive_cube_add(location=(0.0, 0.05, 1.55), rotation=(0, math.pi / 2, 0))
        sp = bpy.context.active_object
        sp.scale = (0.23, 0.08, 0.075)
        sp.data.materials.append(mat_new('sign', (1.0, 0.93, 0.6), rough=0.3, emit=(2.2, 2.0, 1.2)))
    return obs

def studio():
    world = bpy.data.worlds.new('studio')
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes['Background']
    bg.inputs[0].default_value = (0.05, 0.055, 0.065, 1.0)
    bg.inputs[1].default_value = 0.35
    # a key from above-front-left, a soft fill from the right, a rim from
    # behind: a showroom, so every side's shape reads
    for (name, loc, rot, e) in [
        ('key', (6.0, -6.0, 6.0), (math.radians(35), 0, math.radians(40)), 900.0),
        ('fill', (-7.0, -2.0, 3.0), (math.radians(70), 0, math.radians(140)), 250.0),
        ('rim', (1.0, 8.0, 4.0), (math.radians(55)), 0, 0, 400.0),
    ][:2] + [('riml', (1.0, 8.0, 4.0), (math.radians(55), 0, 0), 400.0)]:
        ld = bpy.data.lights.new(name, 'AREA')
        ld.size = 4.0
        light = bpy.data.objects.new(name, ld)
        bpy.context.collection.objects.link(light)
        light.location = loc
        light.rotation_euler = rot
        ld.energy = e
    # a ground to catch the shadow
    bpy.ops.mesh.primitive_plane_add(size=24, location=(0, 0, 0))
    ground = bpy.context.active_object
    gm = mat_new('ground', (0.09, 0.095, 0.105), rough=0.85)
    ground.data.materials.append(gm)

for kind in ('sedan', 'suv', 'taxi'):
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    for m in list(bpy.data.materials):
        bpy.data.materials.remove(m, do_unlink=True)
    build(kind)
    studio()
    cam = bpy.data.cameras.new('cam')
    cam.lens = 50
    cam_ob = bpy.data.objects.new('cam', cam)
    bpy.context.collection.objects.link(cam_ob)
    bpy.context.scene.camera = cam_ob
    R = 7.8
    from mathutils import Vector
    target = Vector((0.0, 0.0, 0.7))
    ground = next((o for o in bpy.data.objects if o.name.startswith('Plane')), None)
    for (ei, el) in enumerate((22.0, 6.0, -16.0)):
        for (ai, az) in enumerate((38.0, 90.0, 142.0)):
            a = math.radians(az)
            e = math.radians(el)
            cam_ob.location = (R * math.cos(e) * math.sin(a), -R * math.cos(e) * math.cos(a), 0.7 + R * math.sin(e))
            d = target - cam_ob.location
            cam_ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
            if ground is not None:
                ground.hide_render = (el < 0.0)
            bpy.context.scene.render.resolution_x = 640
            bpy.context.scene.render.resolution_y = 480
            bpy.context.scene.render.filepath = os.path.join(OUT, 'cells', f'{kind}_{ei}_{ai}.png')
            bpy.context.scene.render.image_settings.file_format = 'PNG'
            bpy.ops.render.render(write_still=True)
    print(f'cells written for {kind}')

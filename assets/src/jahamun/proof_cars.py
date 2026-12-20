"""The cars' proof sheets (W21: the maintainer's word — the 3x3 with
photo-like quality): the shipped `.bin` files rendered from nine sides in
the local Blender with a photoreal studio — the AgX film response, a
three-light setup with a soft top box, the paint a two-coat metallic (the
base tint, the metallic flake, the clearcoat), the glass transmissive, the
wheels' alloys polished — so each sheet shows the car as a photograph of
the model would.

Run:

    /Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup \
        --python assets/src/jahamun/proof_cars.py -- [--out DIR]

Writes <out>/cells/<kind>_<row>_<col>.png (nine a car); the caller composes
the 3x3 sheets.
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
    return (p[0], -p[2], p[1])

def mat(name, base, rough=0.4, metal=0.0, coat=0.0, ior=None, trans=0.0, emit=(0, 0, 0)):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes['Principled BSDF']
    keys = {k.identifier for k in b.inputs}
    b.inputs['Base Color'].default_value = (*base, 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metal
    if 'Coat Weight' in keys:
        b.inputs['Coat Weight'].default_value = coat
        b.inputs['Coat Roughness'].default_value = 0.05
    if 'Transmission Weight' in keys and trans:
        b.inputs['Transmission Weight'].default_value = trans
        b.inputs['Roughness'].default_value = min(rough, 0.05)
    if 'Emission Color' in keys:
        b.inputs['Emission Color'].default_value = (*emit, 1.0)
        if 'Emission Strength' in keys:
            b.inputs['Emission Strength'].default_value = 1.0
    return m

# the game's paints (cars.rs), as a two-coat metallic: the base tint over
# the flake, the clearcoat's gloss
KINDS = {
    'sedan': dict(paint=(0.57, 0.60, 0.64), sign=False),
    'suv':   dict(paint=(0.36, 0.38, 0.41), sign=False),
    'taxi':  dict(paint=(0.82, 0.53, 0.17), sign=True),
}

def build(kind):
    parts = car_parts(os.path.join(ROOT, 'crates', 'jahamun', 'assets', f'car_{kind}.bin'))
    mats = {
        'body': mat('paint', KINDS[kind]['paint'], rough=0.38, metal=1.0, coat=1.0),
        'glass': mat('glass', (0.9, 0.95, 1.0), rough=0.02, metal=0.1, coat=0.5, trans=0.9),
        'tyre': mat('tyre', (0.012, 0.012, 0.015), rough=0.92),
        'rim': mat('rim', (0.58, 0.60, 0.63), rough=0.15, metal=0.95),
        'chrome': mat('chrome', (0.72, 0.74, 0.77), rough=0.10, metal=1.0),
        'lamp': mat('lamphouse', (0.02, 0.02, 0.03), rough=0.25, metal=0.4),
        'plate': mat('plate', (0.66, 0.64, 0.58), rough=0.4, emit=(0.22, 0.21, 0.18)),
        'interior': mat('interior', (0.05, 0.05, 0.055), rough=0.9, emit=(0.10, 0.10, 0.11)),
    }
    for (i, (name, verts, tris)) in enumerate(parts):
        # a wheel part splits by face radius: the outer band the tyre
        # (black rubber), the inner disc the alloy - one mesh carried one
        # material for both, which read as a chrome doughnut
        if name == 'rim' and len(tris) > 100:
            cx = sum(v[0] for v in verts) / len(verts)
            cz = sum(v[2] for v in verts) / len(verts)
            cy = sum(v[1] for v in verts) / len(verts)
            import math as _m
            def rad(v):
                return _m.hypot(v[1] - cy, v[2] - cz)
            rmax = max(rad(v) for v in verts)
            tyre_f = [t for t in tris if sum(rad(verts[i]) for i in t) / 3.0 > rmax * 0.80]
            rim_f = [t for t in tris if t not in tyre_f]
            for (nm, faces, mm) in ((f'{name}_tyre', tyre_f, mats['tyre']), (f'{name}_alloy', rim_f, mats['rim'])):
                if not faces:
                    continue
                me = bpy.data.meshes.new(f'{kind}_{nm}_{i}')
                me.from_pydata([to_blender(v) for v in verts], [], faces)
                me.update()
                ob = bpy.data.objects.new(me.name, me)
                bpy.context.collection.objects.link(ob)
                me.materials.append(mm)
                for po in me.polygons:
                    po.use_smooth = True
                continue
        me = bpy.data.meshes.new(f'{kind}_{name}_{i}')
        me.from_pydata([to_blender(v) for v in verts], [], [tuple(t) for t in tris])
        me.update()
        ob = bpy.data.objects.new(me.name, me)
        bpy.context.collection.objects.link(ob)
        me.materials.append(mats.get(name, mats['rim']))
        # the panels flow: smooth shading and a render-only subsurf (the
        # game's own mesh is untouched - this is the photograph's lens, not
        # the asset's geometry)
        for po in me.polygons:
            po.use_smooth = True
        if name in ('body', 'glass', 'tyre', 'rim', 'chrome'):
            md = ob.modifiers.new('flow', 'SUBSURF')
            md.levels = 0
            md.render_levels = 1
            md.subdivision_type = 'CATMULL_CLARK'
    # the taxi's lit roof sign (the game's own; the models have no sign)
    if KINDS[kind]['sign']:
        bpy.ops.mesh.primitive_cube_add(location=(0.0, 0.05, 1.55), rotation=(0, math.pi / 2, 0))
        sp = bpy.context.active_object
        sp.scale = (0.23, 0.08, 0.075)
        sp.data.materials.append(mat('sign', (1.0, 0.93, 0.6), rough=0.3, emit=(2.2, 2.0, 1.2)))

def studio():
    # Cycles: the raytraced reflections (the paint's bands, the floor's
    # mirror of the car), and the film response: AgX (a photographic
    # tonemap, not the raw display)
    bpy.context.scene.render.engine = 'CYCLES'
    bpy.context.scene.cycles.samples = 96
    bpy.context.scene.cycles.use_denoising = True
    try:
        bpy.context.scene.view_settings.view_transform = 'AgX'
        bpy.context.scene.view_settings.look = 'AgX - Punchy'
    except Exception:
        pass
    world = bpy.data.worlds.new('studio')
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes['Background']
    bg.inputs[0].default_value = (0.03, 0.033, 0.04, 1.0)
    bg.inputs[1].default_value = 0.25
    from mathutils import Vector
    # the key: a big soft box above-front; the fill: a cooler card; the rim:
    # a strip behind, so every panel's curve gets an edge
    for (name, loc, size, e, shape) in [
        ('key', (5.0, -5.5, 5.5), (6.0, 6.0), 1800.0, 'SQUARE'),
        ('fill', (-7.0, -1.0, 2.5), (5.0, 5.0), 400.0, 'SQUARE'),
        # the strips: long and narrow, the bands a clearcoat paints down a flank
        ('rim', (0.5, 7.5, 3.5), (9.0, 1.2), 1200.0, 'RECTANGLE'),
        ('top', (0.0, 0.0, 8.0), (12.0, 1.6), 1600.0, 'RECTANGLE'),
    ]:
        ld = bpy.data.lights.new(name, 'AREA')
        ld.size = max(size)
        if shape == 'RECTANGLE':
            ld.shape = 'RECTANGLE'
            ld.size = size[0]
            ld.size_y = size[1]
        light = bpy.data.objects.new(name, ld)
        bpy.context.collection.objects.link(light)
        light.location = loc
        light.rotation_euler = Vector((-loc[0], -loc[1], -loc[2])).to_track_quat('-Z', 'Y').to_euler()
        ld.energy = e
    bpy.ops.mesh.primitive_plane_add(size=26, location=(0, 0, 0))
    ground = bpy.context.active_object
    ground.data.materials.append(mat('ground', (0.05, 0.055, 0.065), rough=0.08, metal=0.4))

for kind in ('sedan', 'suv', 'taxi'):
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    for m in list(bpy.data.materials):
        bpy.data.materials.remove(m, do_unlink=True)
    build(kind)
    studio()
    cam = bpy.data.cameras.new('cam')
    cam.lens = 52
    cam_ob = bpy.data.objects.new('cam', cam)
    bpy.context.collection.objects.link(cam_ob)
    bpy.context.scene.camera = cam_ob
    R = 7.6
    from mathutils import Vector
    target = Vector((0.0, 0.0, 0.7))
    ground = next((o for o in bpy.data.objects if o.name.startswith('Plane')), None)
    for (ei, el) in enumerate((24.0, 8.0, -1.0)):
        for (ai, az) in enumerate((38.0, 90.0, 142.0)):
            a = math.radians(az)
            e = math.radians(el)
            cam_ob.location = (R * math.cos(e) * math.sin(a), -R * math.cos(e) * math.cos(a), 0.7 + R * math.sin(e))
            d = target - cam_ob.location
            cam_ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
            let_alone = ground
            bpy.context.scene.render.resolution_x = 640
            bpy.context.scene.render.resolution_y = 480
            bpy.context.scene.render.filepath = os.path.join(OUT, 'cells', f'{kind}_{ei}_{ai}.png')
            bpy.context.scene.render.image_settings.file_format = 'PNG'
            bpy.ops.render.render(write_still=True)
    print(f'cells written for {kind}')

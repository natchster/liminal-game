"""The car assets' own assessment sheet (W18): the game's shipped .bin files
rendered from nine sides by the local Blender — the ground truth of what the
game draws, not what the modeller meant. Reads the CARM format the game
loads (crates/jahamun/assets/car_<kind>.bin), rebuilds each part at its
baked place (the file's vertices ARE the world — a part's bounds tell where
it landed), and renders a 3x3 sheet of views (nose, 3/4, side, rear, above)
per kind, plus a parts report.

Run:

    /Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup \
        --python assets/src/jahamun/assess_cars.py -- [--out DIR]
"""
import bpy, sys, os, math, struct

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
OUT = (argv[argv.index('--out') + 1] if '--out' in argv else '.') 
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
os.makedirs(OUT, exist_ok=True)

def car_parts(path):
    """Read a CARM v2 file: (name, verts [(x,y,z)], tris [(a,b,c)]) a part,
    in the game's frame (x across, y up, z the length, the nose at -z)."""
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
        at += n * 12  # normals
        at += n * 8   # uvs
        tris = []
        idx = []
        for i in range(tri):
            (a,) = struct.unpack('<H', d[at:at+2]); at += 2
            idx.append(a)
        for i in range(0, tri, 3):
            tris.append((idx[i], idx[i+1], idx[i+2]))
        parts.append((name, verts, tris))
    return parts

# the game's frame to Blender's: (x, y_up, z_len) -> (x, -z_len, y_up) so
# the nose (-z in the game) sits at -y in Blender and the camera orbits in
# the XY plane
def to_blender(p):
    return (p[0], -p[2], p[1])

def mesh_of(name, verts, tris, mat):
    me = bpy.data.meshes.new(name)
    me.from_pydata([to_blender(v) for v in verts], [], [tuple(t) for t in tris])
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(ob)
    me.materials.append(mat)
    return ob

MATS = {}
def mat_of(name, color):
    if name not in MATS:
        m = bpy.data.materials.new(name)
        m.use_nodes = False
        m.diffuse_color = color
        MATS[name] = m
    return MATS[name]

# the parts' own colours: the body grey-blue, the glass dark, the tyres
# black, the rims silver — so a sheet shows what landed where
PART_COLORS = {
    'body': (0.55, 0.58, 0.62, 1.0),
    'glass': (0.10, 0.14, 0.18, 1.0),
    'tyre': (0.02, 0.02, 0.03, 1.0),
    'rim': (0.75, 0.78, 0.82, 1.0),
}

def report(kind, parts):
    print(f'--- {kind}: {len(parts)} parts')
    for (name, verts, tris) in parts:
        xs = [v[0] for v in verts]; ys = [v[1] for v in verts]; zs = [v[2] for v in verts]
        print(f'  {name:6} {len(verts):5} verts {len(tris):5} tris  x[{min(xs):6.2f},{max(xs):6.2f}] '
              f'y[{min(ys):5.2f},{max(ys):5.2f}] z[{min(zs):6.2f},{max(zs):6.2f}]')

def sheet(kind, parts):
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    for (i, (name, verts, tris)) in enumerate(parts):
        mesh_of(f'{kind}_{name}_{i}', verts, tris, mat_of(name, PART_COLORS.get(name, (1, 0, 1, 1))))
    # the studio: a plain world and a sun
    world = bpy.data.worlds.new('studio')
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes['Background']
    bg.inputs[0].default_value = (0.42, 0.44, 0.48, 1.0)
    bg.inputs[1].default_value = 1.0
    ld = bpy.data.lights.new('sun', 'SUN')
    light = bpy.data.objects.new('sun', ld)
    bpy.context.collection.objects.link(light)
    light.rotation_euler = (math.radians(55), math.radians(20), 0)
    ld.energy = 3.0
    # nine views: three rows of elevation (low, level, high) x three angles
    # (nose 3/4, side, rear 3/4 — the nose at -y)
    cam = bpy.data.cameras.new('cam')
    cam_ob = bpy.data.objects.new('cam', cam)
    bpy.context.collection.objects.link(cam_ob)
    cam.lens = 50
    bpy.context.scene.camera = cam_ob
    R = 7.5
    views = []
    for (ei, el) in enumerate((25.0, 8.0, -20.0)):
        for (ai, az) in enumerate((35.0, 90.0, 145.0)):
            views.append((ei, ai, el, az))
    cells = []
    from mathutils import Vector
    target = Vector((0.0, 0.0, 0.7))
    for (ei, ai, el, az) in views:
        a = math.radians(az)
        e = math.radians(el)
        cam_ob.location = (R * math.cos(e) * math.sin(a), -R * math.cos(e) * math.cos(a), 0.7 + R * math.sin(e))
        d = target - cam_ob.location
        cam_ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
        bpy.context.scene.render.resolution_x = 500
        bpy.context.scene.render.resolution_y = 400
        bpy.context.scene.render.filepath = os.path.join(OUT, f'{kind}_{ei}_{ai}.png')
        bpy.context.scene.render.image_settings.file_format = 'PNG'
        bpy.ops.render.render(write_still=True)
        cells.append(bpy.context.scene.render.filepath)
    # (the 3x3 sheet is composed outside: this Blender's python has no PIL)
    print(f'cells written for {kind}')

for kind in ('sedan', 'suv', 'taxi'):
    path = os.path.join(ROOT, 'crates', 'jahamun', 'assets', f'car_{kind}.bin')
    parts = car_parts(path)
    report(kind, parts)
    sheet(kind, parts)

"""One wheel from each .bin, side by side, the proof's own camera math
(W21: does the transplanted wheel really lose its spokes?)."""
import bpy, sys, os, math, struct

argv = sys.argv[sys.argv.index('--') + 1:]
A = argv[argv.index('--a') + 1]
B = argv[argv.index('--b') + 1]
OUT = argv[argv.index('--out') + 1] if '--out' in argv else 'lab/rims.png'

def read(path):
    d = open(path, 'rb').read()
    at = 12
    count = struct.unpack('<I', d[8:12])[0]
    parts = []
    for _ in range(count):
        name = d[at:at+16].rstrip(b'\0').decode(); at += 16
        n = struct.unpack('<I', d[at:at+4])[0]; at += 4
        tri = struct.unpack('<I', d[at:at+4])[0]; at += 4
        pos = d[at:at+n*12]; at += n*12 + n*12 + n*8 + tri*2
        idx = d[at-tri*2:at]
        parts.append((name, n, tri, pos, idx))
    return parts

def add(path, dx):
    for (name, n, tri, pos, idx) in read(path):
        if name != 'rim' or tri < 100:
            continue
        verts = [struct.unpack_from('<fff', pos, i*12) for i in range(n)]
        keep = [i for i in range(n) if verts[i][0] > 0.2 and verts[i][2] > 0.5]
        if not keep:
            continue
        remap = {v: k for (k, v) in enumerate(keep)}
        me = bpy.data.meshes.new(f'{name}_{dx}')
        cx = sum(verts[i][0] for i in keep)/len(keep)
        cz = sum(verts[i][2] for i in keep)/len(keep)
        cy = sum(verts[i][1] for i in keep)/len(keep)
        co = [(verts[i][0]-cx+dx, verts[i][1]-cy, verts[i][2]-cz) for i in keep]
        faces = []
        for t in range(tri//3):
            (a, b, c) = struct.unpack_from('<HHH', idx, t*6)
            if a in remap and b in remap and c in remap:
                faces.append((remap[a], remap[b], remap[c]))
        me.from_pydata(co, [], faces)
        me.update()
        ob = bpy.data.objects.new(me.name, me)
        bpy.context.collection.objects.link(ob)
        m = bpy.data.materials.new(f'm{dx}')
        m.use_nodes = True
        b = m.node_tree.nodes['Principled BSDF']
        b.inputs['Base Color'].default_value = (0.42, 0.44, 0.47, 1.0)
        b.inputs['Metallic'].default_value = 0.95
        b.inputs['Roughness'].default_value = 0.18
        me.materials.append(m)
        print(f'  {dx}: {len(keep)} verts, {len(faces)} faces')

add(A, -1.4)
add(B, 1.4)

world = bpy.data.worlds.new('s')
bpy.context.scene.world = world
world.use_nodes = True
bg = world.node_tree.nodes['Background']
bg.inputs[0].default_value = (0.04, 0.04, 0.05, 1.0)
bg.inputs[1].default_value = 0.4
from mathutils import Vector
for (name, loc, size, e) in [
    ('key', (3.5, -3.5, 3.0), 4.0, 1200.0),
    ('rim', (0.0, 4.5, 2.0), 7.0, 800.0),
]:
    ld = bpy.data.lights.new(name, 'AREA')
    ld.size = size
    light = bpy.data.objects.new(name, ld)
    bpy.context.collection.objects.link(light)
    light.location = loc
    light.rotation_euler = Vector((-loc[0], -loc[1], -loc[2])).to_track_quat('-Z', 'Y').to_euler()
    ld.energy = e
cam = bpy.data.cameras.new('cam')
cam.lens = 45
cam_ob = bpy.data.objects.new('cam', cam)
bpy.context.collection.objects.link(cam_ob)
bpy.context.scene.camera = cam_ob
# the proof's own orbit math: the camera 2.2 out at the front-quarter
R = 2.2
a = math.radians(35)
cam_ob.location = (R * math.sin(a), -R * math.cos(a), 0.15)
d = Vector((0.0, 0.0, 0.05)) - Vector(cam_ob.location)
cam_ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
bpy.context.scene.render.resolution_x = 900
bpy.context.scene.render.resolution_y = 460
bpy.context.scene.render.filepath = OUT
bpy.context.scene.render.image_settings.file_format = 'PNG'
bpy.ops.render.render(write_still=True)
print('wrote', OUT)

"""Render one wheel from the donor GLB alone (W21): is the spoke detail in
the source model at all?"""
import bpy, sys, os, math
argv = sys.argv[sys.argv.index('--') + 1:]
SRC = argv[argv.index('--src') + 1]
bpy.ops.import_scene.gltf(filepath=SRC)
# the four wheel objects (the probe's names)
wheels = [o for o in bpy.data.objects if o.type == 'MESH' and (o.material_slots and any(m and 'wheel' in m.name.lower() for m in o.material_slots))]
print(f'{len(wheels)} wheel objects')
for o in list(bpy.data.objects):
    if o not in wheels:
        bpy.data.objects.remove(o, do_unlink=True)
w = wheels[0]
ws = [w.matrix_world @ v.co for v in w.data.vertices]
c = (sum(p.x for p in ws)/len(ws), sum(p.y for p in ws)/len(ws), sum(p.z for p in ws)/len(ws))
w.location = w.location - __import__('mathutils').Vector(c) if False else w.location
for o in bpy.data.objects:
    if o.type == 'MESH':
        o.location = (-c[0], -c[1], -c[2])
        m = o.modifiers.new('d', 'SUBSURF') if False else None
world = bpy.data.worlds.new('studio')
bpy.context.scene.world = world
world.use_nodes = True
bg = world.node_tree.nodes['Background']
bg.inputs[0].default_value = (0.05, 0.05, 0.06, 1.0)
bg.inputs[1].default_value = 0.3
ld = bpy.data.lights.new('key', 'AREA')
ld.size = 3.0
light = bpy.data.objects.new('key', ld)
bpy.context.collection.objects.link(light)
light.location = (2.5, -2.0, 2.5)
light.rotation_euler = (math.radians(50), 0, math.radians(40))
ld.energy = 600
cam = bpy.data.cameras.new('cam')
cam.lens = 60
cam_ob = bpy.data.objects.new('cam', cam)
bpy.context.collection.objects.link(cam_ob)
bpy.context.scene.camera = cam_ob
from mathutils import Vector
cam_ob.location = (0.9, -1.2, 0.35)
d = Vector((0, 0, 0)) - Vector((0.9, -1.2, 0.35))
cam_ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
bpy.context.scene.render.resolution_x = 700
bpy.context.scene.render.resolution_y = 560
bpy.context.scene.render.filepath = 'lab/wheel_source.png'
bpy.context.scene.render.image_settings.file_format = 'PNG'
bpy.ops.render.render(write_still=True)
print('wrote lab/wheel_source.png')

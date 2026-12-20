"""Import the open car models (W21: the maintainer's word - remodel from
scratch, detailed and photorealistic, the 3x3 photo-like) and audit them:
the parts, their bounds (the real scale), the materials and their textures.
The sources are CC-BY Sketchfab models mirrored in Objaverse (HuggingFace),
downloaded to target/carmodels2/.

Run:

    /Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup \
        --python assets/src/jahamun/audit_cars2.py -- [--src FILE]
"""
import bpy, sys, os, math

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
SRC = argv[argv.index('--src') + 1] if '--src' in argv else ''

for ob in list(bpy.data.objects):
    bpy.data.objects.remove(ob, do_unlink=True)
bpy.ops.import_scene.gltf(filepath=SRC)
print(f'imported {SRC}')

obs = [o for o in bpy.data.objects if o.type == 'MESH']
print(f'{len(obs)} meshes')
for o in obs:
    me = o.data
    # the world-space bounds (the object's own transform applied)
    ws = [o.matrix_world @ v.co for v in me.vertices]
    xs = [p.x for p in ws]; ys = [p.y for p in ws]; zs = [p.z for p in ws]
    mats = [m.name for m in me.materials]
    print('  {:32} {:6} verts {:6} tris  x[{:+7.2f},{:+7.2f}] y[{:+7.2f},{:+7.2f}] z[{:+7.2f},{:+7.2f}]  mats {}'
          .format(o.name, len(me.vertices), len(me.polygons), min(xs), max(xs), min(ys), max(ys), min(zs), max(zs), mats[:3]))

# the materials and their textures
for m in bpy.data.materials:
    if not m.use_nodes:
        continue
    n = m.node_tree.nodes
    bsdf = next((x for x in n if x.type == 'BSDF_PRINCIPLED'), None)
    if bsdf is None:
        continue
    texs = [x for x in n if x.type == 'TEX_IMAGE']
    print('  mat {:24} rough {:.2f} metal {:.2f} tex {}'.format(
        m.name, bsdf.inputs['Roughness'].default_value, bsdf.inputs['Metallic'].default_value,
        [(t.image.name if t.image else '?') for t in texs]))

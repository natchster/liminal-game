"""Probe a GLB's objects: the names, the sizes, the materials — to know what
to take and how to name it (the K5 exports one material for everything, so
the parts come by the object's own name and place)."""
import bpy, sys, os
argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
SRC = argv[argv.index('--src') + 1]
bpy.ops.import_scene.gltf(filepath=SRC)
meshes = [o for o in bpy.data.objects if o.type == 'MESH']
print(f'{len(meshes)} meshes:')
rows = []
for o in meshes:
    ws = [o.matrix_world @ v.co for v in o.data.vertices]
    if not ws:
        continue
    xs = sorted(p.x for p in ws); ys = sorted(p.y for p in ws); zs = sorted(p.z for p in ws)
    mats = [m.name if m else '-' for m in o.material_slots]
    rows.append((o.name, len(o.data.polygons), (xs[0], xs[-1]), (ys[0], ys[-1]), (zs[0], zs[-1]), mats[:2]))
for (name, tris, bx, by, bz, mats) in sorted(rows, key=lambda r: -r[1])[:40]:
    print(f'  {name[:28]:28} {tris:6} tris  x[{bx[0]:7.1f},{bx[1]:7.1f}] y[{by[0]:7.1f},{by[1]:7.1f}] z[{bz[0]:6.1f},{bz[1]:6.1f}]  {",".join(mats)[:40]}')

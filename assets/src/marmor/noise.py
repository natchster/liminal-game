"""
The noise pass of the Marmor prop families: run by `cargo xtask assets props`
(xtask/src/marmor.rs) in Blender headless, once per build.

A Marmor family builds its clean shapes; a part whose last op is `noisy(…)`
is exported clean, and this script gives it propkit's own `noisy` (Blender's
Perlin: the same values the Blender families get) and `finish` (the crease
angle and the weighted normals), so a part ported keeps its shape and its
shading. Blender stays the Perlin's home: its tables are Blender's, and
Marmor's expression language has no tables to write it in.

    blender --background --factory-startup --python assets/src/marmor/noise.py -- <out_dir>

<out_dir>/noise.json, written by the xtask:
    [{"family": "<family>", "obj": "<path>.obj",
      "parts": {"Name": {"amount": 0.002, "scale": 20, "seed": 0, "axis": null | [x, y, z],
                         "smooth": 35, "flat": false}}}]
writes <out_dir>/<family>.noise.json: {Name: the pack dict of props.py}.

The OBJ is Marmor's: Z-up vertices (`v`), polygons of any size (`f`), one
object (`o`) per part. Its vertices are read into the game's frame,
(x, z, -y); split corners (an export with custom normals writes one vertex
per corner) are welded back before anything is displaced.
"""
import sys, os, json
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'blender'))
from propkit import Shape, weld, noisy, finish, pack


def read_obj(path):
    """{object: (verts [Vector, the game's frame], faces [(ids)])}. The OBJ's
    indices are one list for the whole file; each object takes its own."""
    objs, cur, v, f = {}, None, [], []
    for line in open(path):
        if line.startswith('v '):
            x, y, z = (float(t) for t in line.split()[1:4])
            v.append(Vector((x, z, -y)))
        elif line.startswith('o '):
            if cur is not None:
                objs[cur] = f
            cur, f = line[2:].strip(), []
        elif line.startswith('f '):
            f.append(tuple(int(t.split('/')[0]) - 1 for t in line.split()[1:]))
    if cur is not None:
        objs[cur] = f
    out = {}
    for name, faces in objs.items():
        used = sorted({i for t in faces for i in t})
        local = {i: k for k, i in enumerate(used)}
        out[name] = ([v[i] for i in used], [tuple(local[i] for i in t) for t in faces])
    return out


def main(out_dir):
    jobs = json.load(open(os.path.join(out_dir, 'noise.json')))
    for job in jobs:
        objs = read_obj(job['obj'])
        packed = {}
        for name, p in job['parts'].items():
            if name not in objs:
                raise SystemExit(f"[noise] {job['family']}: {name} is not in {job['obj']}")
            v, f = objs[name]
            s = weld(Shape(v, f), 1e-6)
            s = noisy(s, p['amount'], p['scale'], p['seed'], tuple(p['axis']) if p.get('axis') else None)
            pos, nrm, tris = finish(name, s, p.get('smooth', 35.0), not p.get('flat', False), p.get('flat', False))
            if len(pos) > 65535:
                raise SystemExit(f"[noise] {name}: {len(pos)} vertices (max 65535)")
            packed[name] = pack(pos, nrm, tris)
        out = os.path.join(out_dir, f"{job['family']}.noise.json")
        json.dump(packed, open(out, 'w'))
        print(f"[noise] {job['family']}: {len(packed)} parts")


if __name__ == '__main__':
    argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    if len(argv) != 1:
        raise SystemExit('usage: noise.py -- <out_dir>')
    main(argv[0])

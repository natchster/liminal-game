"""Transplant the wheels from one car's .bin to another (W21): the K5 sedan
exports without wheels, so the Sportage's own (already in the game's frame)
are taken — their four clusters told apart by place, each re-centred and
set at the receiving car's wheelbase and track — and appended to its .bin.

Run (python3, no Blender):

    python3 assets/src/jahamun/transplant_wheels.py FROM.bin TO.bin OUT.bin
        [--wheelbase 2.85] [--track 1.56] [--wheel-z 0.34]
"""
import struct, sys

def read(path):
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
        pos = d[at:at+n*12]; at += n*12
        nrm = d[at:at+n*12]; at += n*12
        uv = d[at:at+n*8]; at += n*8
        idx = d[at:at+tri*2]; at += tri*2
        parts.append(dict(name=name, n=n, tri=tri, pos=pos, nrm=nrm, uv=uv, idx=idx))
    return parts

def write(path, parts):
    out = bytearray(b'CARM')
    out += struct.pack('<I', 2)
    out += struct.pack('<I', len(parts))
    for p in parts:
        out += p['name'].encode().ljust(16, b'\0')
        out += struct.pack('<I', p['n'])
        out += struct.pack('<I', p['tri'])
        out += p['pos'] + p['nrm'] + p['uv'] + p['idx']
    open(path, 'wb').write(bytes(out))

def f3(b, i):
    return struct.unpack_from('<fff', b, i * 12)

def f3w(b, i, v):
    struct.pack_into('<fff', b, i * 12, *v)

def main():
    argv = sys.argv[1:]
    src, dst, out = argv[0], argv[1], argv[2]
    def opt(name, default):
        return float(argv[argv.index(name) + 1]) if name in argv else default
    wheelbase = opt('--wheelbase', 2.85)
    track = opt('--track', 1.56)
    wz = opt('--wheel-z', 0.34)
    # the donor's wheel parts
    donor = read(src)
    wheels = [p for p in donor if p['name'] == 'rim']
    assert wheels, 'the donor has no wheel parts'
    # every vertex's place: which wheel (the x/z quadrant), each cluster's
    # own centre, re-set at the receiver's wheel positions
    for p in wheels:
        pos = bytearray(p['pos'])
        # the four clusters by (x, z) sign (a wheel's own x span is small)
        clusters = {}
        for i in range(p['n']):
            (x, y, z) = f3(pos, i)
            k = (1 if x > 0 else -1, 1 if z > 0 else -1)
            clusters.setdefault(k, []).append(i)
        for (k, ids) in clusters.items():
            cx = sum(f3(pos, i)[0] for i in ids) / len(ids)
            cz = sum(f3(pos, i)[2] for i in ids) / len(ids)
            cy = sum(f3(pos, i)[1] for i in ids) / len(ids)
            # the re-place: the cluster's own centre off, the receiver's
            # wheel on (the x at the track's half, z at the wheelbase's
            # half, y kept - the wheels' own heights already sit on the
            # ground in the donor's frame)
            for i in ids:
                (x, y, z) = f3(pos, i)
                f3w(pos, i, (x - cx + k[0] * track / 2.0, y, z - cz + k[1] * wheelbase / 2.0))
        p['pos'] = bytes(pos)
    # append to the receiver
    recv = read(dst)
    recv = [p for p in recv if p['name'] not in ('rim', 'tyre')]
    write(out, recv + wheels)
    print(f'transplanted {len(wheels)} wheel parts -> {out} ({sum(p["tri"]//3 for p in wheels)} tris)')

main()

"""The rooms' surfaces and their wear (`build.py`): a CC0 photograph under
the work of its kind, and the wear of a real room over it in linear light.

One surface aging in place: the base (the photograph delighted, its seams,
tie holes, tile faces) is drawn from one fixed stream, the same at every
grime level; the wear from another fixed stream whose marks are drawn in a
fixed order and number, so level `g` holds every mark of level `g - 1` with
more over it. Each texture is then graded to the
mean sRGB colour of the canvas surface it replaced (`TARGET`), so a floor
keeps its light; the dirt goes where dirt goes (the foot of a wall, the
recesses, under a leak), and the clean parts between are the cleaner for it.

Grime: 0 kept (its own age: the seams, a scuff), 1 aged (yellowed, dusty at
the foot, the first stain, the recesses dirty), 2 dirty (a damp foot and a
tide line, stains with rims, runs from a cause, mould in the damp), 3 ruined
(a higher tide with its salt bloom, the paint flaked off it, long cracks,
the backing through the pile).

Walls: the image's last row is the floor (the game lays v = y / scale from
the floor): 3.2 x 3.2 m for the concrete, 4 x 5 m for the drywall and the
paint (taller than any room's wall, so the skirting and the foot's damp never
repeat up the Showroom's 4.4-4.9 m walls), brick 3.6 x 1.2 m, glazed tile 1.2 x 1.2 m (15 cm squares) on the walls and
4 x 4 m (50 cm) on the floor; floors and ceilings 4 x 4 m.

Needs the photographs `build.py` fetches (its `ambientcg`) and `texlib`.
"""
import numpy as np
from scipy import ndimage

import texlib as T

ROOM = 1024
# px a metre: 4 m across a repeat (3.2 m for the concrete wall); 3.1 m up a
# wall by default, 3.2 for the concrete, 5 for the drywall and the paint
PPM = ROOM / 4.0
PPM_Y = ROOM / 3.1
PPM_Y_DW = ROOM / 5.0
PPM_C = ROOM / 3.2

# The mean sRGB colour (0-255) of the old canvas surface for each grime 0-3
# (target/texture-stats.tsv, the test textures_and_surfaces)
TARGET = {
    "wall_drywall": [(196.48, 190.83, 175.53), (185.85, 180.78, 162.15), (173.41, 167.13, 144.45), (150.28, 143.10, 118.18)],
    "wall_paint": [(200.28, 194.52, 178.78), (192.23, 186.91, 167.61), (175.57, 169.11, 146.02), (153.72, 146.37, 120.82)],
    "wall_concrete": [(133.75, 130.06, 123.02), (119.09, 115.31, 106.84), (101.31, 97.72, 89.49), (83.62, 80.90, 73.53)],
    "wall_brick": [(112.89, 67.74, 52.48), (98.47, 59.14, 45.52), (78.69, 47.40, 36.60), (61.10, 37.02, 28.68)],
    "wall_tile": [(232.32, 235.38, 234.33), (222.60, 225.43, 223.81), (211.51, 214.03, 211.53), (199.19, 201.42, 198.33)],
    "floor_concrete": [(126.88, 123.42, 118.67), (114.73, 111.02, 103.86), (91.22, 88.67, 82.02), (72.37, 69.90, 64.08)],
    "floor_office": [(91.54, 97.43, 107.27), (84.71, 88.51, 94.19), (76.58, 76.30, 74.12), (67.84, 63.75, 56.01)],
    "floor_tile": [(225.66, 233.10, 234.65), (215.46, 222.66, 223.64), (204.16, 210.94, 210.99), (192.59, 199.11, 198.56)],
    "ceil_slab": [(128.91, 126.16, 119.82), (115.36, 112.67, 106.51), (100.07, 97.20, 89.99), (81.99, 78.98, 72.46)],
    "ceil_plaster": [(221.03, 219.09, 210.69), (209.60, 206.61, 194.96), (193.83, 188.60, 171.02), (171.48, 164.20, 141.29)],
}

# How much of the old canvas's darkening with grime the albedo keeps: the
# place's light fails with its grime (`GRIME_LIGHT`, to 30%), and a wall whose
# paint also darkened by the whole of it crushed to black (the office carpet
# tiles, the floor concrete). The clean and aged levels keep the old means;
# the dirty and ruined keep three quarters and 65% of their drop from the aged
# one: a long-abandoned place is dingy all over (a film of soot and dust,
# `film`), and the marks are over it. (At half and 40% the deep floors read
# renovated: the wear triage's second look.)
KEEP = [1.0, 1.0, 0.75, 0.65]


def target(kind, g):
    """The mean sRGB colour of the canvas surface at grime `g`, the dirty and
    ruined levels brought back toward the aged one (`KEEP`)."""
    aged, own = TARGET[kind][1], TARGET[kind][g]
    return tuple(a + (o - a) * KEEP[g] for a, o in zip(aged, own))


# the colours of the wear (sRGB 0-255)
SOOT = (28, 26, 22)
DAMP = (48, 40, 26)
SALT = (214, 210, 198)
RUST = (120, 60, 20)
TAN = (150, 118, 62)      # a stain of tea-coloured water
BROWN = (96, 68, 30)      # an older, darker stain
MOULD = (36, 42, 24)
PLASTER = (205, 198, 182)  # paint flaked off: the plaster under it
CHIP = (150, 120, 90)      # a glazed tile's chipped corner: the biscuit under
BACKING = (78, 62, 44)     # a carpet worn through: its backing
SEAM = 32                  # px of the blend that makes a photograph meet itself
GRAVEL = (150, 146, 136)   # a spall: the aggregate under the skin
GRIME = (70, 62, 48)       # the dirt of a recess: grout, mortar, a seam


# ---------------------------------------------------------------- helpers ---

def room_photo(asset, w=ROOM, h=ROOM, sigma=200, strength=0.7):
    """An ambientCG colour photograph, its slow light divided out, resized, and
    made to meet itself at its edges (the photograph's vignette left its
    border darker: a line at every repeat, the picture's fault `tiled`)."""
    import build
    img = T.delight(T.load(build.ambientcg(asset, "Color")), sigma, strength)
    # (wider by the blend, then wrapped: the result is w x h again)
    img = np.clip(T.resize(img, w + SEAM, h + SEAM), 0.0, 1.0)
    return np.clip(T.periodic(img, SEAM), 0.0, 1.0)


def match_mean(lin, target, sat=1.0, warm=1.0, iters=16):
    """Scale linear light so its sRGB mean matches target (0-255, sRGB):
    a scalar gain keeps the light; warm of the per-channel difference
    carries the target's tint (1 its own, 0 the photograph's). sat scales
    colour about its luminance first."""
    if sat != 1.0:
        L = T.lum(lin)[..., None]
        lin = L + (lin - L) * sat
    t = np.array(target, np.float32) / 255.0
    for _ in range(iters):
        cur = T.to_srgb(np.clip(lin, 0.0, 1.0)).reshape(-1, 3).mean(0)
        ratio = t / np.maximum(cur, 1e-4)
        scalar = float(ratio.mean())
        gain = scalar * (1.0 + (ratio / scalar - 1.0) * warm)
        lin = np.clip(lin * gain.astype(np.float32), 0.0, 1.0)
    return lin


def grain(rng, h, w, sigma, amp):
    """A multiplicative per-pixel noise field in linear light (periodic)."""
    n = rng.normal(size=(h, w)).astype(np.float32)
    if sigma > 0:
        n = ndimage.gaussian_filter(n, sigma, mode="wrap")
    n /= n.std() + 1e-6
    return 1.0 + amp * n


def blob_mask(h, w, blobs):
    """Soft elliptical blobs on a periodic field: (cx, cy, rx, ry, rot,
    amp[, power]); overlaps take the strongest."""
    m = np.zeros((h, w), np.float32)
    for b in blobs:
        cx, cy, rx, ry, rot, amp = b[:6]
        power = b[6] if len(b) > 6 else 1.6
        R = min(int(max(rx, ry) * 1.1) + 1, min(h, w) // 2 - 1)
        ys = np.arange(int(cy) - R, int(cy) + R + 1) % h
        xs = np.arange(int(cx) - R, int(cx) + R + 1) % w
        yy, xx = np.meshgrid(ys.astype(np.float32), xs.astype(np.float32), indexing="ij")
        dx = xx - cx
        dy = yy - cy
        dx -= w * np.round(dx / w)
        dy -= h * np.round(dy / h)
        c, s = np.cos(rot), np.sin(rot)
        u = (dx * c + dy * s) / rx
        v = (-dx * s + dy * c) / ry
        d = np.sqrt(u * u + v * v)
        add = amp * np.clip(1.0 - d, 0.0, 1.0) ** power
        sub = m[np.ix_(ys, xs)]
        m[np.ix_(ys, xs)] = np.maximum(sub, add)
    return m


def mix(lin, mask, color):
    """Alpha-over a flat sRGB color through mask in linear light."""
    c = T.to_lin(np.array(color, np.float32) / 255.0)
    m = np.clip(mask, 0.0, 1.0)[..., None].astype(np.float32)
    return lin * (1.0 - m) + c[None, None, :] * m


def wrapped_mask(w, h, draw, blur=0.0):
    """A grey mask drawn by draw(image_draw, ox, oy) at the nine wrapped
    copies of a w x h canvas (so marks cross the edges seamlessly)."""
    from PIL import Image as _I, ImageDraw as _D, ImageFilter as _F
    im = _I.new("L", (w, h), 0)
    d = _D.Draw(im)
    for ox in (-w, 0, w):
        for oy in (-h, 0, h):
            draw(d, ox, oy)
    if blur:
        im = im.filter(_F.GaussianBlur(blur))
    return np.asarray(im, np.float32) / 255.0


def line_mask(n, positions, width):
    """A periodic Gaussian line profile along one axis at positions px, each
    centred on the boundary between two pixels (a line at 0 is the same line
    at n: the repeat's joint is one line, not a dark half beside a pale one)."""
    x = np.arange(n, dtype=np.float32) + 0.5
    d = np.full(n, 1e9, np.float32)
    for p in positions:
        dx = np.abs(x - p)
        dx = np.minimum(dx, n - dx)
        d = np.minimum(d, dx)
    return np.exp(-(d / width) ** 2).astype(np.float32)


def noise1d(n, size, rng):
    """Periodic smooth unit noise along one axis (n knots, eased between)."""
    k = rng.normal(size=n)
    x = np.arange(size, dtype=np.float32) * n / size
    i = np.floor(x).astype(int)
    f = x - i
    f = f * f * (3 - 2 * f)
    v = k[i % n] * (1 - f) + k[(i + 1) % n] * f
    return ((v - v.mean()) / (v.std() + 1e-6)).astype(np.float32)


def up_m(h, ppm_y=PPM_Y):
    """Metres up from the floor at each row of a wall (its last row is the floor)."""
    return ((h - 1 - np.arange(h, dtype=np.float32)) / ppm_y)[:, None]


def pores(lin):
    """Where a surface is darker than its neighbourhood (the pores, the
    pits, the recessed joints): 0..1, for the salt and the dirt to sit in."""
    L = T.lum(lin)
    return np.clip(1.25 - L / (ndimage.gaussian_filter(L, 3, mode="wrap") + 1e-4), 0.0, 1.0).astype(np.float32)


def tide_line(h, w, ppm_y, rng, height, wander=(0.2, 0.08, 0.02), fade=0.25, rim=0.012):
    """A tide mark across a wall at `height` metres (the line where rising
    damp dried): its height wanders over metres, decimetres and centimetres
    (`wander`); `below` is 1 well under it and fades to 0 at the line over
    `fade` metres, `line` a rim of `rim` metres about it."""
    slow = noise1d(4, w, rng)
    mid = noise1d(24, w, rng)
    fine = noise1d(160, w, rng)
    tide = height * (1.0 + wander[0] * slow + wander[1] * mid + wander[2] * fine)
    up = up_m(h, ppm_y)
    below = np.clip((tide[None, :] - up) / fade, 0.0, 1.0)
    line = np.exp(-((up - tide[None, :]) / rim) ** 2)
    return below.astype(np.float32), line.astype(np.float32)


def runs(h, w, ppm, rng, sources, length=(0.3, 1.4), width=(0.004, 0.012), alpha=(0.08, 0.22)):
    """Water that ran down a wall from each source (x, y px: a tie hole, a
    seam, the ceiling line): a darker point where it came out, a body that
    wanders a little and thins as it goes, fading out along its length."""
    segs, heads = [], []
    for x0, y0 in sources:
        n = int(rng.integers(6, 14))
        step = rng.uniform(*length) * ppm / n
        wpx = rng.uniform(*width) * ppm
        a = rng.uniform(*alpha)
        wander = rng.uniform(0.8, 2.2)
        x, y = float(x0), float(y0)
        drift = 0.0
        for k in range(n):
            drift = drift * 0.7 + rng.normal() * wander * step * 0.3
            nx = x + drift
            ny = y + step * rng.uniform(0.8, 1.2)
            segs.append((x, y, nx, ny, max(1.0, wpx * (1.0 - 0.7 * k / n) * rng.uniform(0.7, 1.3)), a * (1.0 - k / n) ** 1.2 * rng.uniform(0.8, 1.2)))
            x, y = nx, ny
        heads.append((float(x0), float(y0), rng.uniform(0.004, 0.008) * ppm, a))

    def draw(d, ox, oy):
        for x0, y0, r, a in heads:
            d.ellipse([x0 - r + ox, y0 - r + oy, x0 + r + ox, y0 + r + oy], fill=int(255 * a))
        for x, y, nx, ny, wp, a in segs:
            d.line([(x + ox, y + oy), (nx + ox, ny + oy)], fill=int(255 * a), width=int(round(wp)))

    return wrapped_mask(w, h, draw, blur=0.8)


def lobed_radius(rng, n=256, lobes=(2, 5), amp=(0.04, 0.14)):
    """The radius of a lobed outline by angle (1 at its mean): a few sine
    lobes of random phase and size, for a stain's or a flake's edge."""
    th = np.arange(n) * 2 * np.pi / n
    rad = np.ones(n, np.float32)
    for k in range(lobes[0], lobes[1] + 1):
        rad *= 1.0 + rng.uniform(*amp) / (k - 1) * np.sin(k * th + rng.uniform(0, 2 * np.pi))
    return rad


def _polar(h, w, cx, cy, rad):
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    dx = xx - cx
    dx -= w * np.round(dx / w)
    dy = yy - cy
    dy -= h * np.round(dy / h)
    rho = np.hypot(dx, dy)
    ang = np.arctan2(dy, dx) % (2 * np.pi)
    r_at = rad[(ang / (2 * np.pi) * len(rad)).astype(int) % len(rad)]
    return rho / (r_at + 1e-6)


def ring_stain(h, w, rng, cx, cy, r, lobes=(2, 6), amp=(0.08, 0.22), rim_w=0.11, rings=(1.0, 0.74, 0.52)):
    """A stain a drying pool left (the coffee ring): a lobed outline, its rim
    the darkest (where the last water dried: thicker where it lay longest,
    thin where it dried first), the middle paler and uneven, and an older rim
    or two inside it (each wetting a ring of its own, broken where it dried
    first). Returns (fill, rims): masks in 0..1."""
    q = _polar(h, w, cx, cy, lobed_radius(rng, 256, lobes, amp) * r)
    uneven = 0.55 + 0.45 * T.smooth_noise(32, w, rng)
    fill = (np.clip(1.0 - q, 0.0, 1.0) ** 0.7 * uneven).astype(np.float32)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    along = 0.5 + 0.5 * np.sin(np.arctan2(yy - cy, xx - cx) * rng.uniform(2, 5) + rng.uniform(0, 6.3))
    rims = (0.45 + 0.55 * along) * np.exp(-((q - 1.0) / rim_w) ** 2)
    for i, rr in enumerate(rings[1:]):
        broken = np.clip(along + rng.uniform(-0.3, 0.2), 0.0, 1.0)
        rims += (0.4 ** (i + 1)) * broken * np.exp(-((q - rr) / (rim_w * 0.7)) ** 2)
    return ndimage.gaussian_filter(fill, 1.0, mode="wrap"), ndimage.gaussian_filter(np.clip(rims, 0.0, 1.0), 1.0, mode="wrap").astype(np.float32)


def island(h, w, rng, cx, cy, r, lobes=(2, 4), amp=(0.12, 0.3), shift=(4, -3)):
    """A flake's outline: a lobed island, and its edge. Returns (inside,
    edge, shadow): `inside` 1 within it (soft over a pixel or two), `edge` a
    narrow rim about its outline (the crack: thicker where the paint is
    thicker, broken where a chip has gone), `shadow` the island turned over
    by `shift` px onto what is outside it (the lifted flap's shadow)."""
    rad = lobed_radius(rng, 512, lobes, amp) * lobed_radius(rng, 512, (6, 18), (0.01, 0.05))
    q = _polar(h, w, cx, cy, rad * r)
    inside = np.clip((1.0 - q) * r / 1.5, 0.0, 1.0).astype(np.float32)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    along = 0.5 + 0.5 * np.sin(np.arctan2(yy - cy, xx - cx) * rng.uniform(3, 7) + rng.uniform(0, 6.3))
    edge = (np.exp(-((q - 1.0) / 0.03) ** 2) * (0.35 + 0.65 * along)).astype(np.float32)
    moved = np.roll(np.roll(inside, shift[1], axis=0), shift[0], axis=1)
    shadow = moved * (1.0 - inside)
    return inside, edge, shadow


def flaked(lin, h, w, rng, cx, cy, r, under, soot=0.45, keep=0.45):
    """Paint or skin gone in an island: what is under it (`under`) shows with
    the wall's own grain and `keep` of its dirt (a flake is not a sticker),
    the crack round it broken and darker, a pale fringe of the broken edge
    outside it and the lifted flap's shadow on one side."""
    inside, edge, shadow = island(h, w, rng, cx, cy, r, amp=(0.15, 0.35))
    L = T.lum(lin)
    rel = np.clip(L / (ndimage.gaussian_filter(L, 6, mode="wrap") + 1e-4), 0.7, 1.3)
    chalky = grain(rng, h, w, 0.7, 0.07) * rel
    bare = T.to_lin(np.array(under, np.float32) / 255.0) * chalky[..., None]
    under_lin = lin * (1 - keep) + bare * keep
    lin = mix(lin, shadow * 0.16, SOOT)
    lin = lin * (1 - inside[..., None]) + under_lin * inside[..., None]
    lin = mix(lin, edge * soot, SOOT)
    lin = mix(lin, np.roll(edge, 2, axis=0) * (1 - inside) * 0.3, (226, 220, 204))
    return lin


def scuffs(h, w, rng, n, y_lo_m, y_hi_m, ppm_y=PPM_Y, length=(8, 52), alpha=(0.05, 0.14), width=(1.0, 3.0)):
    """Scuffs and knocks in a band of a wall (a chair back, a trolley, a
    shoulder): short strokes, darker, at random heights in it."""
    y_lo = (h - 1) - y_hi_m * ppm_y
    y_hi = (h - 1) - y_lo_m * ppm_y
    strokes = [(rng.uniform(0, w), rng.uniform(y_lo, y_hi), rng.uniform(*length), rng.uniform(-4, 4), rng.uniform(*alpha), rng.uniform(*width)) for _ in range(n)]

    def draw(d, ox, oy):
        for x, y, l, dy, a, wd in strokes:
            d.line([(x + ox, y + oy), (x + l + ox, y + dy + oy)], fill=int(255 * a), width=int(round(wd)))

    return wrapped_mask(w, h, draw, blur=0.45)


def cracks(h, w, rng, n, start, step=36, turns=12, width=1.6, alpha=0.5):
    """Hairline cracks: each a wandering line from `start(cx, cy, k)`."""
    lines = []
    for k in range(n):
        x, y = start(rng, k)
        pts = [(x, y)]
        for _ in range(turns):
            x += rng.uniform(-step, step) * 0.5
            y += rng.uniform(-step, step) * 0.5
            pts.append((x, y))
        lines.append(pts)

    def draw(d, ox, oy):
        for pts in lines:
            d.line([(x + ox, y + oy) for x, y in pts], fill=int(255 * alpha), width=int(width))

    return wrapped_mask(w, h, draw, blur=0.4)


# ------------------------------------------------------------------ walls ---

def wall_drywall(g, base):
    """Painted drywall (or a bulkhead's paint, no cove base): a painted plaster
    photograph, roller tooth, board seams, and a wall's wear in bands: the
    scuffs and knocks at 0.7-1.15 m; from the aged level a yellowing and dust
    at the foot, stains; from the dirty level a damp foot with its tide line,
    runs from the seams and mould; at the ruined level the paint has flaked
    off above the tide and along a seam, and the runs are long."""
    kind = "wall_drywall" if base else "wall_paint"
    rb = np.random.default_rng(410 if base else 411)
    rw = np.random.default_rng(1410 if base else 1460)
    rs = np.random.default_rng(2410 if base else 2460)  # the scuffs (their count grows: a stream of their own)
    h = w = ROOM
    gf = float(g)
    py = PPM_Y_DW
    lin = T.to_lin(room_photo("PaintedPlaster017", sigma=200, strength=0.6))
    lin *= grain(rb, h, w, 0.6, 0.022)[..., None]
    lin *= (1 + 0.025 * T.smooth_noise(8, w, rb))[..., None]
    # board seams every 4/3 m (three to the 4 m repeat)
    sx = line_mask(w, [0.0, w / 3.0, 2.0 * w / 3.0], 2.4)
    seam = np.broadcast_to(sx[None, :], (h, w)).astype(np.float32)
    lin *= (1 - 0.05 * seam)[..., None]
    up = up_m(h, py)
    # the cove base (10 cm), painted before the wear so the damp soils it too
    if base:
        bh = int(round(h * 0.1 / 5.0))
        lin[h - bh:] = T.to_lin(np.array([58, 57, 53], np.float32) / 255.0)[None, None, :] * grain(rb, bh, w, 0.6, 0.06)[..., None]
        lin[h - bh:h - bh + 2] *= 1.06
    # ---- the wear, in a fixed order: each level keeps the last one's marks
    # the scuffs at chair and shoulder height, more with the years
    lin = mix(lin, scuffs(h, w, rs, int(10 + gf * 10), 0.7, 1.15, ppm_y=py), SOOT)
    if g >= 1:
        # yellowed unevenly, a little more up high and toward one side
        yel = 0.03 * gf * (0.6 + 0.4 * T.smooth_noise(5, w, rw)) * (0.7 + 0.3 * up / 5.0)
        L = T.lum(lin)[..., None]
        lin = L + (lin - L) * (1 - yel[..., None]) + yel[..., None] * T.to_lin(np.array([1.0, 0.9, 0.7], np.float32)) * L
        # dust against the skirting: a faint band at the foot
        below, _ = tide_line(h, w, py, rw, 0.12, fade=0.12)
        lin = mix(lin, below * 0.06, DAMP)
        # the first stain: tea-coloured water, a rim and a paler middle
        f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0.15, 0.5) * h, rw.uniform(0.09, 0.16) * PPM)
        lin = mix(lin, f * 0.08, TAN)
        lin = mix(lin, r * 0.09, BROWN)
        # the dirt in the seams and along the skirting's top edge
        lin = mix(lin, seam * 0.05, GRIME)
        if base:
            lin = mix(lin, np.exp(-((up - 0.1) / 0.008) ** 2) * 0.25, GRIME)
    if g >= 2:
        # a dingy film uneven over the wall (soot and dust that settled)
        lin *= (1 - 0.09 * np.clip(T.smooth_noise(12, w, rw) + 0.3, 0, 1.5) / 1.3)[..., None]
        lin = film(lin, h, w, rw, g, 0.1)
        # a damp foot, splash and rising damp, with a ragged tide line
        below, line = tide_line(h, w, py, rw, 0.42, fade=0.3)
        lin = mix(lin, below * 0.2, DAMP)
        lin = mix(lin, line * 0.10, BROWN)
        # damp patches darker at the foot, unevenly
        damp = blob_mask(h, w, [(rw.uniform(0, w), h - rw.uniform(0, 0.25) * py, rw.uniform(40, 160), rw.uniform(15, 60), 0.0, 1.0) for _ in range(4)]) * np.clip(1 - up / 0.5, 0, 1)
        lin = mix(lin, damp * 0.12, DAMP)
        # more stains, the older ones darker; runs from the seams high up
        for k in range(3):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0.1, 0.8) * h, rw.uniform(0.1, 0.22) * PPM)
            lin = mix(lin, f * 0.1, TAN if k % 2 else BROWN)
            lin = mix(lin, r * 0.12, BROWN)
        lin = mix(lin, runs(h, w, py, rw, [(rw.choice([0.0, w / 3.0, 2.0 * w / 3.0]) + rw.normal(0, 14), rw.uniform(0.05, 0.25) * h) for _ in range(3)], alpha=(0.07, 0.13)), BROWN)
        # mould in the damp of the foot
        mould = blob_mask(h, w, [(rw.uniform(0, w), h - rw.uniform(0, 0.3) * py, rw.uniform(6, 18), rw.uniform(5, 14), rw.uniform(0, 3), 1.0) for _ in range(10)]) * np.clip(1 - up / 0.35, 0, 1)
        lin = mix(lin, mould * 0.35, MOULD)
        lin = mix(lin, seam * 0.08, GRIME)
    if g >= 3:
        # the tide higher, a salt bloom under it in the pores; paint flaked
        # off above the line and along a seam; long runs; heavy mould
        below, line = tide_line(h, w, py, rw, 0.7, wander=(0.25, 0.1, 0.02), fade=0.35)
        lin *= (1 - 0.14 * np.clip(T.smooth_noise(12, w, rw) + 0.3, 0, 1.5) / 1.3)[..., None]
        lin = film(lin, h, w, rw, g, 0.1)
        lin = mix(lin, below * 0.18, DAMP)
        lin = mix(lin, line * 0.16, BROWN)
        lin = mix(lin, below * (0.06 + 0.3 * pores(lin)) * 0.8, SALT)
        for k in range(3):
            cx = rw.choice([0.0, w / 3.0, 2.0 * w / 3.0]) + rw.normal(0, 8) if k == 0 else rw.uniform(0, w)
            cy = h - rw.uniform(0.5, 0.95) * py
            lin = flaked(lin, h, w, rw, cx, cy, rw.uniform(0.05, 0.12) * PPM, PLASTER, soot=0.45)
        lin = mix(lin, runs(h, w, py, rw, [(rw.choice([0.0, w / 3.0, 2.0 * w / 3.0]) + rw.normal(0, 14) if k % 2 else rw.uniform(0, w), rw.uniform(0.0, 0.12) * h) for k in range(5)], length=(0.6, 2.0), alpha=(0.08, 0.16)), BROWN)
        f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0.1, 0.6) * h, rw.uniform(0.2, 0.32) * PPM)
        lin = mix(lin, f * 0.14, BROWN)
        lin = mix(lin, r * 0.2, (60, 42, 18))
        lin = mix(lin, cracks(h, w, rw, 1, lambda r, k: (r.choice([0.0, w / 3.0, 2.0 * w / 3.0]) + r.normal(0, 1), r.uniform(0.1, 0.6) * h), step=60, turns=10, alpha=0.35), SOOT)
        mould = blob_mask(h, w, [(rw.uniform(0, w), h - rw.uniform(0, 0.5) * py, rw.uniform(8, 22), rw.uniform(6, 16), rw.uniform(0, 3), 1.0) for _ in range(16)]) * np.clip(1 - up / 0.55, 0, 1)
        lin = mix(lin, mould * 0.45, MOULD)
        lin = mix(lin, seam * 0.1, GRIME)
    # the cove base's face: kicks and rubs, lighter where shoes and trolleys
    # rubbed it, from the aged level (over its damp)
    if base and g >= 1:
        lin = mix(lin, scuffs(h, w, rs, int(6 * gf), 0.02, 0.08, ppm_y=py, length=(10, 60), alpha=(0.1, 0.3), width=(1.0, 3.0)) * (up < 0.1), (120, 118, 110))
    # the ceiling line's shadow at the head of the wall
    t = np.clip(1.0 - np.arange(60, dtype=np.float32) / 60.0, 0.0, 1.0)[:, None, None]
    lin[:60] *= 1.0 - 0.22 * t
    return T.to_srgb(match_mean(lin, target(kind, g), sat=0.9, warm=0.85))


def wall_concrete(g):
    """Poured concrete: a cast-concrete photograph under the form-panel seams
    on the 1.6 m grid, snap-tie holes on the 0.8 m grid. Its wear: dirt in
    the seams and the holes first, rust runs from the open ones, a damp foot
    with a tide line and a salt bloom in the pores, mineral stains with rims,
    a crack from a hole; at the ruined level the skin has spalled in two
    places and the rust runs are long."""
    rb = np.random.default_rng(810)
    rw = np.random.default_rng(1810)
    rs = np.random.default_rng(2810)  # the scuffs: a stream of their own
    h = w = ROOM
    gf = float(g)
    pc = PPM_C
    lin = T.to_lin(room_photo("Concrete028", sigma=200, strength=0.7))
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    dx = np.minimum(xx % (w / 2.0), w / 2.0 - xx % (w / 2.0))
    dy = np.minimum(yy % (h / 2.0), h / 2.0 - yy % (h / 2.0))
    d = np.minimum(dx, dy) + 1.6 * T.smooth_noise(64, w, rb)
    seam = (0.36 * np.exp(-(np.clip(d, 0, None) / 2.6) ** 2)).astype(np.float32)
    fin = (0.09 * np.exp(-((d - 7.0) / 2.4) ** 2)).astype(np.float32)
    lin *= (1 - seam + fin)[..., None]
    # snap-tie holes on the 0.8 m grid (4 x 4)
    step = w / 4.0
    holes = [((ix + 0.5) * step + rb.uniform(-3, 3), (iy + 0.5) * step + rb.uniform(-3, 3)) for iy in range(4) for ix in range(4)]
    hm = np.zeros((h, w), np.float32)
    for cx, cy in holes:
        dxh = xx - cx
        dxh -= w * np.round(dxh / w)
        dyh = yy - cy
        dyh -= h * np.round(dyh / h)
        r = np.sqrt(dxh * dxh + dyh * dyh)
        hm = np.maximum(hm, 0.78 * np.exp(-(r / 5.6) ** 2) + 0.12 * np.exp(-(r / 10.0) ** 2))
    lin = mix(lin, hm, (15, 14, 12))
    lin *= grain(rb, h, w, 0.5, 0.015)[..., None]
    lin *= (1 + 0.04 * T.smooth_noise(10, w, rb))[..., None]
    up = up_m(h, pc)
    open_holes = [holes[i] for i in rb.permutation(len(holes))[:6]]
    if g >= 1:
        # the seams and the holes dirty first; a short rust run from an open hole
        lin = mix(lin, seam * 0.5, GRIME)
        lin = mix(lin, fin * 0.3, (160, 156, 146))
        lin = mix(lin, runs(h, w, pc, rw, open_holes[:2], length=(0.08, 0.3), alpha=(0.2, 0.35)), RUST)
        below, _ = tide_line(h, w, pc, rw, 0.1, fade=0.1)
        lin = mix(lin, below * 0.07, DAMP)
        f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0.2, 0.9) * h, rw.uniform(0.1, 0.18) * pc)
        lin = mix(lin, f * 0.08, (170, 150, 100))
        lin = mix(lin, r * 0.1, BROWN)
    if g >= 2:
        below, line = tide_line(h, w, pc, rw, 0.45, fade=0.3)
        lin *= (1 - 0.1 * np.clip(T.smooth_noise(12, w, rw) + 0.3, 0, 1.5) / 1.3)[..., None]
        lin = film(lin, h, w, rw, g, 0.1)
        lin = mix(lin, below * 0.2, DAMP)
        lin = mix(lin, line * 0.14, BROWN)
        lin = mix(lin, below * 0.3 * pores(lin), SALT)
        lin = mix(lin, runs(h, w, pc, rw, open_holes[2:4], length=(0.2, 0.8), alpha=(0.22, 0.4)), RUST)
        for k in range(3):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0.1, 0.9) * h, rw.uniform(0.12, 0.24) * pc)
            lin = mix(lin, f * 0.1, TAN if k % 2 else (170, 150, 100))
            lin = mix(lin, r * 0.14, BROWN)
        lin = mix(lin, cracks(h, w, rw, 1, lambda r, k: open_holes[4], step=50, turns=14, alpha=0.4), SOOT)
        damp = blob_mask(h, w, [(rw.uniform(0, w), h - rw.uniform(0, 0.3) * pc, rw.uniform(50, 180), rw.uniform(20, 70), 0.0, 1.0) for _ in range(4)]) * np.clip(1 - up / 0.6, 0, 1)
        lin = mix(lin, damp * 0.1, DAMP)
        mould = blob_mask(h, w, [(rw.uniform(0, w), h - rw.uniform(0, 0.35) * pc, rw.uniform(6, 18), rw.uniform(5, 12), rw.uniform(0, 3), 1.0) for _ in range(8)]) * np.clip(1 - up / 0.4, 0, 1)
        lin = mix(lin, mould * 0.3, MOULD)
        lin = mix(lin, scuffs(h, w, rs, 6, 0.3, 0.9, ppm_y=pc, alpha=(0.06, 0.14)), SOOT)
    if g >= 3:
        below, line = tide_line(h, w, pc, rw, 0.75, wander=(0.25, 0.1, 0.02), fade=0.35)
        lin *= (1 - 0.14 * np.clip(T.smooth_noise(12, w, rw) + 0.3, 0, 1.5) / 1.3)[..., None]
        lin = film(lin, h, w, rw, g, 0.1)
        lin = mix(lin, below * 0.16, DAMP)
        lin = mix(lin, line * 0.18, BROWN)
        lin = mix(lin, below * 0.5 * pores(lin), SALT)
        lin = mix(lin, runs(h, w, pc, rw, open_holes[4:], length=(0.5, 1.6), alpha=(0.25, 0.45)), RUST)
        # the skin spalled: the aggregate under it, paler and rough, a dark rim
        for k in range(2):
            lin = flaked(lin, h, w, rw, rw.uniform(0, w), rw.uniform(0.1, 0.9) * h, rw.uniform(0.08, 0.18) * pc, GRAVEL, soot=0.55, keep=0.6)
        lin = mix(lin, cracks(h, w, rw, 1, lambda r, k: (rb.choice([0.0, w / 2.0]), rb.choice([0.0, h / 2.0])), step=70, turns=16, alpha=0.5), SOOT)
        for k in range(2):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0.1, 0.8) * h, rw.uniform(0.2, 0.3) * pc, rings=(1.0, 0.7, 0.45))
            lin = mix(lin, f * 0.12, (60, 56, 48))
            lin = mix(lin, r * 0.18, (40, 36, 30))
        mould = blob_mask(h, w, [(rw.uniform(0, w), h - rw.uniform(0, 0.6) * pc, rw.uniform(8, 22), rw.uniform(6, 16), rw.uniform(0, 3), 1.0) for _ in range(14)]) * np.clip(1 - up / 0.7, 0, 1)
        lin = mix(lin, mould * 0.4, MOULD)
        lin = mix(lin, seam * 0.25, SOOT)
    return T.to_srgb(match_mean(lin, target("wall_concrete", g), sat=0.95, warm=0.75))


def wall_brick(g):
    """Old brick (3.6 x 1.2 m a repeat: bricks 0.25 x 75 mm; not a zone's
    wall in the game, kept for the sets): the mortar dirties before the
    brick, soot falls unevenly on the faces, and salt blooms in patches."""
    rb = np.random.default_rng(930)
    rw = np.random.default_rng(1930)
    h, w = 512, 1024
    gf = float(g)
    lin = T.to_lin(room_photo("Bricks097", w, h, sigma=100, strength=0.8))
    # the mortar: lighter than the brick and grey (low saturation)
    # the mortar: grey against the brick's red (a low saturation in the HSV sense)
    mx = lin.max(-1)
    mortar = ndimage.gaussian_filter(((mx - lin.min(-1)) / (mx + 1e-4) < 0.45).astype(np.float32), 0.8, mode="wrap")
    mortar = ndimage.binary_opening(mortar > 0.4, iterations=1).astype(np.float32)
    mortar = ndimage.gaussian_filter(mortar, 0.6, mode="wrap").astype(np.float32)
    lin *= grain(rb, h, w, 0.5, 0.02)[..., None]
    soot = blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(60, 240), rw.uniform(30, 120), rw.uniform(0, 3.14), 1.0) for _ in range(14)])
    if g >= 1:
        lin = mix(lin, mortar * 0.35, GRIME)
        lin = mix(lin, soot * (0.05 + 0.12 * mortar) * 1.0, SOOT)
    if g >= 2:
        lin = mix(lin, mortar * 0.3, (40, 36, 30))
        lin = mix(lin, soot * (0.05 + 0.12 * mortar) * 2.0, SOOT)
        pale = [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(40, 140), rw.uniform(25, 80), rw.uniform(0, 3.14), 1.0) for _ in range(3)]
        lin = mix(lin, blob_mask(h, w, pale) * 0.5 * pores(lin), SALT)
    if g >= 3:
        lin = mix(lin, mortar * 0.45, (25, 22, 18))
        lin = mix(lin, soot * (0.05 + 0.12 * mortar) * 2.8, SOOT)
        pale = [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(40, 160), rw.uniform(25, 90), rw.uniform(0, 3.14), 1.0) for _ in range(5)]
        lin = mix(lin, blob_mask(h, w, pale) * 0.8 * pores(lin), SALT)
    return T.to_srgb(match_mean(lin, target("wall_brick", g), sat=1.0, warm=0.85))


_TILE_FACES = []


def tile_faces():
    """The 36 glazed tile faces of Tiles141 (6 x 6 a repeat), cut inside
    their grout, each its own light divided out, 128 px square."""
    if _TILE_FACES:
        return _TILE_FACES
    import build
    img = T.load(build.ambientcg("Tiles141", "Color"))
    hh, ww = img.shape[:2]
    L = T.lum(T.to_lin(img))
    pitch = ww / 6.0

    def phase(prof):
        bins = int(round(pitch))
        fold = np.zeros(bins, np.float64)
        for i, v in enumerate(prof):
            fold[int(((i % pitch) / pitch) * bins) % bins] += v
        return (int(np.argmin(ndimage.gaussian_filter1d(fold, 2.0))) + 0.5) / bins * pitch

    ox, oy = phase(L.mean(0)), phase(L.mean(1))
    for r in range(6):
        for c in range(6):
            x0 = int(round(ox + (c + 0.12) * pitch))
            x1 = int(round(ox + (c + 0.88) * pitch))
            y0 = int(round(oy + (r + 0.12) * pitch))
            y1 = int(round(oy + (r + 0.88) * pitch))
            xs = np.arange(x0, x1) % ww
            ys = np.arange(y0, y1) % hh
            f = np.clip(T.resize(img[np.ix_(ys, xs)], 128, 128), 0.0, 1.0)
            f = T.delight(f, 40, 0.5)
            # (the photograph's own rust specks would repeat on every tile
            # that took the face: the clean faces only)
            fl = T.to_lin(f)
            specks = ((fl.max(-1) - fl.min(-1)) / (fl.max(-1) + 1e-4) > 0.3).mean()
            if specks > 0.01:
                continue
            m = f.reshape(-1, 3).mean(0, keepdims=True)
            _TILE_FACES.append(m + (f - m) * 0.82)
    return _TILE_FACES


def room_tile(g, floor):
    """Glazed pool tile (8 x 8 a repeat: 15 cm squares on the walls, 50 cm on
    the floor): photographed tile faces laid a tile at a time, turned and
    toned, in a pale grout bed, with glaze bevels. Its wear: the grout
    dirties first and goes brown, then dark; limescale clouds some faces; at
    the ruined level a grout line is gone, one tile is cracked and (on the
    floor) one corner chipped."""
    rb = np.random.default_rng(1050 + (50 if floor else 0))
    rw = np.random.default_rng(2050 + (50 if floor else 0))
    h = w = ROOM
    n, cell = 8, ROOM // 8
    gh = 2 if floor else 3
    gf = float(g)
    faces = tile_faces()
    grout_c = (172, 178, 174) if floor else (178, 178, 168)
    lin = np.zeros((h, w, 3), np.float32) + T.to_lin(np.array(grout_c, np.float32) / 255.0)
    lin *= grain(rb, h, w, 1.0, 0.07)[..., None]
    lin *= (1 + 0.05 * T.smooth_noise(32, w, rb))[..., None]
    interior = cell - 2 * gh
    tones = np.ones((n, n), np.float32)
    for r in range(n):
        for c in range(n):
            f = faces[int(rb.integers(len(faces)))]
            f = np.rot90(f, int(rb.integers(4)))
            tone = rb.uniform(0.94, 1.05)
            tones[r, c] = tone
            cast = 1.0 + rb.uniform(-0.018, 0.018, 3).astype(np.float32)
            fl_srgb = T.to_srgb(np.clip(T.to_lin(f) * tone * cast, 0.0, 1.0))
            fl = T.to_lin(np.clip(T.resize(fl_srgb, interior, interior), 0.0, 1.0))
            y0, x0 = r * cell + gh, c * cell + gh
            lin[y0:y0 + interior, x0:x0 + interior] = fl
    yy, xx = np.mgrid[0:h, 0:w]
    mx = np.minimum(xx % cell, cell - 1 - xx % cell)
    my = np.minimum(yy % cell, cell - 1 - yy % cell)
    edge = np.minimum(mx - gh, my - gh).astype(np.float32)
    inside = (edge >= 0).astype(np.float32)
    bev = np.clip(1.0 - np.clip(edge, 0, None) / 3.0, 0, 1) * inside
    lin *= (1 - 0.10 * bev ** 1.5)[..., None]
    grout = (1.0 - inside).astype(np.float32)
    # where the dirt of the grout lies: under each tile's lower edge (water
    # runs down the face and hangs there), more in some runs of joint than others
    horiz = ((yy % cell) >= cell - gh - 1) | ((yy % cell) < gh + 1)
    # (a run of joint has the one tone down its whole length, on both sides of
    # the line - and the joint at the texture's edge is the same joint at
    # either side of it, or each repeat ended in a grout of two tones)
    runs = rw.random((n, n))
    joint_runs = runs[np.rint(yy / cell).astype(int) % n, np.rint(xx / cell).astype(int) % n]
    grout_dirt = (grout * (0.35 + 0.65 * joint_runs) * np.where(horiz, 1.0, 0.6)).astype(np.float32)
    if g >= 1:
        # the grout dirty: brown, unevenly; a few faces clouded with limescale
        lin = mix(lin, grout_dirt * (0.3 + 0.2 * T.smooth_noise(16, w, rw)), (120, 104, 74))
        lin = mix(lin, blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(60, 200), rw.uniform(50, 160), rw.uniform(0, 3.14), 1.0) for _ in range(3)]) * 0.07, TAN)
    if g >= 2:
        lin = film(lin, h, w, rw, g, 0.07)
        lin = mix(lin, grout_dirt * 0.5, (70, 60, 42))
        lin = mix(lin, grout * np.clip(T.smooth_noise(48, w, rw) - 0.3, 0, 1) * 0.6, (40, 34, 26))
        # limescale: a milky film on some faces, in their own shapes
        for k in range(5):
            r0, c0 = int(rw.integers(0, n)), int(rw.integers(0, n))
            tm = np.zeros((h, w), np.float32)
            tm[r0 * cell + gh:(r0 + 1) * cell - gh, c0 * cell + gh:(c0 + 1) * cell - gh] = 1.0
            cloud = np.clip(T.smooth_noise(48, w, rw) - 0.25, 0, 1) ** 1.3 * inside
            lin = mix(lin, tm * cloud * 0.6, (236, 236, 230))
        lin = mix(lin, blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(40, 160), rw.uniform(30, 120), rw.uniform(0, 3.14), 1.0) for _ in range(4)]) * 0.1, (90, 80, 50))
        # mould in the dirtiest grout
        lin = mix(lin, grout * np.clip(T.smooth_noise(24, w, rw) - 0.9, 0, 1) * 2.0, MOULD)
    if g >= 3:
        lin = mix(lin, grout_dirt * 0.6, (45, 38, 28))
        lin = mix(lin, grout * np.clip(T.smooth_noise(32, w, rw) - 0.2, 0, 1) * 0.8, (28, 24, 18))
        # a crack across one face, from a corner, branching
        r0, c0 = int(rw.integers(0, n)), int(rw.integers(0, n))
        x0, y0 = c0 * cell + gh + 6, r0 * cell + gh + 6
        lin = mix(lin, cracks(h, w, rw, 1, lambda r, k: (x0, y0), step=cell / 4, turns=5, width=1.3, alpha=0.6) * inside, (40, 36, 30))
        if floor:
            # a chipped corner: the biscuit under the glaze, a dark edge
            r1, c1 = int(rw.integers(0, n)), int(rw.integers(0, n))
            cx, cy = c1 * cell + gh, r1 * cell + gh
            s = int(cell * 0.22)
            yy2, xx2 = np.mgrid[0:h, 0:w]
            chip = ((xx2 >= cx) & (xx2 < cx + s) & (yy2 >= cy) & (yy2 < cy + s) & ((xx2 - cx) + (yy2 - cy) < s * 0.9)).astype(np.float32)
            lin = mix(lin, chip * 0.9, CHIP)
            rim = ndimage.binary_dilation(chip > 0.5, iterations=1).astype(np.float32) * (1 - chip)
            lin = mix(lin, rim * 0.5, (60, 52, 44))
        for k in range(3):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.1, 0.2) * PPM)
            lin = mix(lin, f * 0.1, (110, 96, 60))
            lin = mix(lin, r * 0.12, BROWN)
    lin *= grain(rw, h, w, 0.7, 0.012 + gf * 0.006)[..., None]
    name = "floor_tile" if floor else "wall_tile"
    return T.to_srgb(match_mean(lin, target(name, g), sat=0.9, warm=0.9))


# ----------------------------------------------------------------- floors ---

def floor_concrete(g):
    """Worn concrete floor (4 m a repeat, laid from the tile's edges): a
    concrete photograph under the power-trowel passes and arcs, the saw-cut
    control joint on the tile's edges. Its wear: dirt in the joint, rubber
    scuffs and faint stains; then oil stains with rims, hairline cracks from
    the joint, puddle rings; at the ruined level a spall shows its aggregate,
    a long branched crack, and the joint is dark with mould."""
    rb = np.random.default_rng(1170)
    rw = np.random.default_rng(2170)
    rs = np.random.default_rng(3170)  # the scuffs: a stream of their own
    h = w = ROOM
    gf = float(g)
    lin = T.to_lin(room_photo("Concrete042A", sigma=200, strength=0.7))
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    for _ in range(5):
        y = rb.uniform(0, h)
        bh = rb.uniform(90, 190)
        a = rb.uniform(0.02, 0.035) * (1 if rb.random() < 0.5 else -1)
        dy = yy - y
        dy -= h * np.round(dy / h)
        lin *= (1 + a * np.exp(-(dy / bh) ** 2))[..., None]
    arcs = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(40, 140), rb.uniform(0, 360), rb.uniform(40, 140)) for _ in range(40)]

    def draw_arcs(d, ox, oy):
        for x, y, r, a0, sweep in arcs:
            d.arc([x - r + ox, y - r + oy, x + r + ox, y + r + oy], start=int(a0), end=int(a0 + sweep), fill=255, width=2)

    am = wrapped_mask(w, h, draw_arcs, blur=0.8)
    lin *= (1 + 0.028 * am)[..., None]
    joint = np.maximum(line_mask(w, [0.0], 2.2)[None, :], line_mask(h, [0.0], 2.2)[:, None]).astype(np.float32)
    lin *= (1 - 0.45 * joint)[..., None]
    joint_wide = np.maximum(line_mask(w, [0.0], 7.0)[None, :], line_mask(h, [0.0], 7.0)[:, None]).astype(np.float32)
    lin *= grain(rb, h, w, 0.6, 0.015)[..., None]
    if g >= 1:
        # dirt in the joint, a pale grout fin beside it; rubber scuffs
        lin = mix(lin, joint_wide * 0.3, GRIME)
        lin = mix(lin, scuffs(h, w, rs, 8, 0.0, float(h), ppm_y=1.0, length=(20, 90), alpha=(0.05, 0.12), width=(2.0, 5.0)), (30, 28, 26))
        f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.08, 0.15) * PPM)
        lin = mix(lin, f * 0.08, (40, 36, 28))
    if g >= 2:
        lin = film(lin, h, w, rw, g, 0.1)
        lin = mix(lin, joint_wide * 0.3, (40, 34, 26))
        for k in range(3):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.12, 0.28) * PPM, rings=(1.0, 0.78, 0.6))
            lin = mix(lin, f * (0.14 if k % 2 else 0.08), (26, 24, 20) if k % 2 else (70, 60, 40))
            lin = mix(lin, r * 0.12, (20, 18, 14))
        lin = mix(lin, cracks(h, w, rw, 2, lambda r, k: (r.choice([0.0, w / 2.0]) + r.normal(0, 2), r.choice([0.0, h / 2.0]) + r.normal(0, 2)), step=40, turns=10, alpha=0.4), SOOT)
        lin = mix(lin, blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(60, 200), rw.uniform(50, 160), rw.uniform(0, 3.14), 1.0) for _ in range(5)]) * 0.08, DAMP)
    if g >= 3:
        lin = mix(lin, joint_wide * 0.4, (24, 20, 16))
        lin = flaked(lin, h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.1, 0.2) * PPM, GRAVEL, soot=0.5, keep=0.6)
        lin = mix(lin, cracks(h, w, rw, 1, lambda r, k: (r.choice([0.0, w / 2.0]), r.choice([0.0, h / 2.0])), step=80, turns=18, width=1.8, alpha=0.55), SOOT)
        for k in range(3):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.2, 0.4) * PPM, rings=(1.0, 0.7, 0.45))
            lin = mix(lin, f * 0.12, (26, 24, 20))
            lin = mix(lin, r * 0.18, (16, 14, 10))
        lin = mix(lin, blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(80, 260), rw.uniform(60, 200), rw.uniform(0, 3.14), 1.0) for _ in range(5)]) * 0.1, DAMP)
        lin = mix(lin, joint_wide * np.clip(T.smooth_noise(24, w, rw) - 0.5, 0, 1) * 0.8, MOULD)
    return T.to_srgb(match_mean(lin, target("floor_concrete", g), sat=0.9, warm=0.8))


def floor_office(g):
    """Commercial carpet tiles (0.5 m squares laid quarter-turn, 8 x 8 a
    repeat): patches of the photographed pile turned a quarter for each tile,
    toned alternately, the seams pressed down. Its wear: the pile crushed and
    laid by traffic in broad patches that take the light differently (lighter
    one way, darker the other), the seams dark with filtered dust; then soil
    driven in, ring stains where drops dried, a dark lane; at the ruined level
    a patch worn through to the backing and a burn."""
    rb = np.random.default_rng(1290)
    rw = np.random.default_rng(2290)
    h = w = ROOM
    gf = float(g)
    src = T.to_lin(room_photo("Carpet012", sigma=200, strength=0.6))
    # (the photograph's loops at 4 mm a pixel are finer than a carpet's own
    # sheen at arm's length: soften the worst of the aliasing, keep the pile)
    src = ndimage.gaussian_filter(src, (0.45, 0.45, 0), mode="wrap")
    n, cell = 8, ROOM // 8
    lin = np.zeros((h, w, 3), np.float32)
    for r in range(n):
        for c in range(n):
            ox = int(rb.integers(0, w))
            oy = int(rb.integers(0, h))
            ys = (np.arange(cell) + oy) % h
            xs = (np.arange(cell) + ox) % w
            k = int(rb.integers(4))
            patch = np.rot90(src[np.ix_(ys, xs)], k)
            ramp = np.linspace(-1.0, 1.0, cell, dtype=np.float32)
            sheen = (ramp[None, :] if k % 2 == 0 else ramp[:, None]) * 0.025
            kt = (1.04 if (r + c) % 2 else 0.96) + rb.uniform(-0.025, 0.025)
            lin[r * cell:(r + 1) * cell, c * cell:(c + 1) * cell] = patch * kt * (1.0 + sheen)[..., None]
    yy, xx = np.mgrid[0:h, 0:w]
    # (the seam's centre on the boundary between two pixels: the texture's
    # first column and its last sit alike against it, or the repeat showed a
    # dark line on one side only)
    mx = np.minimum((xx + 0.5) % cell, cell - (xx + 0.5) % cell)
    my = np.minimum((yy + 0.5) % cell, cell - (yy + 0.5) % cell)
    df = np.minimum(mx, my).astype(np.float32)
    lin *= (1 - 0.34 * np.exp(-(df / 1.5) ** 2))[..., None]
    lin *= grain(rb, h, w, 0.5, 0.028)[..., None]
    seam = np.exp(-(df / 1.5) ** 2).astype(np.float32)
    if g >= 1:
        # the pile laid by traffic: broad soft patches lighter and darker
        # (pile reversal), a little soil driven in, the seams dark with dust
        for k in range(3):
            cx, cy = rw.uniform(0, w), rw.uniform(0, h)
            rx, ry, rot = rw.uniform(120, 320), rw.uniform(60, 180), rw.uniform(0, 3.14)
            m = blob_mask(h, w, [(cx, cy, rx, ry, rot, 1.0, 1.0)])
            lin *= (1 + rw.choice([-1, 1]) * 0.07 * m)[..., None]
        lin = mix(lin, blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(100, 300), rw.uniform(80, 200), rw.uniform(0, 3.14), 1.0) for _ in range(2)]) * 0.06, (40, 34, 22))
        lin = mix(lin, seam * 0.12, (40, 36, 30))
    if g >= 2:
        lin = film(lin, h, w, rw, g, 0.12)
        for k in range(4):
            cx, cy = rw.uniform(0, w), rw.uniform(0, h)
            rx, ry, rot = rw.uniform(100, 320), rw.uniform(60, 200), rw.uniform(0, 3.14)
            m = blob_mask(h, w, [(cx, cy, rx, ry, rot, 1.0, 1.0)])
            lin *= (1 + rw.choice([-1, 1]) * 0.09 * m)[..., None]
        # a lane of traffic: a broad dark band of soil and crushed pile, irregular
        lane_y = rw.uniform(0, h)
        dy = yy - lane_y - 60 * T.smooth_noise(3, w, rw)
        dy -= h * np.round(dy / h)
        lane = np.exp(-(dy / rw.uniform(120, 220)) ** 2) * (0.6 + 0.4 * T.smooth_noise(6, w, rw))
        lin = mix(lin, lane * 0.14, (36, 30, 20))
        # ring stains where drops dried; soil in the seams
        for k in range(3):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.08, 0.2) * PPM)
            lin = mix(lin, f * 0.12, (80, 56, 30))
            lin = mix(lin, r * 0.2, (50, 34, 16))
        lin = mix(lin, seam * 0.25, (34, 30, 24))
        lin = mix(lin, blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(80, 260), rw.uniform(60, 200), rw.uniform(0, 3.14), 1.0) for _ in range(4)]) * 0.1, (30, 26, 18))
    if g >= 3:
        for k in range(4):
            cx, cy = rw.uniform(0, w), rw.uniform(0, h)
            rx, ry, rot = rw.uniform(100, 320), rw.uniform(60, 200), rw.uniform(0, 3.14)
            m = blob_mask(h, w, [(cx, cy, rx, ry, rot, 1.0, 1.0)])
            lin *= (1 + rw.choice([-1, 1]) * 0.1 * m)[..., None]
        lane_y = rw.uniform(0, h)
        dy = yy - lane_y - 60 * T.smooth_noise(3, w, rw)
        dy -= h * np.round(dy / h)
        lane = np.exp(-(dy / rw.uniform(150, 260)) ** 2) * (0.6 + 0.4 * T.smooth_noise(6, w, rw))
        lin = mix(lin, lane * 0.18, (32, 26, 16))
        # worn through to the backing: a dark irregular patch with a pale fringe of frayed pile
        inside, edge, _ = island(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.1, 0.18) * PPM, amp=(0.2, 0.4))
        back = T.to_lin(np.array(BACKING, np.float32) / 255.0) * grain(rw, h, w, 1.0, 0.12)[..., None]
        lin = lin * (1 - inside[..., None]) + back * inside[..., None]
        lin = mix(lin, edge * 0.4, (24, 20, 14))
        lin = mix(lin, np.roll(edge, 3, axis=0) * (1 - inside) * 0.3, (130, 118, 96))
        # a burn: a black spot, a brown halo
        bx, by = rw.uniform(0, w), rw.uniform(0, h)
        ddx, ddy = xx - bx, yy - by
        ddx -= w * np.round(ddx / w)
        ddy -= h * np.round(ddy / h)
        rr = np.hypot(ddx, ddy)
        lin = mix(lin, np.exp(-(rr / 9.0) ** 2), (12, 10, 8))
        lin = mix(lin, np.exp(-((rr - 16) / 7.0) ** 2) * 0.5, (70, 50, 24))
        for k in range(3):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.12, 0.26) * PPM, rings=(1.0, 0.7, 0.45))
            lin = mix(lin, f * 0.14, (60, 42, 22))
            lin = mix(lin, r * 0.22, (40, 26, 12))
        lin = mix(lin, seam * 0.35, (26, 22, 18))
    return T.to_srgb(match_mean(lin, target("floor_office", g), sat=1.0, warm=0.9))


# --------------------------------------------------------------- ceilings ---

def ceil_slab(g):
    """Board-formed concrete slab: an old concrete photograph under the
    plywood form sheets' seams (1.33 m across, 2.4 m down). Its wear: dirt in
    the seams, a stain of a leak with its rim; then more stains, each with
    older rims inside, mould round one, cracks from a seam; at the ruined
    level the skin has fallen in a patch, a stain has many rims and a dark
    drip point, and the seams are dark with soot."""
    rb = np.random.default_rng(1410)
    rw = np.random.default_rng(2410)
    h = w = ROOM
    gf = float(g)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    lin = T.to_lin(room_photo("Concrete036", sigma=140, strength=0.8))
    sx = line_mask(w, [0.0, w / 3.0, 2.0 * w / 3.0], 1.4)
    sy = line_mask(h, [0.0, h * 0.6], 1.4)
    sm = np.maximum(sx[None, :], sy[:, None]).astype(np.float32)
    lin *= (1 - 0.26 * sm)[..., None]
    dark = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(80, 320), rb.uniform(60, 240), rb.uniform(0, 3.14), 1.0) for _ in range(24)]
    lin = mix(lin, blob_mask(h, w, dark) * 0.08, (0, 0, 0))
    lin *= grain(rb, h, w, 0.8, 0.02)[..., None]
    if g >= 1:
        lin = mix(lin, sm * 0.25, GRIME)
        f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.12, 0.22) * PPM)
        lin = mix(lin, f * 0.12, TAN)
        lin = mix(lin, r * 0.16, BROWN)
    if g >= 2:
        lin = film(lin, h, w, rw, g, 0.1)
        lin = mix(lin, sm * 0.15, SOOT)
        for k in range(2):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.16, 0.3) * PPM, rings=(1.0, 0.72, 0.5))
            lin = mix(lin, f * 0.14, TAN if k else (120, 90, 44))
            lin = mix(lin, r * 0.2, BROWN)
        mould = blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(6, 18), rw.uniform(5, 14), rw.uniform(0, 3), 1.0) for _ in range(12)]) * np.clip(T.smooth_noise(12, w, rw) + 0.2, 0, 1)
        lin = mix(lin, mould * 0.4, MOULD)
        lin = mix(lin, cracks(h, w, rw, 1, lambda r, k: (r.choice([0.0, w / 3.0, 2.0 * w / 3.0]), r.uniform(0, h)), step=60, turns=10, alpha=0.35), SOOT)
    if g >= 3:
        lin = mix(lin, sm * 0.3, SOOT)
        for k in range(3):
            cx, cy = rw.uniform(0, w), rw.uniform(0, h)
            f, r = ring_stain(h, w, rw, cx, cy, rw.uniform(0.2, 0.36) * PPM, rings=(1.0, 0.82, 0.66, 0.5), rim_w=0.04)
            lin = mix(lin, f * 0.16, (110, 80, 36))
            lin = mix(lin, r * 0.26, (70, 48, 18))
            # the drip point: dark, where the water came through
            ddx, ddy = xx - cx, yy - cy
            ddx -= w * np.round(ddx / w)
            ddy -= h * np.round(ddy / h)
            lin = mix(lin, np.exp(-(np.hypot(ddx, ddy) / 5.0) ** 2) * 0.6, (40, 28, 12))
        # the skin fallen: the aggregate under it
        lin = flaked(lin, h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.08, 0.16) * PPM, GRAVEL, soot=0.6, keep=0.6)
        mould = blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(8, 22), rw.uniform(6, 16), rw.uniform(0, 3), 1.0) for _ in range(18)]) * np.clip(T.smooth_noise(12, w, rw) + 0.3, 0, 1)
        lin = mix(lin, mould * 0.5, MOULD)
    return T.to_srgb(match_mean(lin, target("ceil_slab", g), sat=0.9, warm=0.8))


def ceil_plaster(g):
    """Smooth plaster ceiling: a painted plaster photograph turned on its
    side. Its wear: a yellowing uneven across it, the stain of a leak with
    its rim and older rims inside; then more stains, mould in one, a crack
    along one axis; at the ruined level the paint has flaked off a patch
    (the plaster chalky under it), a stain has many rims and a drip point."""
    rb = np.random.default_rng(1530)
    rw = np.random.default_rng(2530)
    h = w = ROOM
    gf = float(g)
    img = np.rot90(room_photo("PaintedPlaster017", sigma=200, strength=0.6), 1)
    lin = T.to_lin(np.ascontiguousarray(img))
    lin *= (1 + 0.02 * T.smooth_noise(8, w, rb))[..., None]
    dark = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(120, 400), rb.uniform(90, 300), rb.uniform(0, 3.14), 1.0) for _ in range(18)]
    lin = mix(lin, blob_mask(h, w, dark) * 0.03, (0, 0, 0))
    lin *= grain(rb, h, w, 0.6, 0.015)[..., None]
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    if g >= 1:
        yel = 0.04 * gf * (0.5 + 0.5 * T.smooth_noise(4, w, rw))
        L = T.lum(lin)[..., None]
        lin = L + (lin - L) * (1 - yel[..., None]) + yel[..., None] * T.to_lin(np.array([1.0, 0.9, 0.7], np.float32)) * L
        f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.15, 0.25) * PPM)
        lin = mix(lin, f * 0.12, (196, 164, 96))
        lin = mix(lin, r * 0.16, (150, 110, 48))
    if g >= 2:
        lin = film(lin, h, w, rw, g, 0.05)
        for k in range(2):
            f, r = ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.2, 0.34) * PPM, rings=(1.0, 0.72, 0.5))
            lin = mix(lin, f * 0.14, TAN)
            lin = mix(lin, r * 0.22, BROWN)
        mould = blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(6, 16), rw.uniform(5, 12), rw.uniform(0, 3), 1.0) for _ in range(10)]) * np.clip(T.smooth_noise(10, w, rw) + 0.3, 0, 1)
        lin = mix(lin, mould * 0.4, MOULD)
        # a crack along the plaster's joint: straight, with a branch
        y0 = rw.uniform(0, h)
        lin = mix(lin, np.exp(-((yy - y0 - 3 * T.smooth_noise(40, w, rw)) / 1.2) ** 2) * 0.4, (70, 62, 50))
        lin = mix(lin, cracks(h, w, rw, 1, lambda r, k: (r.uniform(0, w), y0), step=30, turns=6, width=1.2, alpha=0.3), (70, 62, 50))
    if g >= 3:
        for k in range(2):
            cx, cy = rw.uniform(0, w), rw.uniform(0, h)
            f, r = ring_stain(h, w, rw, cx, cy, rw.uniform(0.24, 0.4) * PPM, rings=(1.0, 0.8, 0.62, 0.46), rim_w=0.04)
            lin = mix(lin, f * 0.18, (150, 110, 48))
            lin = mix(lin, r * 0.28, (104, 70, 26))
            ddx, ddy = xx - cx, yy - cy
            ddx -= w * np.round(ddx / w)
            ddy -= h * np.round(ddy / h)
            lin = mix(lin, np.exp(-(np.hypot(ddx, ddy) / 5.0) ** 2) * 0.6, (50, 34, 14))
        lin = flaked(lin, h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(0.1, 0.2) * PPM, PLASTER, soot=0.45)
        mould = blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(8, 20), rw.uniform(6, 14), rw.uniform(0, 3), 1.0) for _ in range(16)]) * np.clip(T.smooth_noise(10, w, rw) + 0.4, 0, 1)
        lin = mix(lin, mould * 0.5, MOULD)
    return T.to_srgb(match_mean(lin, target("ceil_plaster", g), sat=0.9, warm=0.85))


def room_textures():
    out = {}
    for g in range(4):
        out[f"wall_drywall_{g}"] = (lambda g=g: wall_drywall(g, True))
        out[f"wall_paint_{g}"] = (lambda g=g: wall_drywall(g, False))
        out[f"wall_concrete_{g}"] = (lambda g=g: wall_concrete(g))
        out[f"wall_brick_{g}"] = (lambda g=g: wall_brick(g))
        out[f"wall_tile_{g}"] = (lambda g=g: room_tile(g, False))
        out[f"floor_concrete_{g}"] = (lambda g=g: floor_concrete(g))
        out[f"floor_office_{g}"] = (lambda g=g: floor_office(g))
        out[f"floor_tile_{g}"] = (lambda g=g: room_tile(g, True))
        out[f"ceil_slab_{g}"] = (lambda g=g: ceil_slab(g))
        out[f"ceil_plaster_{g}"] = (lambda g=g: ceil_plaster(g))
    return out


def film(lin, h, w, rng, g, amp=0.07):
    """The grime of years over a surface from the dirty level: broad soft
    dark patches (soot and dust that settled unevenly), the same ones at the
    dirty and ruined levels, heavier when ruined."""
    if g < 2:
        return lin
    return mix(lin, blobs_fixed(h, w, rng, 6, size=(120, 360), size2=(90, 260), amp=(0.6, 1.0)) * (amp * (g - 1)), (40, 32, 20))


def blobs_fixed(h, w, rng, n, size=(14, 104), size2=(10, 60), amp=(0.03, 0.15), take=None):
    """`n` soft blobs from a fixed sequence, the first `take` of them used (so
    a dirtier level holds the cleaner one's stains where they were)."""
    b = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(*size), rng.uniform(*size2), rng.uniform(0, 3.14), rng.uniform(*amp)) for _ in range(n)]
    return blob_mask(h, w, b if take is None else b[:take])

"""The facility's runs: a plant's galvanised duct face and its cable tray's
expanded-metal floor (`world::plant_runs`), and the Electrical Station's grey
enamel boxes (`world::station_runs`); `FACILITY_RUN_TEXTURES` names each.

A recipe module: `from build import *` brings the engine's helpers (the
photographs, the grading, the wear, the saving), and `TEXTURES.update` at the
end registers the family. A new family is a new module here, never a line in
build.py (`docs/plan/CONCURRENCY.md`, C6).
"""
from build import *  # noqa: F401,F403
from build import _cut_photo, _grey_mask, _soft_ellipses  # noqa: F401

# --------------------------------------------------------- facility runs ---
# The facility's runs (world::plant_runs, world::station_runs): in a bare
# Habitable Zone hall the galvanised duct's face and the cable tray's
# expanded-metal floor, and the Electrical Station's grey enamel boxes. Each
# is an ambientCG material (CC0) under the old canvas's marks in its own
# shapes, graded to the old canvas's mean colour so every run keeps its
# light. Clamp.

PLANT_GALV_TARGET = (120.68, 122.36, 118.75)
PLANT_GALV_RUST_TARGET = (120.56, 122.03, 118.32)
PLANT_MESH_TARGET = (123.25, 125.19, 121.16)
STATION_ENAMEL_TARGET = (98.67, 101.91, 96.85)
STATION_ENAMEL_WORN_TARGET = (98.69, 101.33, 95.98)


def _tiled_photo(asset, w, h, tile, sigma=110.0, contrast=1.0, seed=8100):
    """An ambientCG colour photograph, its slow light divided out, resized to
    a seamless tile square (periodic padding keeps its seams seamless) and
    laid across w x h in tiles of it, each a toroidal shift and (from the
    second) a quarter turn, so the pattern lands at the scale the place gives
    it and no repeat is plain."""
    img = T.delight(T.load(ambientcg(asset, "Color")), sigma, 1.0)
    pad = 0.03125
    hh, ww = img.shape[:2]
    py, px = int(hh * pad), int(ww * pad)
    p = np.concatenate([img[:, -px:], img, img[:, :px]], 1)
    p = np.concatenate([p[-py:], p, p[:py]], 0)
    m = max(1, int(tile * pad))
    big = T.resize(p, tile + 2 * m, tile + 2 * m)
    t0 = np.clip(big[m:-m, m:-m], 0.0, 1.0)
    rng = np.random.default_rng(seed)
    out = np.zeros((h, w, 3), np.float32)
    for k in range(w // tile):
        t = np.rot90(t0, (k % 4) if k else 0).copy()
        t = np.roll(t, (int(rng.integers(0, tile)), int(rng.integers(0, tile))), axis=(0, 1))
        out[:, k * tile:(k + 1) * tile] = t
    if contrast != 1.0:
        mm = out.reshape(-1, 3).mean(0)
        out = np.clip(mm + (out - mm) * contrast, 0.0, 1.0)
    return out


def _rect_mask(w, h, rects, alpha, blur=0.4):
    """A grey mask of axis-aligned rects (x0, y0, x1, y1), each at alpha, blurred."""
    return _grey_mask(w, h, lambda d, ox, oy: [d.rectangle([r[0] + ox, r[1] + oy, r[2] + ox, r[3] + oy], fill=int(255 * alpha)) for r in rects], blur=blur)


def _galv_base():
    """A duct's galvanised face in linear light: Metal037's zinc spangle at a
    256 px tile (its crystals 2-3 cm on the duct's 2.39 m face), under the old
    painter's dull clouds, white rust streaks across the face and the darker
    slip joints (u at 0 and 1) and corners."""
    Wd, Hd = 1024, 256
    rng = np.random.default_rng(8101)
    img = _tiled_photo("Metal037", Wd, Hd, 256, sigma=110.0, contrast=1.05)
    lin = match_mean(T.to_lin(img), PLANT_GALV_TARGET, sat=0.5, warm=1.0)
    # dulled in broad clouds
    dark, light = [], []
    for _ in range(40):
        x, y = rng.uniform(0, Wd), rng.uniform(0, Hd)
        r = 30.0 + rng.uniform(0, 120.0)
        if rng.uniform() < 0.5:
            dark.append((x, y, r, r * 0.8, 0.0, 0.16))
        else:
            light.append((x, y, r, r * 0.8, 0.0, 0.08))
    lin = mix(lin, _soft_ellipses(Hd, Wd, dark), (58, 60, 58))
    lin = mix(lin, _soft_ellipses(Hd, Wd, light), (170, 170, 164))
    # white rust in runs across the face
    streaks = [(rng.uniform(0, Wd), rng.uniform(0, Hd), rng.uniform(1.5, 4.5), rng.uniform(10.0, 60.0)) for _ in range(30)]
    lin = mix(lin, _rect_mask(Wd, Hd, [(x, y, x + ww, y + hh) for x, y, ww, hh in streaks], 0.18, blur=0.5), (196, 196, 188))
    # the joints and the corners darker
    xx = (np.arange(Wd, dtype=np.float32) / Wd)[None, :] * np.ones((Hd, 1), np.float32)
    yy = (np.arange(Hd, dtype=np.float32) / Hd)[:, None] * np.ones((1, Wd), np.float32)
    left = np.clip((0.035 - xx) / 0.035, 0.0, 1.0) * 0.55
    right = np.clip((xx - 0.965) / 0.035, 0.0, 1.0) * 0.55
    lin = mix(lin, np.maximum(left, right), (40, 40, 36))
    corner = np.where((yy < 0.05) | (yy > 0.95), 0.25, 0.0).astype(np.float32)
    lin = mix(lin, corner, (44, 44, 40))
    return lin


def plant_galv():
    """A duct's galvanised face in a hall left empty (world::plant_runs): the
    zinc's spangle under clouds, white rust streaks and the darker slip joints
    and corners, graded to the old canvas's mean (120.7, 122.4, 118.8). Clamp."""
    lin = match_mean(_galv_base(), PLANT_GALV_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def plant_galv_rust():
    """The duct's face in a hall gone to decay: the same face with rust come
    through at the joints' laps and corners (chips along the joints and
    corners) and stains running from the joints across it, graded to
    (120.6, 122.0, 118.3). Clamp."""
    Wd, Hd = 1024, 256
    rng = np.random.default_rng(8102)
    lin = _galv_base()
    cols = [(98, 62, 38, 0.9), (74, 48, 32, 0.9), (84, 56, 36, 0.7)]
    chips = [[], [], []]
    for _ in range(260):
        x = rng.uniform(0.0, Wd * 0.04) if rng.uniform() < 0.5 else Wd - rng.uniform(0.0, Wd * 0.04)
        u = rng.uniform()
        if u < 0.6:
            y = rng.uniform(0, Hd)
        elif u < 0.8:
            y = rng.uniform(0, Hd * 0.06)
        else:
            y = Hd - rng.uniform(0, Hd * 0.06)
        dd = 1.0 + rng.uniform(0.0, 3.0)
        hh = dd * (0.6 + rng.uniform())
        ci = min(2, int(rng.uniform() * 4.0))
        chips[ci].append((x, y, x + dd, y + hh))
    for ci, (r, g, b, a) in enumerate(cols):
        lin = mix(lin, _rect_mask(Wd, Hd, chips[ci], a), (r, g, b))
    # stains run from the joints across the faces
    runmask = np.zeros((Hd, Wd), np.float32)
    xs = np.arange(Wd, dtype=np.float32)[None, :]
    for _ in range(14):
        left = rng.uniform() < 0.5
        x = Wd * 0.03 if left else Wd * 0.97
        y = int(rng.uniform(0, Hd - 1))
        ln = Wd * (0.02 + rng.uniform(0.0, 0.08))
        th = max(1, int(round(1.0 + rng.uniform(0.0, 2.0))))
        dirv = 1.0 if left else -1.0
        x0, x1 = (x, min(Wd, x + ln)) if left else (max(0.0, x - ln), x)
        xi0, xi1 = max(0, int(np.floor(x0))), min(Wd, int(np.ceil(x1)))
        if xi1 <= xi0:
            continue
        seg = xs[:, xi0:xi1]
        a = 0.45 * np.clip(1.0 - (seg - x) * dirv / ln, 0.0, 1.0)
        rows = slice(y, min(Hd, y + th))
        runmask[rows, xi0:xi1] = np.maximum(runmask[rows, xi0:xi1], a)
    lin = mix(lin, ndimage.gaussian_filter(runmask, 0.4), (84, 56, 36))
    lin = match_mean(lin, PLANT_GALV_RUST_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def plant_mesh():
    """The cable tray's expanded-metal strand surface (world::plant_runs):
    Metal039's scratched zinc on a strip, graded to the old strands' mean
    (123.3, 125.2, 121.2); the engine cuts the diamonds out of it and marks
    its dust and rust (photo::plant_mesh_tex). Clamp."""
    Wd, Hd = 1024, 256
    img = _cut_photo("Metal039", Wd, Hd, crop=(0.3, 0.55, 0.0, 1.0), sigma=110.0)
    lin = match_mean(T.to_lin(img), PLANT_MESH_TARGET, sat=0.35, warm=1.0)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def _enamel_base():
    """A box's grey enamel in linear light: Metal031's smooth grey steel with
    faint scratches graded to the old canvas's grey-green, under the old
    painter's mottling, dust settled toward the top (v = 0) and the darker
    edges."""
    Wd, Hd = 256, 256
    rng = np.random.default_rng(8201)
    img = _cut_photo("Metal031", Wd, Hd, sigma=90.0, contrast=0.8)
    lin = match_mean(T.to_lin(img), STATION_ENAMEL_TARGET, sat=0.22, warm=1.0)
    dark, light = [], []
    for _ in range(60):
        x, y = rng.uniform(0, Wd), rng.uniform(0, Hd)
        r = 10.0 + rng.uniform(0, 40.0)
        if rng.uniform() < 0.5:
            dark.append((x, y, r, r, 0.0, 0.12))
        else:
            light.append((x, y, r, r, 0.0, 0.08))
    lin = mix(lin, _soft_ellipses(Hd, Wd, dark), (60, 62, 58))
    lin = mix(lin, _soft_ellipses(Hd, Wd, light), (140, 142, 136))
    yy = (np.arange(Hd, dtype=np.float32) / Hd)[:, None] * np.ones((1, Wd), np.float32)
    lin = mix(lin, (0.22 * np.clip((0.35 - yy) / 0.35, 0.0, 1.0)).astype(np.float32), (120, 114, 100))
    edges = [(0, 0, Wd, 6), (0, Hd - 6, Wd, Hd), (0, 0, 6, Hd), (Wd - 6, 0, Wd, Hd)]
    lin = mix(lin, _rect_mask(Wd, Hd, edges, 0.25, blur=1.2), (40, 40, 36))
    return lin


def station_enamel():
    """A grey enamel box in a station left empty (world::station_runs): smooth
    steel with faint scratches under the old painter's mottling, dust toward
    the top and darker edges, graded to (98.7, 101.9, 96.9). Clamp."""
    lin = match_mean(_enamel_base(), STATION_ENAMEL_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def station_enamel_worn():
    """A box in a station gone to decay: the same enamel with the coat chipped
    at the edges and corners to primer and rust, and runs of rust down from
    the chips at the top, graded to (98.7, 101.3, 96.0). Clamp."""
    Wd = Hd = 256
    rng = np.random.default_rng(8202)
    lin = _enamel_base()
    cols = [(96, 60, 36, 0.9), (70, 46, 30, 0.9), (120, 98, 80, 0.8)]
    chips = [[], [], []]
    for _ in range(140):
        edge = int(rng.uniform() * 4.0) % 4
        t = rng.uniform()
        dd = rng.uniform() * rng.uniform() * 14.0
        x, y = [(t * Wd, dd), (t * Wd, Hd - dd), (dd, t * Hd), (Wd - dd, t * Hd)][edge]
        s = 1.0 + rng.uniform(0.0, 4.0)
        hh = s * (0.5 + rng.uniform())
        ci = int(rng.uniform() * 3.0) % 3
        chips[ci].append((x - s / 2.0, y - s / 2.0, x + s / 2.0, y + hh / 2.0))
    for ci, (r, g, b, a) in enumerate(cols):
        lin = mix(lin, _rect_mask(Wd, Hd, chips[ci], a), (r, g, b))
    # a few runs of rust down from the chips at the top
    runmask = np.zeros((Hd, Wd), np.float32)
    ys = np.arange(Hd, dtype=np.float32)[:, None]
    for _ in range(7):
        x = int(rng.uniform(0, Wd - 1))
        ln = Hd * (0.08 + rng.uniform(0.0, 0.3))
        ww = max(1, int(round(1.0 + rng.uniform(0.0, 2.0))))
        a = 0.45 * np.clip(1.0 - (ys - 4.0) / ln, 0.0, 1.0)
        runmask[:, x:min(Wd, x + ww)] = np.maximum(runmask[:, x:min(Wd, x + ww)], a)
    lin = mix(lin, runmask, (92, 58, 34))
    lin = match_mean(lin, STATION_ENAMEL_WORN_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


FACILITY_RUN_TEXTURES = {
    "plant_galv": plant_galv,
    "plant_galv_rust": plant_galv_rust,
    "plant_mesh": plant_mesh,
    "station_enamel": station_enamel,
    "station_enamel_worn": station_enamel_worn,
}
TEXTURES.update(FACILITY_RUN_TEXTURES)

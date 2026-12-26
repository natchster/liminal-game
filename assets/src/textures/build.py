"""Build the Building's photographed surfaces, and the details laid over the
rooms' (crates/game/assets/textures/), from the CC0 photographs listed in
sources.json.

    python3 assets/src/textures/build.py [--write] [--only NAME,...]

Downloads the photographs into target/texture-sources/ (once; each is checked
against its SHA-1), builds every texture into target/textures/ with a 3x3
tiled preview beside it, and compares each with the committed file. With
--write it replaces the committed files (then `cargo xtask assets textures
--write` refreshes their fingerprints in MANIFEST.json; that command also runs
this script). Needs Pillow, NumPy and SciPy (`pip install pillow numpy scipy`).

Every texture is seamless both ways and graded to the mean colour of the
canvas-drawn surface it replaced, so the floors keep their light. The game
reads them as sRGB (no colour profile is written).
"""
import hashlib
import json
import os
import re
import sys
import urllib.parse
import urllib.request
import zipfile

import numpy as np
from scipy import ndimage

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import texlib as T  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
CACHE = os.path.join(ROOT, "target", "texture-sources")
BUILD = os.path.join(ROOT, "target", "textures")
DEST = os.path.join(ROOT, "crates", "game", "assets", "textures")
UA = {"User-Agent": "OpenCarole-texture-build/1.0 (assets/src/textures/build.py)"}
SOURCES = json.load(open(os.path.join(HERE, "sources.json")))
QUALITY = 90


def sha1(path):
    return hashlib.sha1(open(path, "rb").read()).hexdigest()


def fetch(url, path):
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=300) as r, open(path + ".part", "wb") as f:
        f.write(r.read())
    os.replace(path + ".part", path)


def commons(key):
    s = SOURCES["commons"][key]
    path = os.path.join(CACHE, key + ".jpg")
    if not os.path.exists(path) or sha1(path) != s["sha1"]:
        print("fetching", s["title"])
        fetch(s["url"], path)
    if sha1(path) != s["sha1"]:
        raise SystemExit(f"{key}: SHA-1 {sha1(path)} is not the one Commons published ({s['sha1']})")
    return path


def panelka(name):
    """A file of the Panelka pack (the zip is fetched from itch.io the way its
    download button does: the page's CSRF token, then the file's URL)."""
    p = SOURCES["panelka"]
    out = os.path.join(CACHE, "panelka", name)
    if os.path.exists(out) and sha1(out) == p["files"][name]:
        return out
    z = os.path.join(CACHE, "PanelkaPack.zip")
    if not os.path.exists(z) or sha1(z) != p["zip_sha1"]:
        print("fetching PanelkaPack.zip (173 MB) from itch.io")
        import http.cookiejar
        jar = http.cookiejar.CookieJar()
        op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(jar))
        op.addheaders = [("User-Agent", "Mozilla/5.0")]
        page = op.open("https://kureca.itch.io/panelka-pack", timeout=60).read().decode("utf-8", "replace")
        tok = re.search(r'name="csrf_token" value="([^"]+)"', page).group(1)
        upload = re.search(r'data-upload_id="(\d+)"', page).group(1)
        body = urllib.parse.urlencode({"csrf_token": tok}).encode()
        r = op.open(f"https://kureca.itch.io/panelka-pack/file/{upload}?source=view_game&as_props=1&after_download_lightbox=true", body, timeout=60)
        fetch(json.load(r)["url"], z)
        if sha1(z) != p["zip_sha1"]:
            raise SystemExit(f"PanelkaPack.zip: SHA-1 {sha1(z)}, not {p['zip_sha1']}: the pack has changed; check its files")
    with zipfile.ZipFile(z, metadata_encoding="cp866") as zf:
        os.makedirs(os.path.dirname(out), exist_ok=True)
        open(out, "wb").write(zf.read(name))
    if sha1(out) != p["files"][name]:
        raise SystemExit(f"{name}: SHA-1 {sha1(out)}, not {p['files'][name]}")
    return out


def ambientcg(asset, part):
    """A map (`Color`, `Displacement`, ...) of an ambientCG material: its 2K JPEG
    zip, fetched once and checked by its SHA-1, and the map in it by its own."""
    a = SOURCES["ambientcg"]["assets"][asset]
    name = f"{asset}_2K-JPG_{part}.jpg"
    out = os.path.join(CACHE, "ambientcg", name)
    if os.path.exists(out) and sha1(out) == a["files"][name]:
        return out
    os.makedirs(os.path.dirname(out), exist_ok=True)
    z = os.path.join(CACHE, "ambientcg", asset + "_2K-JPG.zip")
    if not os.path.exists(z) or sha1(z) != a["zip_sha1"]:
        print("fetching", asset, "from ambientCG")
        fetch(f"https://ambientcg.com/get?file={asset}_2K-JPG.zip", z)
        if sha1(z) != a["zip_sha1"]:
            raise SystemExit(f"{asset}: zip SHA-1 {sha1(z)}, not {a['zip_sha1']}: the material has changed; check it")
    with zipfile.ZipFile(z) as zf:
        open(out, "wb").write(zf.read(name))
    if sha1(out) != a["files"][name]:
        raise SystemExit(f"{name}: SHA-1 {sha1(out)}, not {a['files'][name]}")
    return out


def polyhaven(asset, part):
    """A map (`diff`, `disp`) of a Poly Haven texture: its 2K JPEG, fetched once
    and checked by its SHA-1."""
    a = SOURCES["polyhaven"]["assets"][asset]
    name = f"{asset}_{part}_2k.jpg"
    out = os.path.join(CACHE, "polyhaven", name)
    if not os.path.exists(out) or sha1(out) != a["files"][name]:
        os.makedirs(os.path.dirname(out), exist_ok=True)
        print("fetching", name, "from Poly Haven")
        fetch(f"https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/{asset}/{name}", out)
    if sha1(out) != a["files"][name]:
        raise SystemExit(f"{name}: SHA-1 {sha1(out)}, not {a['files'][name]}")
    return out


def polyhaven_hdri(asset):
    """A Poly Haven panorama as Poly Haven tonemapped it (the 8K JPEG beside
    each HDRI), fetched once and checked by its SHA-1."""
    a = SOURCES["polyhaven_hdris"]["assets"][asset]
    name = f"{asset}.jpg"
    out = os.path.join(CACHE, "polyhaven", "hdri_" + name)
    if not os.path.exists(out) or sha1(out) != a["sha1"]:
        os.makedirs(os.path.dirname(out), exist_ok=True)
        print("fetching", name, "(tonemapped panorama) from Poly Haven")
        fetch(f"https://dl.polyhaven.org/file/ph-assets/HDRIs/extra/Tonemapped%20JPG/{name}", out)
    if sha1(out) != a["sha1"]:
        raise SystemExit(f"{name}: SHA-1 {sha1(out)}, not {a['sha1']}")
    return out


# ---------------------------------------------------------------- details ---
# The rooms keep their painted surfaces (palettes, grime, wallpaper motifs:
# visuals/textures.rs); over them the game lays a photographed detail in
# world space (engine ArchDetail): a grey map, mean 0.5, the fine relief and
# shading of the real material, a repeat every few tens of centimetres.

DETAIL = 1024


def detail(asset, relief=0.65, sigma=0.02, spread=0.17, maps=None, even=0.0, quilt=0):
    """The detail of an ambientCG material: its height (Displacement) and the
    shading of its colour, each without what changes over more than `sigma`
    of a repeat (the light across the photograph, its large stains: the
    game paints those), mixed `relief` of height, scaled to `spread` about
    0.5. Seamless, as ambientCG's materials are."""
    from PIL import Image
    def grey(path):
        a = np.asarray(Image.open(path).convert("RGB").resize((DETAIL, DETAIL), Image.LANCZOS), dtype=np.float32) / 255.0
        return T.lum(T.to_lin(a))
    def high(x):
        x = x - ndimage.gaussian_filter(x, sigma * DETAIL, mode="wrap")
        return x / (x.std() + 1e-6)
    height, colour = maps or (ambientcg(asset, "Displacement"), ambientcg(asset, "Color"))
    h = relief * high(grey(height)) + (1 - relief) * high(grey(colour))
    if even:
        # the same strength everywhere (a patch rougher than the rest, or a
        # streak, repeats where the tiles meet): divided by its own local
        # contrast over `even` of a repeat
        h = h / np.sqrt(ndimage.gaussian_filter(h * h, even * DETAIL, mode="wrap") + 0.05)
    if quilt:
        # laid again from patches of itself (`quilt` px), so what stands out
        # in the photograph (a streak, a cluster of pits) is scattered, not
        # repeated on a grid where the repeats meet
        g = np.repeat(h[..., None], 3, -1).astype(np.float32)
        h = T.quilt([g], DETAIL, DETAIL, quilt, quilt // 4, np.random.default_rng(len(asset) * 7919), tries=160, tol=0.5)[..., 0]
    h = np.clip(0.5 + spread * h / (h.std() + 1e-6), 0, 1)
    return np.repeat(h[..., None], 3, -1)


def paper():
    """Woodchip wallpaper: wood chips pressed into paper, about 3 mm each
    (0.5 m a repeat in the game). (Its peeling and mouldy kin repeated their
    marks every half metre; the walls' own grime and moss are painted.)"""
    return detail("Wallpaper001A")


def carpet():
    """Beige carpet's loops and pile (1.7 m a repeat, as photographed)."""
    return detail("Carpet016", relief=0.7, sigma=0.03)


def plaster():
    """Plaster laid by hand and painted: its trowel marks and pores (3.2 m a
    repeat, as photographed), for the drywall and painted walls and the
    plaster ceilings."""
    return detail("plastered_wall_04", relief=0.6, sigma=0.03, spread=0.13, even=0.06, quilt=160, maps=(polyhaven("plastered_wall_04", "disp"), polyhaven("plastered_wall_04", "diff")))


def concrete():
    """Concrete: its pores and pits (1.23 m a repeat), for the concrete walls
    and slab ceilings (their form seams and tie holes are painted)."""
    return detail("rough_concrete", relief=0.55, sigma=0.04, even=0.06, quilt=128, maps=(polyhaven("rough_concrete", "disp"), polyhaven("rough_concrete", "diff")))


def shotcrete_grain():
    """Sprayed concrete's grain: its sand and aggregate standing out of the
    cement, and its pits (about 1 m a repeat, as photographed), the detail of
    the Utility Halls' lining (ambientCG Concrete037)."""
    return detail("Concrete037", relief=0.7, sigma=0.04, even=0.06, quilt=128)


def concrete_floor():
    """A worn concrete floor: its trowelled skin, pits and scuffs (3 m a
    repeat), for the concrete floors."""
    return detail("concrete_floor_worn_001", relief=0.6, sigma=0.04, even=0.06, quilt=160, maps=(polyhaven("concrete_floor_worn_001", "disp"), polyhaven("concrete_floor_worn_001", "diff")))


def acoustic():
    """An acoustic ceiling tile's face: mineral fibre with dark fissures, from
    the faces of three tiles in a Soviet dropped ceiling of the 1980s,
    quilted seamless (a tile, about 0.6 m, a repeat in the game). The
    fissures are pits: dark, and low."""
    src = T.load(commons("ussr_ceiling"))
    pool = []
    for x0, y0, x1, y1 in ((1720, 290, 2020, 480), (1060, 305, 1370, 470), (420, 570, 780, 740)):
        c = src[y0:y1, x0:x1]
        g = T.lum(T.to_lin(c))
        g = g - ndimage.gaussian_filter(g, 12)
        g = g / (g.std() + 1e-6)
        # (the patches are ~300 px of a 0.6 m tile: brought to the texture's scale)
        g = ndimage.zoom(g, 1024 / 0.6 * 0.6 / 330 * 1.0, order=3)
        pool.append(np.repeat(g[..., None], 3, -1).astype(np.float32))
    tex = T.quilt(pool, DETAIL, DETAIL, 128, 32, np.random.default_rng(1980), tries=160, tol=0.5)[..., 0]
    tex = tex - ndimage.gaussian_filter(tex, 0.03 * DETAIL, mode="wrap")
    tex = np.clip(0.5 + 0.17 * tex / (tex.std() + 1e-6), 0, 1)
    return np.repeat(tex[..., None], 3, -1)


# ------------------------------------------------------------------ panel ---

def unwindow(cell, win, pad=(9, 8, 9, 18)):
    """A panel (512 x 384, its window's outer frame at `win`) with its window
    taken out: the opening filled with the panel's own concrete, each half
    mirrored in from the pier beside it (so its edge runs on into the pier),
    the two halves feathered into each other at the middle, and the bands at
    its head and sill mirrored down and up from the concrete over and under
    it. The windows are the game's own now (world::facade): a window shut by
    a door is a whole panel, not a picture of a window."""
    # (past the frame's outer edge, the sealant round it and the drip under
    # its sill: left, top, right, bottom, px)
    x0, y0, x1, y1 = win[0] - pad[0], win[1] - pad[1], win[2] + pad[2], win[3] + pad[3]
    out = cell.copy()
    xs = np.arange(x0, x1)
    left = np.clip(2 * x0 - xs - 1, 0, cell.shape[1] - 1)
    right = np.clip(2 * x1 - xs - 1, 0, cell.shape[1] - 1)
    rows = slice(y0, y1)
    a, b = cell[rows][:, left], cell[rows][:, right]
    # the two halves meet along their least-different line, in a band
    # across the middle (a straight join showed as a streak down it)
    band = slice((x1 - x0) // 2 - 40, (x1 - x0) // 2 + 40)
    t = np.zeros(a.shape[:2] + (1,), np.float32)
    t[:, band] = T.seam_mask(a[:, band], b[:, band], feather=2.0)
    t[:, band.stop:] = 1.0
    fill = a * (1 - t) + b * t
    ys = np.arange(y0, y1)
    up = np.clip(2 * y0 - ys - 1, 0, cell.shape[0] - 1)
    down = np.clip(2 * y1 - ys - 1, 0, cell.shape[0] - 1)
    wt = np.exp(-(ys - y0) / 9.0)[:, None, None]
    wb = np.exp(-(y1 - 1 - ys) / 9.0)[:, None, None]
    over = cell[up][:, x0:x1]
    under = cell[down][:, x0:x1]
    k = np.clip(1.0 - wt - wb, 0.0, 1.0)
    out[rows, x0:x1] = (fill * k + over * wt + under * wb) / (k + wt + wb)
    return out


def grade_as(img, ref, target_srgb, sat=1.0, warm=0.0):
    """`img` graded by the very transform `grade` gives `ref` (the same scale
    and white balance): what is alike in the two comes out alike."""
    t = to = T.to_lin(np.array(target_srgb, dtype=np.float32) / 255.0)
    del to

    def desat(x):
        lin = T.to_lin(x)
        L = T.lum(lin)[..., None]
        return L + (lin - L) * sat

    r, i = desat(ref), desat(img)
    m = r.reshape(-1, 3).mean(0)
    tint = 1 + ((t / t.mean()) / (m / m.mean()) - 1) * warm
    k = T.lum(t[None, None, :])[0, 0] / T.lum(r * tint).mean()
    return T.to_srgb(i * tint * k)


def panel():
    """The Well's facade: twelve precast panels a tile wide and a storey high
    (4 m x 3 m each, 16 m x 9 m a repeat), from five panels photographed on
    post-Soviet blocks (some turned over left for right). Each photograph is
    resampled piecewise so its window's frame lands on the same 1.7 m x
    1.5 m in the middle of the panel and its joints on the panel's edges, and
    the window is taken out (`unwindow`): the game cuts the opening there and
    stands a window in it. Graded as the facade with its windows was (their
    glass darkened), so the concrete keeps its tone."""
    # per photograph: the panel's edges, the window's outer frame, the glass's darkening
    P = {
        1: ((2, 2, 510, 525), (128, 95, 378, 360), 0.3),
        2: ((2, 2, 510, 547), (122, 100, 380, 388), 0.85),
        4: ((2, 2, 492, 500), (122, 82, 362, 355), 0.8),
        5: ((2, 2, 473, 494), (126, 78, 351, 328), 0.85),
        6: ((2, 2, 481, 492), (126, 83, 361, 335), 0.75),
    }
    SW, SH = 512, 384
    WIN = (147, 96, 365, 288)

    def one(n, mirror, bare):
        img = T.load(panelka(f"Panelka/Panels/Panel{n}.png"))
        (px0, py0, px1, py1), (wx0, wy0, wx1, wy1), glass = P[n]
        g = np.ones(img.shape[:2], np.float32)
        ix, iy = int((wx1 - wx0) * 0.09), int((wy1 - wy0) * 0.09)
        g[wy0 + iy:wy1 - iy, wx0 + ix:wx1 - ix] = glass
        img = T.to_srgb(T.to_lin(img) * ndimage.gaussian_filter(g, 1.2)[..., None])
        out = T.piecewise(img, [px0, wx0, wx1, px1], [0, WIN[0], WIN[2], SW], [py0, wy0, wy1, py1], [0, WIN[1], WIN[3], SH], SW, SH)
        if bare:
            out = unwindow(out, WIN)
        return out[:, ::-1] if mirror else out

    layout = [[(1, 0), (5, 0), (2, 0), (6, 0)], [(4, 0), (6, 1), (1, 1), (5, 1)], [(2, 1), (4, 1), (5, 0), (1, 0)]]
    atlas = lambda bare: np.concatenate([np.concatenate([one(n, m, bare) for n, m in r], 1) for r in layout], 0)  # noqa: E731
    return grade_as(atlas(True), atlas(False), (100, 98, 91), sat=0.8, warm=0.35)


# ----------------------------------------------------------------- ashlar ---

def ashlar():
    """The Stair Halls' wall: the rock-faced granite of Tverskaya Street 11,
    Moscow (1949), rectified, cut into its blocks along their joints, and laid
    again in running bond: 8 courses of 0.75 m, 8 m x 6 m a repeat, every
    block a photographed one, with a recess at every joint."""
    img = T.load(commons("moscow_rustication"))
    # two joints (the course lines four courses apart) at two places along the wall
    quad = [(2550, 410), (3450, 270), (3450, 1880), (2550, 1795)]
    Hm = T.homography([(0, 0), (1100, 0), (1100, 1520), (0, 1520)], quad)
    stretch = 1.2  # the blocks' true length for their height

    def rect(x0, y0, x1, y1):
        w, h = int((x1 - x0) * stretch), int(y1 - y0)
        ys, xs = np.mgrid[0:h, 0:w].astype(np.float64)
        p = Hm @ np.stack([(xs / stretch + x0).ravel(), (ys + y0).ravel(), np.ones(xs.size)])
        return T.sample(img, (p[0] / p[2]).reshape(h, w), (p[1] / p[2]).reshape(h, w))

    # the rectified wall's courses and the unshadowed, unhidden blocks in them
    # (rectified px, from (-700, -400) of the rectangle above)
    OX, OY = -700, -400
    courses = {1: (40, 427), 2: (427, 802), 3: (802, 1170), 4: (1170, 1545), 5: (1545, 1922), 6: (1922, 2300)}
    blocks = [(1, 420, 1070), (1, 1070, 1440), (2, 830, 1300), (2, 1300, 1800), (3, 985, 1335), (3, 1335, 1800),
              (4, 760, 1210), (4, 1210, 1800), (5, 960, 1330), (5, 1330, 1740), (6, 700, 1150), (6, 1150, 1690)]

    def refine(c, x):
        """The darkest column (the joint) within 30 px of x in course c."""
        a, b = courses[c]
        s = rect(OX + x - 40, OY + a + (b - a) * 0.15, OX + x + 40, OY + a + (b - a) * 0.85)
        prof = ndimage.gaussian_filter1d(T.lum(T.to_lin(s)).mean(0), 3)
        m = int(10 * stretch)
        return x - 40 + (int(np.argmin(prof[m:-m])) + m) / stretch

    lib = []
    for c, x0, x1 in blocks:
        a, b = courses[c]
        lib.append(rect(OX + (refine(c, x0) if x0 > 450 else x0), OY + a, OX + (refine(c, x1) if x1 < 1750 else x1), OY + b))
    # even the light from block to block halfway (the wall turns away from the sun)
    means = [T.lum(T.to_lin(b)).mean() for b in lib]
    lib = [T.to_srgb(T.to_lin(b) * (np.mean(means) / m) ** 0.5) for b, m in zip(lib, means)]

    PPM, ch, W, NC = 256, 192, 2048, 8
    scale = ch / 376.0
    rng = np.random.default_rng(1953)
    rows, prev, used = [], [], [0] * len(lib)
    for _ in range(NC):
        best = None
        for _attempt in range(3000):
            seq, total = [], 0.0
            while total < W * 0.93:
                w8 = np.array([1.0 / (1 + used[j] + 3 * seq.count(j)) ** 2 for j in range(len(lib))])
                i = int(rng.choice(len(lib), p=w8 / w8.sum()))
                if seq and i == seq[-1]:
                    continue
                seq.append(i)
                total += lib[i].shape[1] * scale
            f = W / total
            if not 0.88 < f < 1.12:
                continue
            off = int(rng.integers(W))
            joints, x = [], 0.0
            for i in seq:
                joints.append((x + off) % W)
                x += lib[i].shape[1] * scale * f
            # running bond: no joint within 0.2 m of one in the course below
            gap = min([min(abs(j - p), W - abs(j - p)) for j in joints for p in prev] or [W])
            if gap > 0.2 * PPM and (best is None or abs(f - 1) < abs(best[1] - 1)):
                best = (seq, f, off, joints)
        seq, f, off, prev = best
        for i in seq:
            used[i] += 1
        widths = [int(round(lib[i].shape[1] * scale * f)) for i in seq]
        widths[-1] += W - sum(widths)
        row = np.concatenate([T.resize(lib[i], w, ch) for i, w in zip(seq, widths)], 1)
        # a dark recess at every joint hides where two photographed blocks meet
        cuts = np.cumsum([0] + widths[:-1])
        xs = np.arange(W)[None, :]
        d = np.min([np.minimum(np.abs(xs - c), W - np.abs(xs - c)) for c in cuts], axis=0)
        ys = np.arange(ch)[:, None]
        dd = np.minimum(np.broadcast_to(d, (ch, W)), np.broadcast_to(np.minimum(ys, ch - 1 - ys), (ch, W))).astype(np.float32)
        row = T.to_srgb(T.to_lin(row) * (1 - 0.6 * np.exp(-(dd / 3.0) ** 2))[..., None])
        rows.append(np.roll(row, off, axis=1))
    return T.grade(np.concatenate(rows, 0), (101, 96, 87), sat=0.6, warm=0.25)


# --------------------------------------------------------------- concrete ---

def poured():
    """Poured concrete (the Well's parapets, the Works' walls and housings): a
    whitewashed Soviet precast fence, its lime flaking off the grey; the four
    fields between its ribs quilted into 4 m x 4 m, with slow stains over metres."""
    img = T.load(panelka("Panelka/Fences/FenceConcrete3diffuse.png"))
    k = 256.0 / (img.shape[1] / 4.0)  # the fence is 4 m long
    small = T.resize(img, int(img.shape[1] * k), int(img.shape[0] * k))
    fields = [(180, 72, 947, 1440), (947, 72, 1774, 1440), (1774, 72, 2589, 1440), (2589, 72, 3428, 1050)]
    pool = []
    for x0, y0, x1, y1 in fields:
        m = 60
        pool.append(T.delight(small[int((y0 + m) * k):int((y1 - m) * k), int((x0 + m) * k):int((x1 - m) * k)], 90, 0.6))
    tex = T.quilt(pool, 1024, 1024, 150, 36, np.random.default_rng(1961), tries=200, tol=0.6)
    tex = T.to_srgb(T.to_lin(tex) * (1 + 0.07 * T.smooth_noise(16, 1024, np.random.default_rng(7)))[..., None])
    return T.grade(tex, (122, 118, 109), sat=0.5, warm=0.6)


def formwork():
    """The Works' walls and housings: bare grey concrete cast against steel
    forms (the four fields of a Soviet precast fence, its pores and rust
    drips, quilted into 4 m x 4 m), with the forms' own marks laid over it:
    panels 2 m x 1.33 m, each pour a little its own tone, their seams a dark
    line with a fin of grout, and tie holes 0.5 m in from each panel's edges,
    most plugged with mortar, some open and bleeding rust."""
    img = T.load(panelka("Panelka/Fences/FenceConcrete2diffuse.png"))
    k = 256.0 / (img.shape[1] / 4.0)  # the fence is 4 m long
    small = T.resize(img, int(img.shape[1] * k), int(img.shape[0] * k))
    fields = [(165, 70, 862, 1225), (920, 70, 1598, 1225), (1665, 70, 2352, 1225), (2417, 70, 3132, 1225)]
    pool = []
    for x0, y0, x1, y1 in fields:
        m = 40
        pool.append(T.delight(small[int((y0 + m) * k):int((y1 - m) * k), int((x0 + m) * k):int((x1 - m) * k)], 90, 0.6))
    rng = np.random.default_rng(1966)
    S = 1024
    tex = T.quilt(pool, S, S, 110, 28, rng, tries=200, tol=0.5)
    lin = T.to_lin(tex)
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32)
    PW, PH = S // 2, S // 3
    # each form panel a pour of its own
    panel = (yy // PH).clip(0, 2).astype(int) * 2 + (xx // PW).astype(int)
    lin *= np.array([rng.uniform(0.93, 1.07) for _ in range(6)], np.float32)[panel][..., None]
    lin *= (1 + 0.06 * T.smooth_noise(16, S, rng))[..., None]
    # the seams: a dark line, a light fin of grout beside it
    rough = T.smooth_noise(32, S, rng)
    dx = np.minimum(xx % PW, PW - xx % PW)
    dy = np.minimum(yy % PH, PH - yy % PH)
    d = np.minimum(dx, dy) + 0.8 * rough
    lin *= (1 - 0.45 * np.exp(-(np.clip(d, 0, None) / 1.3) ** 2) + 0.12 * np.exp(-((d - 3.5) / 1.2) ** 2))[..., None]
    # the tie holes
    for py in range(3):
        for px in range(2):
            for ty in (0.25, 0.75):
                for tx in (0.25, 0.75):
                    cx, cy = (px + tx) * PW + rng.uniform(-3, 3), (py + ty) * PH + rng.uniform(-3, 3)
                    r = np.hypot(xx - cx, yy - cy)
                    if rng.random() < 0.5:  # plugged: a ring of paler mortar, a dimple
                        lin *= (1 + 0.25 * np.exp(-((r - 6) / 2.0) ** 2) - 0.4 * np.exp(-(r / 3.0) ** 2))[..., None]
                    else:  # open, and the rust runs down from it
                        lin *= (1 - 0.9 * np.exp(-(r / 4.6) ** 4))[..., None]
                        run = rng.uniform(25, 90)
                        streak = np.exp(-((xx - cx) / 2.2) ** 2) * np.clip((yy - cy) / 4, 0, 1) * np.exp(-np.clip(yy - cy, 0, None) / run)
                        lin = lin * (1 - 0.35 * streak[..., None]) + streak[..., None] * 0.35 * np.array([0.09, 0.045, 0.02], np.float32)
    return T.grade(T.to_srgb(lin), (122, 118, 109), sat=0.5, warm=0.6)


def deck():
    """The Well's decks: a cracked, patched concrete yard photographed among
    post-Soviet blocks (8 m a repeat), its cloned top band cut off and wrapped
    again along our own seams."""
    img = T.load(panelka("Panelka/Concrete1diffuse.png"))
    img = T.periodic(img[150:150 + 1178, 0:1178], 90)
    return T.grade(T.delight(img, 200, 0.5), (112, 109, 101), sat=0.35, warm=0.7)


def factory():
    """The Works' floors: a factory slab, quilted from the less cracked parts of
    the same photographed yard concrete (at its own 147 px/m), with saw-cut
    control joints on the 4 m grid and a few old oil stains (8 m a repeat).
    (Cast-iron hex plates were tried first; a blind review preferred plain
    concrete on every view: on walks, stairs and gantries they read as a
    repeated decorative tile.)"""
    img = T.load(panelka("Panelka/Concrete1diffuse.png"))[150:150 + 1178, 0:1178]
    img = T.delight(img, 200, 0.5)
    # the cracks: much darker than the concrete round them, and long
    L = T.lum(T.to_lin(img))
    dark = (L / ndimage.gaussian_filter(L, 12)) < 0.6
    lab, n = ndimage.label(dark)
    sizes = ndimage.sum(dark, lab, range(1, n + 1))
    crack = ndimage.binary_dilation(np.isin(lab, np.flatnonzero(sizes >= 60) + 1), iterations=5)
    pool = []
    for y in range(0, img.shape[0] - 160, 80):
        for x in range(0, img.shape[1] - 160, 80):
            if crack[y:y + 160, x:x + 160].mean() < 0.04:  # hairline cracks, no craters
                pool.append(img[y:y + 160, x:x + 160])
    rng = np.random.default_rng(1974)
    S = 1176
    tex = T.quilt(pool, S, S, 100, 25, rng, tries=200, tol=0.5)
    lin = T.to_lin(tex)
    # old oil stains: soft, irregular, a few to a repeat
    stain = np.zeros((S, S), np.float32)
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32)
    rough = T.smooth_noise(24, S, rng)
    for _ in range(7):
        cx, cy, r = rng.uniform(0, S), rng.uniform(0, S), rng.uniform(30, 120)
        for dx in (-S, 0, S):
            for dy in (-S, 0, S):
                d = np.hypot(xx - cx - dx, yy - cy - dy) / r + 0.35 * rough
                stain = np.maximum(stain, np.clip(1.2 - d, 0, 1))
    lin *= (1 - 0.35 * ndimage.gaussian_filter(stain, 3))[..., None]
    # each 4 m bay was poured on its own day: its own tone
    bay = (yy >= S / 2).astype(int) * 2 + (xx >= S / 2).astype(int)
    lin *= np.array([rng.uniform(0.92, 1.08) for _ in range(4)], np.float32)[bay][..., None]
    # saw-cut joints at 0 and 4 m, their arrises a little chipped
    d = np.minimum(np.minimum(yy % (S / 2), S / 2 - yy % (S / 2)), np.minimum(xx % (S / 2), S / 2 - xx % (S / 2)))
    d = d + 1.2 * np.clip(rough, -1, 1)
    lin *= (1 - 0.6 * np.exp(-(np.clip(d, 0, None) / 1.4) ** 2) - 0.1 * np.exp(-(np.clip(d, 0, None) / 6.0) ** 2))[..., None]
    return T.grade(T.to_srgb(lin), (112, 108, 101), sat=0.35, warm=0.7)


def ribbed():
    """The Works' ceiling: ribbed precast concrete, a Soviet fence panel's grid
    of ribs and recessed fields, cut rib to rib (4 m x 1.6 m a repeat)."""
    img = T.load(panelka("Panelka/Fences/FenceConcrete2diffuse.png"))
    a = T.delight(img[33:1268, 137:3150], 300, 0.5)
    a = T.resize(a, 1024 + 32, int(round((1024 + 32) * a.shape[0] / a.shape[1])))
    return T.grade(T.periodic_y(T.periodic_x(a, 32), 24), (100, 97, 90), sat=0.45, warm=0.6)


# ------------------------------------------------------------------ stone ---

def stone():
    """The Stair Halls' floor: slabs of the dark speckled granite of Arsenalna
    station (Kyiv, 1960), 1 m x 0.5 m in running bond, each its own tone as
    on the platform. The grain is the photograph's: sampled from inside its
    slabs, stretched until it has no direction (the floor was seen at a
    slant), and quilted."""
    img = T.load(commons("arsenalna_floor"))
    samples = [(300, 4820, 1050, 5160), (30, 4600, 560, 4860), (700, 4600, 1300, 4820), (330, 4360, 760, 4530), (1000, 4980, 1400, 5184)]

    def spectrum_axes(a):
        L = T.lum(T.to_lin(a))
        P = np.abs(np.fft.fftshift(np.fft.fft2(L - ndimage.gaussian_filter(L, 6)))) ** 2
        h, w = P.shape
        fy, fx = np.mgrid[-(h // 2):h - h // 2, -(w // 2):w - w // 2]
        fy, fx = fy / h, fx / w
        r = np.hypot(fx, fy)
        m = (r > 0.02) & (r < 0.25)
        C = np.array([[np.sum(P[m] * fx[m] ** 2), np.sum(P[m] * fx[m] * fy[m])], [np.sum(P[m] * fx[m] * fy[m]), np.sum(P[m] * fy[m] ** 2)]])
        return np.linalg.eigh(C)

    pool = []
    for x0, y0, x1, y1 in samples:
        a = img[y0:y1, x0:x1]
        a = T.resize(a, a.shape[1], int(a.shape[0] * 1.8))
        ev, V = spectrum_axes(a)
        M = np.eye(2) + (np.sqrt(ev[1] / ev[0]) - 1) * np.outer(V[:, 1], V[:, 1])
        h, w = a.shape[:2]
        corners = M @ np.array([[0, w, w, 0], [0, 0, h, h]], dtype=np.float64)
        lo, hi = corners.min(1), corners.max(1)
        ow, oh = int(hi[0] - lo[0]), int(hi[1] - lo[1])
        oy, ox = np.mgrid[0:oh, 0:ow].astype(np.float64)
        q = np.linalg.inv(M) @ np.stack([ox.ravel() + lo[0], oy.ravel() + lo[1]])
        b = np.stack([ndimage.map_coordinates(a[..., c], [q[1], q[0]], order=3, mode="constant", cval=-1).reshape(oh, ow) for c in range(3)], -1)
        valid = b[..., 0] >= 0
        t = 1.0
        while t > 0.1:
            hh, hw = int(h * t / 2), int(w * t / 2)
            if valid[int(oh / 2 - hh):int(oh / 2 + hh), int(ow / 2 - hw):int(ow / 2 + hw)].all():
                break
            t -= 0.02
        a = T.delight(b[int(oh / 2 - hh):int(oh / 2 + hh), int(ow / 2 - hw):int(ow / 2 + hw)], 60, 0.8)
        pool.append(T.resize(a, int(a.shape[1] * 0.42), int(a.shape[0] * 0.42)))
    rng = np.random.default_rng(1960)
    sheet = T.to_lin(T.grade(T.quilt(pool, 1024, 1024, 56, 14, rng, tries=150, tol=0.5), (78, 78, 74), sat=0.6, warm=0.3))
    PPM = 256
    W, SW, SH = 4 * PPM, PPM, PPM // 2
    tex = np.zeros((W, W, 3), np.float32)
    for r in range(W // SH):
        off = (SW // 2) * (r % 2)
        for c in range(-1, W // SW + 1):
            x0, y0 = c * SW + off, r * SH
            tone = rng.uniform(0.8, 1.15)
            hue = np.array([1.0, 1.0 + rng.uniform(-0.04, 0.05), 1.0 + rng.uniform(-0.05, 0.03)])
            sx, sy = int(rng.integers(0, W)), int(rng.integers(0, W))
            piece = np.roll(np.roll(sheet, -sy, 0), -sx, 1)[:SH, :SW] * tone * hue
            for dx in (0, -W, W):
                a, b = max(0, x0 + dx), min(W, x0 + dx + SW)
                if a < b:
                    tex[y0:y0 + SH, a:b] = piece[:, a - (x0 + dx):b - (x0 + dx)]
    # hairline joints and a worn arris
    yy, xx = np.mgrid[0:W, 0:W]
    d = np.minimum(yy % SH, SH - 1 - yy % SH).astype(np.float32)
    xo = (xx + (SW // 2) * ((yy // SH) % 2)) % SW
    d = np.minimum(d, np.minimum(xo, SW - 1 - xo))
    tex = T.to_srgb(tex * (1 - 0.55 * np.exp(-(d / 1.3) ** 2) - 0.12 * np.exp(-(d / 5.0) ** 2))[..., None])
    return T.grade(tex, (99, 95, 86), sat=1.0, warm=0.35)


# --------------------------------------------------------------- interior ---

# What is behind the glass of the Well's windows, now that they are real
# openings with real frames (world::facade): an atlas of cells, each the
# whole 1.72 m x 1.52 m opening seen from outside, with no bar in it. A
# photographed window's panes (inside its frame, between its mullion and
# its transom) are stretched onto the panes of the frame the game stands in
# front of them (its mullion at 0.48 of the width, the fortochka's transom
# over the left leaf at 0.30 of the height, both as world::facade has them),
# so every seam lies behind a real bar.
INTERIOR_CELL = (256, 226)
# each photograph's panes (the glass between its sashes' bars), as
# fractions of the window's outer frame (WIN): x0, y0, x1, y1 of the left
# leaf's fortochka, the left leaf under it, and the right leaf (a plastic
# unit's left leaf is one pane: its fortochka is that pane's top)
INTERIOR_PANES = {2: ((0.06, 0.09, 0.43, 0.31), (0.06, 0.39, 0.43, 0.92), (0.56, 0.08, 0.95, 0.93)),
                  5: ((0.03, 0.05, 0.43, 0.29), (0.03, 0.37, 0.43, 0.96), (0.54, 0.04, 0.93, 0.96)),
                  6: ((0.10, 0.08, 0.42, 0.33), (0.10, 0.36, 0.42, 0.90), (0.54, 0.05, 0.95, 0.94))}
# where the frame the game builds has its bars (fractions of the opening)
INTERIOR_MULLION, INTERIOR_TRANSOM = 0.48, 0.30


def interior_cell(n, mirror, swap=False):
    """Photograph n's window, its panes laid onto the game's frame (0..1 sRGB);
    mirrored, each pane turned over where it lies; swapped, the left leaf's
    room behind both leaves (turned over for the right: none of the right
    leaf's picture)."""
    P = {2: ((2, 2, 510, 547), (122, 100, 380, 388)), 5: ((2, 2, 473, 494), (126, 78, 351, 328)),
         6: ((2, 2, 481, 492), (126, 83, 361, 335))}
    SW, SH, WIN = 512, 384, (147, 96, 365, 288)
    img = T.load(panelka(f"Panelka/Panels/Panel{n}.png"))
    (px0, py0, px1, py1), (wx0, wy0, wx1, wy1) = P[n]
    out = T.piecewise(img, [px0, wx0, wx1, px1], [0, WIN[0], WIN[2], SW], [py0, wy0, wy1, py1], [0, WIN[1], WIN[3], SH], SW, SH)
    c = out[WIN[1]:WIN[3], WIN[0]:WIN[2]]
    h, w = c.shape[:2]

    def crop(r):
        x0, y0, x1, y1 = r
        p = c[int(y0 * h):int(y1 * h), int(x0 * w):int(x1 * w)]
        return p[:, ::-1] if mirror else p

    top, low, big = (crop(r) for r in INTERIOR_PANES[n])
    if swap:
        big = low[:, ::-1]
    W, H = INTERIOR_CELL
    xm, yt = int(W * INTERIOR_MULLION), int(H * INTERIOR_TRANSOM)
    cell = np.zeros((H, W, 3), np.float32)
    cell[:, xm:] = T.resize(big, W - xm, H)
    cell[yt:, :xm] = T.resize(low, xm, H - yt)
    cell[:yt, :xm] = T.resize(top, xm, yt)
    return cell


def interior():
    """The Well's windows from outside, behind their glass (world::facade):
    two rows of eight cells. Above, the rooms of the three photographed
    windows that show a room (curtains, tulle, a plant on the sill: 2, 5
    and 6; the fourth's glass held only the sky, a flat grey pane a blind
    review called fake), as photographed, turned over, or their leaves'
    rooms swapped, dimmed to a room with no light on at
    dusk as the facade's photograph had its glass; below, the same eight
    lit from inside (the curtains' folds and the glass's pattern glowing,
    brighter high and in the middle, as the photographed lit windows laid
    on the panels had them), grey: the game tints them warm, neutral or
    blue. The bars are the game's own."""
    dark, lit_cells = [], []
    W, H = INTERIOR_CELL
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    # (5's right leaf, a tulle printed with rows of figures, is left out:
    # one picture so marked, in one window in eight, was seen repeating
    # across the facade by a blind review; its left leaf's drapes stand in)
    cells = [(2, False, False), (5, False, True), (6, False, False), (2, True, False),
             (5, True, True), (6, True, False), (2, False, True), (6, False, True)]
    for n, mirror, swap in cells:
        c = interior_cell(n, mirror, swap)
        lin = T.to_lin(np.clip(c, 0, 1))
        dark.append(T.to_srgb(lin * 0.85))
        L = T.lum(lin)
        d = (L - L.mean()) / (L.std() + 1e-6)
        glow = np.clip(0.84 + 0.1 * d, 0.45, 1.0)
        glow *= 1.0 - 0.12 * (((xx - W * 0.5) / W) ** 2 * 2 + ((yy - H * 0.35) / H) ** 2 * 1.5)
        lit_cells.append(np.repeat(glow[..., None], 3, -1))
    return np.concatenate([np.concatenate(dark, 1), np.concatenate(lit_cells, 1)], 0)


# ----------------------------------------------------------------- the view ---

VIEW_W, VIEW_H = 3072, 2304
# what a window can show: half the turn round the way ahead, from 80 deg
# below the horizon (the ground under the glass) to 55 deg above it
VIEW_EL = (55.0, -80.0)


def view():
    """What the windows of the rooms look out on (`Patch::WindowView`, docs/
    WINDOWS.md): Poly Haven's misty_farm_road (Greg Zaal, CC0), two gravel
    tracks between ploughed fields running away into fog, trees standing in
    it. Turned so the left-hand track runs straight away from the glass (it
    meets the horizon at 0.293 of the turn), cut to what a window can show
    (half the turn round it, 80 deg below the horizon to 55 deg above), and
    graded from a foggy afternoon to the last of the light: cooler, the
    colour thinned, the fog dimming upward to a dark overcast. The game sets
    how much light is left (the exposure) by how deep the floor is."""
    img = T.load(polyhaven_hdri("misty_farm_road"))
    h, w = img.shape[:2]
    az = ((np.arange(VIEW_W) + 0.5) / VIEW_W - 0.5) * np.pi
    el = np.radians(VIEW_EL[0] + (np.arange(VIEW_H) + 0.5) / VIEW_H * (VIEW_EL[1] - VIEW_EL[0]))
    u = (0.293 + az / (2 * np.pi)) % 1.0
    v = 0.5 - el / np.pi
    sx, sy = np.meshgrid(u * w, v * h)
    lin = T.to_lin(np.clip(T.sample(img, sx, sy), 0, 1))
    # dusk: cooler, thinner colour; the overcast darkening toward the top
    lin = lin * np.array([0.80, 0.93, 1.16], np.float32)
    L = T.lum(lin)[..., None]
    lin = L + (lin - L) * 0.62
    up = np.clip(np.degrees(el) / 50.0, 0.0, 1.0)[:, None, None]
    lin = lin * (1.0 - 0.55 * up * up * (3 - 2 * up))
    # the horizon's fog at about a fifth of white (the game sets the light left)
    hz = T.lum(lin[np.abs(np.degrees(el)) < 2.0]).mean()
    lin = lin * (0.2 / max(hz, 1e-4))
    return T.to_srgb(np.clip(lin, 0, 1))


def shotcrete():
    """The Utility Halls' lining (docs/plan/FACILITY.md F5): concrete sprayed
    on, its sand and fine aggregate standing out of the cement (ambientCG
    Concrete037, photogrammetry, about 1 m a repeat), quilted into 2 m x 2 m,
    with the slow swell of a sprayed coat (lumps of a third of a metre) and
    its damp over metres; the tone of the rooms' concrete at grime 1
    (`surfaces::CONC`), so a photographed lining and a painted wall meet."""
    img = T.load(ambientcg("Concrete037", "Color"))
    small = T.delight(T.resize(img, 512, 512), 60, 0.7)  # 1 m: 512 px
    rng = np.random.default_rng(1951)
    S = 1024
    tex = T.quilt([small], S, S, 128, 32, rng, tries=200, tol=0.5)
    lin = T.to_lin(tex)
    lin *= (1 + 0.06 * T.smooth_noise(32, S, rng))[..., None]
    lin *= (1 + 0.05 * T.smooth_noise(16, S, rng))[..., None]
    return T.grade(T.to_srgb(lin), (127, 123, 114), sat=0.45, warm=0.6)


def liner():
    """A vault's lining (docs/plan/FACILITY.md F8): corrugated steel liner
    plate, its corrugations running round the arch (152 mm a pitch), three to
    a plate 457 mm along the gallery, the plates lapped and bolted at their
    edges; galvanised steel gone dull, dirt in its troughs (Poly Haven
    corrugated_iron_02, CC0: its ribs 73 px apart, six of them rescaled to
    0.912 m). 0.912 m along x 1.824 m round a repeat: ribs run down the
    image (v round the arch, u along the gallery)."""
    img = T.load(polyhaven("corrugated_iron_02", "diff"))
    pitch = img.shape[1] / 28.0
    w, h = int(round(6 * pitch)), int(round(12 * pitch))
    a = T.delight(img[300:300 + h, 400:400 + w], 160, 0.6)
    a = T.periodic_y(T.periodic_x(T.resize(a, 1024 + 32, 2048 + 32), 32), 32)
    lin = T.to_lin(a)
    H, W = lin.shape[0], lin.shape[1]
    yy, xx = np.mgrid[0:H, 0:W]
    shade = np.ones((H, W))
    # the laps round the arch, every three ribs: a dark edge and its lip
    for x0 in (0, W // 2):
        shade[:, x0:x0 + 3] *= 0.5
        shade[:, x0 + 3:x0 + 5] *= 1.18
    # the lap along the gallery
    shade[0:3, :] *= 0.55
    shade[3:5, :] *= 1.15
    # the bolts: a row down each lap round the arch, one a rib along the other
    bolts = [(x0 + 9, y) for x0 in (0, W // 2) for y in range(84, H, 168)] + [(x, 11) for x in range(85, W, 171)]
    for bx, by in bolts:
        d = np.hypot(xx - bx, yy - by)
        shade *= np.where(d < 9, np.where(d < 6, 1.25, 0.45), 1.0)
    lin *= shade[..., None]
    return T.grade(T.to_srgb(np.clip(lin, 0, 1)), (98, 97, 92), sat=0.35, warm=0.3)


def twotone():
    """The Habitable Zone's walls and columns (docs/plan/FACILITY.md F6): poured
    concrete painted two-tone as a plant's corridors and halls were (the
    research: a Titan II corridor), a dark band 0.8 m high and pale above, so
    her pencil's marks (0.9-1.1 m, `story::marks`) stay on the pale; the line
    between them brushed by hand along a narrow darker stripe; scuffed at the
    foot. The paint is a photograph (Poly
    Haven painted_plaster_wall, CC0, 2 m), quilted into 4 m wide and 8 m tall
    (no hall's wall is taller, so the band is once, at the floor: the image's
    bottom row is the floor), its own mottling kept, graded twice."""
    img = T.load(polyhaven("painted_plaster_wall", "diff"))
    small = T.delight(T.resize(img, 512, 512), 60, 0.7)  # 2 m: 512 px
    rng = np.random.default_rng(1958)
    W, H, PX = 1024, 2048, 256.0  # 4 m x 8 m, px a metre
    tex = T.quilt([small], H, W, 128, 32, rng, tries=200, tol=0.5)
    lin = T.to_lin(tex)
    L = T.lum(lin)
    mottle = (L / L.mean())[..., None]
    up = (H - 1 - np.mgrid[0:H, 0:W][0]) / PX  # metres up from the floor
    # the line, wavering a millimetre or two as a brush does along it
    wave = np.tile(T.smooth_noise(64, W, rng)[0], (H, 1)) * 0.003
    edge = 0.80 + wave
    # (a grey with a little warmth: under the rooms' warm light a cream
    # read as yellow, its halls more colourful than their band)
    pale = T.to_lin(np.array([166, 164, 157], np.float32) / 255.0)
    dark = T.to_lin(np.array([76, 73, 66], np.float32) / 255.0)
    stripe = T.to_lin(np.array([50, 48, 44], np.float32) / 255.0)
    def soft(a, b):  # 0 below a, 1 above, over a pixel
        return np.clip((up - a) * PX + 0.5, 0.0, 1.0)[..., None]
    col = dark * (1 - soft(edge, 0)) + pale * soft(edge, 0)
    s = soft(edge, 0) * (1 - soft(edge + 0.025, 0))
    col = col * (1 - s) + stripe * s
    col = col * (0.6 + 0.4 * mottle)
    # the slow stains of years, over metres (tiled up the 8 m)
    stains = np.tile(T.smooth_noise(24, W, rng), (2, 1))[..., None]
    col = col * (1 + 0.06 * stains)
    # scuffs and kicks at the foot (chips along the line read as a dashed
    # line, at a dado's 4 mm: none)
    n1 = np.tile(T.smooth_noise(96, W, rng), (2, 1))
    foot = (up < 0.3) * np.clip((n1 - 0.6) * 3.0, 0, 1) * (1 - up / 0.3)
    col = col * (1 - 0.25 * foot[..., None])
    return T.to_srgb(col)


def station_brick():
    """The Electrical Station's walls (docs/plan/FACILITY.md F11 (4)): old
    brick gone dark with grime and wear, its mortar raked (Poly Haven
    factory_brick, CC0, 1.5 m a repeat), each row's light evened to its
    course's, tiled four across and three up into 6 m x 4.5 m so its courses
    stay true (no Station wall is taller), each band of two courses slid
    along on its own so no streak repeats, graded dull; and rising damp's
    bloom (efflorescence: salts carried up the brick and left white where the
    water dries, docs/research/facility.md 7.6) from the floor to a ragged
    line wandering 0.3-0.84 m up, a dry powder in the pores and joints, the
    brick a little darker under it, and here and there a faint run down from
    a joint above it, stopping 1.15 m up (her pencil's band, 0.9-1.1 m,
    stays bare). The image's bottom row is the floor."""
    img = T.delight(T.load(polyhaven("factory_brick", "diff")), 160, 0.7)
    src = T.resize(img, 512, 512)  # 1.5 m: 512 px
    # (each row's light evened to its course's: where the photograph repeats,
    # a joint's shadow came out twice as dark, a line every 1.5 m at the eye:
    # the second blind review)
    rows = T.lum(T.to_lin(src)).mean(1)
    course = rows.reshape(16, 32).mean(0)
    fix = np.clip(np.tile(course, 16) / (rows + 1e-4), 0.4, 2.6)
    src = T.to_srgb(np.clip(T.to_lin(src) * fix[:, None, None], 0.0, 1.0))
    W, H, PX = 2048, 1536, 512 / 1.5
    tex = np.concatenate([np.concatenate([src] * 4, 1)] * 3, 0)
    rng = np.random.default_rng(1932)
    # (its repeats broken: each band of two courses slid along on its own,
    # cut at a bed joint's mortar, so no streak of the photograph stands at
    # the same place every 1.5 m: the blind review)
    prof = T.lum(T.to_lin(src)).mean(1).reshape(16, 32).mean(0)
    joint = int(np.argmax(prof))
    for k in range(-1, H // 64 + 1):
        y0, y1 = max(joint + 64 * k, 0), min(joint + 64 * (k + 1), H)
        if y1 > y0:
            tex[y0:y1] = np.roll(tex[y0:y1], int(rng.integers(0, W)), axis=1)
    graded = T.grade(tex, (92, 66, 54), sat=0.78, warm=0.35)
    lin = T.to_lin(graded)
    # a brick's tone wandering over metres
    lin = lin * (1.0 + 0.07 * T.smooth_noise(10, W, rng)[:H])[..., None]
    # (where the salt sits: in the pores and the raked joints, the darker)
    L = T.lum(lin)
    pores = np.clip(1.25 - L / (ndimage.gaussian_filter(L, 6, mode="wrap") + 1e-4), 0.0, 1.0)
    yy, xx = np.mgrid[0:H, 0:W]
    up = (H - 1 - yy) / PX
    # the tide's height along the wall: over metres, ragged over centimetres
    slow = T.smooth_noise(4, W, rng)[0]
    mid = T.smooth_noise(40, W, rng)[0]
    fine = T.smooth_noise(200, W, rng)[0]
    # (ragged within a pier's width)
    # (under her pencil's band, 0.9-1.1 m: the lore check)
    tide = np.clip(0.56 + 0.13 * slow + 0.06 * mid + 0.04 * fine, 0.3, 0.84)[None, :]
    patch = T.smooth_noise(40, W, rng)[:H]
    # (a powder's grain: a few millimetres, not blobs)
    grain = ndimage.gaussian_filter(rng.random((H, W)), 1.2, mode="wrap")
    grain = np.clip(0.5 + 0.28 * (grain - grain.mean()) / (grain.std() + 1e-6), 0.0, 1.0)
    mottle = T.smooth_noise(96, W, rng)[:H]
    below = np.clip((tide - up) / 0.1, 0.0, 1.0)
    depth = np.clip(1.0 - up / tide, 0.0, 1.0)
    # the brick damp under the line, darkest just under it
    lin = lin * (1.0 - 0.16 * below * np.clip(0.7 + 0.3 * patch, 0, 1))[..., None]
    # the bloom: a powder, patchy and heavier low, gathered in the pores and
    # joints; a crust of it along the line where the water dries
    # (thin, in the pores and joints, the bricks showing through: a full
    # coat read as a grey plinth on a pier seen head-on)
    powder = np.clip(-0.1 + 0.55 * grain + 1.1 * pores + 0.12 * mottle, 0.0, 1.0)
    bloom = below * (0.06 + 0.36 * depth ** 1.2) * np.clip(0.45 + 0.5 * patch, 0, 1) * powder
    # (a crust in patches along the line, never a drawn line: the first
    # build's read as a wavy stripe)
    line = np.exp(-(((up - tide + 0.03) / 0.05) ** 2)) * np.clip(1.4 * patch - 0.1, 0, 1) * powder * 0.26
    # a faint run of salt down from a joint here and there above the line
    runs = np.zeros((H, W))
    for _ in range(9):
        x0 = rng.uniform(0, W)
        top = rng.uniform(0.9, 2.2)
        length = rng.uniform(0.2, 0.55)
        dx = np.minimum(np.abs(xx - x0), W - np.abs(xx - x0))
        along = np.clip((top - up) / length, 0.0, 1.0)
        runs += np.exp(-((dx / rng.uniform(4.0, 7.0)) ** 2)) * (up < top) * (1.0 - along) ** 1.5 * rng.uniform(0.12, 0.22)
    # (none down through her pencil's band: they stop 1.15 m up)
    runs = ndimage.gaussian_filter(runs, 1.5, mode="wrap") * powder * np.clip((up - 1.15) / 0.05, 0.0, 1.0)
    a = np.clip(bloom + line + runs, 0.0, 0.42)[..., None]
    salt = T.to_lin(np.array([200, 196, 184], np.float32) / 255.0)
    lin = lin * (1.0 - a) + salt * a
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def glass():
    """The dirt on the windows' glass (`Patch::Glass`): how much of it there
    is, grey (the game reads it as a share). A film of dust
    (SurfaceImperfections015), dirt run down it in streaks
    (SurfaceImperfections003) and a cloth's wipe across it (Smear004's
    roughness), all ambientCG, CC0; 1024 px, seamless (a pane takes a part
    of it of its own)."""
    film = T.resize(T.load(ambientcg("SurfaceImperfections015", "Opacity")), 1088, 1088)
    runs = T.resize(T.load(ambientcg("SurfaceImperfections003", "Opacity")), 1088, 1088)
    sm = T.load(ambientcg("Smear004", "Roughness"))
    n = min(sm.shape[0], sm.shape[1])
    wipe = T.resize(sm[:n, :n], 1088, 1088)
    # each from its own floor: what is darker than its usual is clean glass
    def lift(a, lo, hi):
        return np.clip((a - np.percentile(a, lo)) / (np.percentile(a, hi) - np.percentile(a, lo) + 1e-6), 0.0, 1.0)
    g = 0.30 * lift(film, 10, 99) + 0.45 * lift(runs, 30, 99.5) ** 1.4 + 0.25 * lift(wipe, 50, 99.5)
    return T.periodic(np.clip(g, 0.0, 1.0), 64)



# ----------------------------------------------------------------- steel ---

def steel():
    """The Building's painted steel (X16, `MILESTONES.md` 16): paint worn to
    pinpoint rust, hairline scratches and a grime of specks, photographed in
    a warm climate (Commons, CC0, seamless), 2 m a repeat. The photograph's
    own light is divided out of it (its shading and a faint banding), so
    what is left is the paint; a third of its colour is kept, that the rust
    through the paint stays rust, and the rest is the place's grey-green."""
    img = T.load(commons("painted_steel"))
    img = T.delight(img, 0.05 * 2166, 1.0)
    img = T.grade(img, (92, 90, 78), sat=0.35, warm=0.5)
    return T.resize(img, DETAIL, DETAIL)



# ------------------------------------------------------- granite / steel ---

def granite():
    """The grain of rock-faced granite (X17, `MILESTONES.md` 17): a seamless
    grey rough granite photographed in a warm climate (Commons, CC0), its
    light divided out, the pits and facets of the split face kept — the
    Stair Halls' ashlar walls and stone floors, 0.9 m a repeat in the game."""
    img = T.resize(T.load(commons("grey_granite")), DETAIL, DETAIL)
    g = T.lum(T.to_lin(img))
    g = g - ndimage.gaussian_filter(g, 0.02 * DETAIL, mode="wrap")
    g = np.clip(0.5 + 0.20 * g / (g.std() + 1e-6), 0, 1)
    return np.repeat(g[..., None], 3, -1).astype(np.float32)


def steel_grain():
    """The fine grain of the Building's painted steel (X17): the
    painted-steel photograph's own high frequency — the paint's orange peel,
    its pinpoint rust and hairline scratches — its light and large stains
    divided out (0.6 m a repeat in the game)."""
    img = T.resize(T.load(commons("painted_steel")), DETAIL, DETAIL)
    g = T.lum(T.to_lin(img))
    g = g - ndimage.gaussian_filter(g, 0.03 * DETAIL, mode="wrap")
    g = np.clip(0.5 + 0.22 * g / (g.std() + 1e-6), 0, 1)
    return np.repeat(g[..., None], 3, -1).astype(np.float32)



# ---------------------------------------------------------- room surfaces ---
# The rooms' walls, floors and ceilings were canvas-painted (visuals::surfaces).
# They are remade here from new CC0 photographs (ambientCG) laid under
# procedural work in linear light: the seams, tie holes, scuffs, joints,
# stains and wear the game's surfaces carry, and the mottle of a real room.
# Every texture is seamless both ways and graded to the mean colour of the
# canvas surface it replaced (read from target/texture-stats.tsv before the
# remake), so a floor keeps its light. Names: wall_/floor_/ceil_<kind>_<grime>.

ROOM = 1024

# The mean sRGB colour (0-255) of the old canvas surface for each grime 0-3
# (target/texture-stats.tsv, the test textures_and_surfaces).
ROOM_TARGET = {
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


def room_photo(asset, w=ROOM, h=ROOM, sigma=200, strength=0.7):
    """An ambientCG colour photograph, its slow light divided out, resized."""
    img = T.delight(T.load(ambientcg(asset, "Color")), sigma, strength)
    return np.clip(T.resize(img, w, h), 0.0, 1.0)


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
    """A periodic Gaussian line profile along one axis at positions px."""
    x = np.arange(n, dtype=np.float32)
    d = np.full(n, 1e9, np.float32)
    for p in positions:
        dx = np.abs(x - p)
        dx = np.minimum(dx, n - dx)
        d = np.minimum(d, dx)
    return np.exp(-(d / width) ** 2).astype(np.float32)


def room_drywall(g, base):
    """Painted drywall (or a bulkhead's paint, no cove base): a painted plaster
    photograph, roller tooth, board seams, the scuffs and chair-rail knocks at
    0.7-1.15 m, damp streaks from the floor and the vinyl cove base."""
    rng = np.random.default_rng(700 + g * 13 + (0 if base else 100))
    h = w = ROOM
    lin = T.to_lin(room_photo("PaintedPlaster017", sigma=200, strength=0.6))
    gf = float(g)
    lin *= grain(rng, h, w, 0.6, 0.022)[..., None]
    lin *= (1 + 0.025 * T.smooth_noise(8, w, rng))[..., None]
    # board seams every 4/3 m (three to the 4 m repeat)
    sx = line_mask(w, [0.0, w / 3.0, 2.0 * w / 3.0], 1.6)
    lin *= (1 - 0.06 * sx[None, :])[..., None]
    # scuffs and chair-rail knocks at 0.7-1.15 m from the floor
    y_lo = h * (1.0 - 1.15 / 3.1)
    y_hi = h * (1.0 - 0.70 / 3.1)
    strokes = [(rng.uniform(0, w), rng.uniform(y_lo, y_hi), rng.uniform(8, 52), rng.uniform(-4, 4), rng.uniform(0.05, 0.14 + gf * 0.05), rng.uniform(1.0, 3.2)) for _ in range(int(18 + gf * 22))]
    def draw_scuffs(d, ox, oy):
        for x, y, l, dy, a, wd in strokes:
            d.line([(x + ox, y + oy), (x + l + ox, y + dy + oy)], fill=int(255 * a), width=int(round(wd)))
    sc = wrapped_mask(w, h, draw_scuffs, blur=0.45)
    lin = mix(lin, sc, (30, 28, 24))
    if g >= 1:
        blobs = [(rng.uniform(0, w), rng.uniform(h * 0.1, h * 0.6), rng.uniform(40, 140), rng.uniform(30, 110), rng.uniform(0, 3.14), 1.0) for _ in range(int(gf * 6))]
        lin = mix(lin, blob_mask(h, w, blobs) * (0.07 + gf * 0.04), (110, 85, 40))
    if g >= 2:
        xx = np.arange(w, dtype=np.float32)
        yy = np.arange(h, dtype=np.float32)[:, None]
        for _ in range(int(gf * 5)):
            x = rng.uniform(0, w)
            top = rng.uniform(h * 0.1, h * 0.55)
            wd = rng.uniform(8, 32)
            a = rng.uniform(0.10, 0.10 + gf * 0.05)
            dx = np.abs(xx - x)
            dx = np.minimum(dx, w - dx)
            prof = np.exp(-(dx / wd) ** 2)[None, :]
            grad = np.clip((yy - top) / (h - top), 0.0, 1.0)
            lin = mix(lin, a * prof * grad, (40, 30, 12))
    # the ceiling line's shadow at the head of the wall
    t = np.clip(1.0 - np.arange(60, dtype=np.float32) / 60.0, 0.0, 1.0)[:, None, None]
    lin[:60] *= 1.0 - 0.22 * t
    if base:
        bh = int(round(h * 0.1 / 3.1))
        base_c = T.to_lin(np.array([58, 57, 53], np.float32) / 255.0)
        lin[h - bh:] = base_c[None, None, :] * grain(rng, bh, w, 0.6, 0.06)[..., None]
        lin[h - bh:h - bh + 2] *= 1.06
    name = "wall_drywall" if base else "wall_paint"
    return T.to_srgb(match_mean(lin, ROOM_TARGET[name][g], sat=0.9, warm=0.85))


def room_wall_concrete(g):
    """Poured concrete: a cast-concrete photograph under the form-panel seams
    on the 1.6 m grid, snap-tie holes on the 0.8 m grid, rust runs from the
    open ones, efflorescence and water tide marks."""
    rng = np.random.default_rng(810 + g * 17)
    h = w = ROOM
    lin = T.to_lin(room_photo("Concrete028", sigma=200, strength=0.7))
    gf = float(g)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    dx = np.minimum(xx % (w / 2.0), w / 2.0 - xx % (w / 2.0))
    dy = np.minimum(yy % (h / 2.0), h / 2.0 - yy % (h / 2.0))
    d = np.minimum(dx, dy) + 1.6 * T.smooth_noise(64, w, rng)
    lin *= (1 - 0.36 * np.exp(-(np.clip(d, 0, None) / 2.6) ** 2) + 0.09 * np.exp(-((d - 7.0) / 2.4) ** 2))[..., None]
    # snap-tie holes on the 0.8 m grid (4 x 4)
    step = w / 4.0
    holes = [((ix + 0.5) * step + rng.uniform(-3, 3), (iy + 0.5) * step + rng.uniform(-3, 3)) for iy in range(4) for ix in range(4)]
    hm = np.zeros((h, w), np.float32)
    for cx, cy in holes:
        dxh = xx - cx
        dxh -= w * np.round(dxh / w)
        dyh = yy - cy
        dyh -= h * np.round(dyh / h)
        r = np.sqrt(dxh * dxh + dyh * dyh)
        hm = np.maximum(hm, 0.78 * np.exp(-(r / 5.6) ** 2) + 0.12 * np.exp(-(r / 10.0) ** 2))
    lin = mix(lin, hm, (15, 14, 12))
    if g >= 1:
        for cx, cy in holes:
            if rng.random() < 0.25 + gf * 0.15:
                length = rng.uniform(40, 180)
                dxh = xx - cx
                dxh -= w * np.round(dxh / w)
                dyw = (yy - cy) % h
                run = np.exp(-(dxh / 4.2) ** 2) * np.clip(dyw / 6.0, 0, 1) * np.exp(-dyw / length)
                lin = mix(lin, (0.25 + gf * 0.08) * run, (120, 60, 20))
    n_pale = int(4 + gf * 5)
    pal = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(60, 220), rng.uniform(40, 160), rng.uniform(0, 3.14), 1.0) for _ in range(n_pale)]
    lin = mix(lin, blob_mask(h, w, pal) * (0.05 + gf * 0.03), (225, 220, 205))
    n_dark = int(gf * 7)
    drk = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(40, 160), rng.uniform(30, 120), rng.uniform(0, 3.14), 1.0) for _ in range(n_dark)]
    lin = mix(lin, blob_mask(h, w, drk) * (0.08 + gf * 0.05), (20, 24, 16))
    lin *= grain(rng, h, w, 0.5, 0.015)[..., None]
    return T.to_srgb(match_mean(lin, ROOM_TARGET["wall_concrete"][g], sat=0.95, warm=0.75))


def room_brick(g):
    """Old brick wall (its bricks 0.25 m x 75 mm at the 3.6 m x 1.2 m repeat):
    the photographed brick and mortar under soot, grime and pale salt."""
    rng = np.random.default_rng(930 + g * 19)
    h, w = 512, 1024
    lin = T.to_lin(room_photo("Bricks097", w, h, sigma=100, strength=0.8))
    gf = float(g)
    dark = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(60, 240), rng.uniform(30, 120), rng.uniform(0, 3.14), 1.0) for _ in range(int(6 + gf * 10))]
    lin = mix(lin, blob_mask(h, w, dark) * (0.08 + gf * 0.05), (10, 8, 6))
    pale = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(40, 140), rng.uniform(25, 80), rng.uniform(0, 3.14), 1.0) for _ in range(int(3 + gf * 4))]
    lin = mix(lin, blob_mask(h, w, pale) * (0.06 + gf * 0.03), (230, 225, 210))
    lin *= grain(rng, h, w, 0.5, 0.02)[..., None]
    return T.to_srgb(match_mean(lin, ROOM_TARGET["wall_brick"][g], sat=1.0, warm=0.85))


_TILE_FACES = []


def tile_faces():
    """The 36 glazed tile faces of Tiles141 (6 x 6 a repeat), cut inside
    their grout, each its own light divided out, 128 px square."""
    if _TILE_FACES:
        return _TILE_FACES
    img = T.load(ambientcg("Tiles141", "Color"))
    h, w = img.shape[:2]
    L = T.lum(T.to_lin(img))
    pitch = w / 6.0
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
            xs = np.arange(x0, x1) % w
            ys = np.arange(y0, y1) % h
            f = np.clip(T.resize(img[np.ix_(ys, xs)], 128, 128), 0.0, 1.0)
            f = T.delight(f, 40, 0.5)
            m = f.reshape(-1, 3).mean(0, keepdims=True)
            _TILE_FACES.append(m + (f - m) * 0.82)
    return _TILE_FACES


def room_tile(g, floor):
    """Glazed pool tile (8 x 8 a repeat: 15 cm squares on the walls, 50 cm on
    the floor): photographed tile faces laid a tile at a time, turned and
    toned, in a pale grout bed, with glaze bevels, grime and dirty grout."""
    rng = np.random.default_rng(1050 + g * 23 + (50 if floor else 0))
    h = w = ROOM
    n, cell = 8, ROOM // 8
    gh = 2 if floor else 3
    gf = float(g)
    faces = tile_faces()
    grout_c = (172, 178, 174) if floor else (178, 178, 168)
    lin = np.zeros((h, w, 3), np.float32) + T.to_lin(np.array(grout_c, np.float32) / 255.0)
    lin *= grain(rng, h, w, 1.0, 0.07)[..., None]
    lin *= (1 + 0.05 * T.smooth_noise(32, w, rng))[..., None]
    interior = cell - 2 * gh
    for r in range(n):
        for c in range(n):
            f = faces[int(rng.integers(len(faces)))]
            f = np.rot90(f, int(rng.integers(4)))
            tone = rng.uniform(0.94, 1.05)
            cast = 1.0 + rng.uniform(-0.018, 0.018, 3).astype(np.float32)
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
    if g >= 1:
        gm = ndimage.gaussian_filter((1.0 - inside), 0.8, mode="wrap")
        lin = mix(lin, gm * gf * 0.10, (140, 130, 95))
    lin *= grain(rng, h, w, 0.7, 0.012 + gf * 0.008)[..., None]
    blobs = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(30, 120), rng.uniform(25, 100), rng.uniform(0, 3.14), 1.0) for _ in range(int(gf * 8))]
    lin = mix(lin, blob_mask(h, w, blobs) * (0.05 + gf * 0.04), (110, 100, 60))
    name = "floor_tile" if floor else "wall_tile"
    return T.to_srgb(match_mean(lin, ROOM_TARGET[name][g], sat=0.9, warm=0.9))


def room_floor_concrete(g):
    """Worn concrete floor: a concrete photograph under the power-trowel
    passes and arcs, saw-cut control joints on the 4 m grid, hairline cracks
    and the puddle rings and oil stains."""
    rng = np.random.default_rng(1170 + g * 29)
    h = w = ROOM
    lin = T.to_lin(room_photo("Concrete042A", sigma=200, strength=0.7))
    gf = float(g)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    for _ in range(5):
        y = rng.uniform(0, h)
        bh = rng.uniform(90, 190)
        a = rng.uniform(0.02, 0.035) * (1 if rng.random() < 0.5 else -1)
        dy = yy - y
        dy -= h * np.round(dy / h)
        lin *= (1 + a * np.exp(-(dy / bh) ** 2))[..., None]
    arcs = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(40, 140), rng.uniform(0, 360), rng.uniform(40, 140)) for _ in range(40)]
    def draw_arcs(d, ox, oy):
        for x, y, r, a0, sweep in arcs:
            d.arc([x - r + ox, y - r + oy, x + r + ox, y + r + oy], start=int(a0), end=int(a0 + sweep), fill=255, width=2)
    am = wrapped_mask(w, h, draw_arcs, blur=0.8)
    lin *= (1 + 0.028 * am)[..., None]
    joint = np.maximum(line_mask(w, [0.0], 2.2)[None, :], line_mask(h, [0.0], 2.2)[:, None])
    lin *= (1 - 0.45 * joint)[..., None]
    cracks = []
    for _ in range(int(1 + gf * 2)):
        x, y = rng.uniform(0, w), rng.uniform(0, h)
        pts = [(x, y)]
        for _ in range(12):
            x += rng.uniform(-36, 36)
            y += rng.uniform(-36, 36)
            pts.append((x, y))
        cracks.append((pts, 0.35 + gf * 0.1))
    def draw_cracks(d, ox, oy):
        for pts, a in cracks:
            d.line([(x + ox, y + oy) for x, y in pts], fill=int(255 * a), width=2)
    lin = mix(lin, wrapped_mask(w, h, draw_cracks, blur=0.4), (15, 14, 12))
    blobs = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(60, 220), rng.uniform(45, 160), rng.uniform(0, 3.14), 1.0) for _ in range(int(2 + gf * 5))]
    lin = mix(lin, blob_mask(h, w, blobs) * (0.10 + gf * 0.05), (15, 15, 12))
    lin *= grain(rng, h, w, 0.6, 0.015)[..., None]
    return T.to_srgb(match_mean(lin, ROOM_TARGET["floor_concrete"][g], sat=0.9, warm=0.8))


def room_floor_office(g):
    """Commercial carpet tiles (0.5 m squares laid quarter-turn, 8 x 8 a
    repeat): patches of the photographed pile turned a quarter for each tile,
    toned alternately, the seams pressed down, wear and stains."""
    rng = np.random.default_rng(1290 + g * 31)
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
            ox = int(rng.integers(0, w))
            oy = int(rng.integers(0, h))
            ys = (np.arange(cell) + oy) % h
            xs = (np.arange(cell) + ox) % w
            k = int(rng.integers(4))
            patch = np.rot90(src[np.ix_(ys, xs)], k)
            # a faint sheen band along the pile's lay, turned with the tile
            ramp = np.linspace(-1.0, 1.0, cell, dtype=np.float32)
            sheen = (ramp[None, :] if k % 2 == 0 else ramp[:, None]) * 0.025
            kt = (1.04 if (r + c) % 2 else 0.96) + rng.uniform(-0.025, 0.025)
            lin[r * cell:(r + 1) * cell, c * cell:(c + 1) * cell] = patch * kt * (1.0 + sheen)[..., None]
    yy, xx = np.mgrid[0:h, 0:w]
    mx = np.minimum(xx % cell, cell - xx % cell)
    my = np.minimum(yy % cell, cell - yy % cell)
    df = np.minimum(mx, my).astype(np.float32)
    lin *= (1 - 0.34 * np.exp(-(df / 1.5) ** 2))[..., None]
    lin *= grain(rng, h, w, 0.5, 0.028)[..., None]
    stains = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(40, 180), rng.uniform(30, 140), rng.uniform(0, 3.14), 1.0) for _ in range(int(3 + gf * 7))]
    lin = mix(lin, blob_mask(h, w, stains) * (0.10 + gf * 0.06), (40, 30, 15))
    return T.to_srgb(match_mean(lin, ROOM_TARGET["floor_office"][g], sat=1.0, warm=0.9))


def room_ceil_slab(g):
    """Board-formed concrete slab: an old concrete photograph under the
    plywood form sheets' seams (1.33 m across, 2.4 m down), the stains and
    the mould of a ceiling that has leaked."""
    rng = np.random.default_rng(1410 + g * 37)
    h = w = ROOM
    lin = T.to_lin(room_photo("Concrete036", sigma=140, strength=0.8))
    gf = float(g)
    sx = line_mask(w, [0.0, w / 3.0, 2.0 * w / 3.0], 1.4)
    sy = line_mask(h, [0.0, h * 0.6], 1.4)
    sm = np.maximum(sx[None, :], sy[:, None])
    lin *= (1 - 0.26 * sm)[..., None]
    dark = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(80, 320), rng.uniform(60, 240), rng.uniform(0, 3.14), 1.0) for _ in range(24)]
    lin = mix(lin, blob_mask(h, w, dark) * 0.08, (0, 0, 0))
    brown = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(60, 220), rng.uniform(45, 160), rng.uniform(0, 3.14), 1.0) for _ in range(int(3 + gf * 6))]
    lin = mix(lin, blob_mask(h, w, brown) * (0.10 + gf * 0.06), (40, 30, 15))
    lin *= grain(rng, h, w, 0.8, 0.02)[..., None]
    return T.to_srgb(match_mean(lin, ROOM_TARGET["ceil_slab"][g], sat=0.9, warm=0.8))


def room_ceil_plaster(g):
    """Smooth plaster ceiling: a painted plaster photograph turned on its
    side under the plaster's unevenness, the brown water-stain blotches and
    their mineral tide rings."""
    rng = np.random.default_rng(1530 + g * 41)
    h = w = ROOM
    gf = float(g)
    img = np.rot90(room_photo("PaintedPlaster017", sigma=200, strength=0.6), 1)
    lin = T.to_lin(np.ascontiguousarray(img))
    lin *= (1 + 0.02 * T.smooth_noise(8, w, rng))[..., None]
    dark = [(rng.uniform(0, w), rng.uniform(0, h), rng.uniform(120, 400), rng.uniform(90, 300), rng.uniform(0, 3.14), 1.0) for _ in range(18)]
    lin = mix(lin, blob_mask(h, w, dark) * 0.03, (0, 0, 0))
    rings = []
    for _ in range(int(1 + gf * 4)):
        x, y = rng.uniform(0, w), rng.uniform(0, h)
        r = rng.uniform(60, 180)
        rings.append((x, y, r * rng.uniform(0.85, 1.2), r * rng.uniform(0.5, 0.85), rng.uniform(0, 3.14)))
    blobs = [(x, y, rx, ry, rot, 1.0) for x, y, rx, ry, rot in rings]
    lin = mix(lin, blob_mask(h, w, blobs) * (0.08 + gf * 0.05), (140, 110, 50))
    def draw_rings(d, ox, oy):
        for x, y, rx, ry, rot in rings:
            c, s = np.cos(rot), np.sin(rot)
            for scale, a in ((1.0, 0.14 + gf * 0.05), (0.72, 0.07 + gf * 0.03)):
                pts = []
                for k in range(49):
                    t = 2 * np.pi * (k % 48) / 48.0
                    u, v = rx * scale * np.cos(t), ry * scale * np.sin(t)
                    pts.append((x + u * c - v * s + ox, y + u * s + v * c + oy))
                d.line(pts, fill=int(255 * a), width=2)
    lin = mix(lin, wrapped_mask(w, h, draw_rings, blur=1.0), (120, 90, 40))
    lin *= grain(rng, h, w, 0.6, 0.015)[..., None]
    return T.to_srgb(match_mean(lin, ROOM_TARGET["ceil_plaster"][g], sat=0.9, warm=0.85))


def room_textures():
    out = {}
    for g in range(4):
        out[f"wall_drywall_{g}"] = (lambda g=g: room_drywall(g, True))
        out[f"wall_paint_{g}"] = (lambda g=g: room_drywall(g, False))
        out[f"wall_concrete_{g}"] = (lambda g=g: room_wall_concrete(g))
        out[f"wall_brick_{g}"] = (lambda g=g: room_brick(g))
        out[f"wall_tile_{g}"] = (lambda g=g: room_tile(g, False))
        out[f"floor_concrete_{g}"] = (lambda g=g: room_floor_concrete(g))
        out[f"floor_office_{g}"] = (lambda g=g: room_floor_office(g))
        out[f"floor_tile_{g}"] = (lambda g=g: room_tile(g, True))
        out[f"ceil_slab_{g}"] = (lambda g=g: room_ceil_slab(g))
        out[f"ceil_plaster_{g}"] = (lambda g=g: room_ceil_plaster(g))
    return out


TEXTURES = {"view": view, "glass": glass, "panel": panel, "ashlar": ashlar, "poured": poured, "formwork": formwork, "deck": deck, "stone": stone, "factory": factory, "ribbed": ribbed, "interior": interior,
            "paper": paper, "carpet": carpet, "acoustic": acoustic, "plaster": plaster, "concrete": concrete, "concrete_floor": concrete_floor,
            "shotcrete": shotcrete, "shotcrete_grain": shotcrete_grain, "twotone": twotone, "liner": liner, "steel": steel, "granite": granite, "steel_grain": steel_grain,
            "station_brick": station_brick}

ROOM_TEXTURES = room_textures()
TEXTURES.update(ROOM_TEXTURES)


def pictures():
    """The pictures the rooms' framed photographs and paintings show: old
    photographs and paintings (CC0, the Rijksmuseum via Commons), each in its
    cell of one atlas, ungraded (pictures.py; the game ages each print)."""
    import pictures as PIC
    return PIC.build(SOURCES, CACHE, fetch, sha1)


TEXTURES["pictures"] = pictures


def main():
    write = "--write" in sys.argv
    only = None
    if "--only" in sys.argv:
        only = sys.argv[sys.argv.index("--only") + 1].split(",")
    os.makedirs(CACHE, exist_ok=True)
    os.makedirs(BUILD, exist_ok=True)
    from PIL import Image
    worst = 0.0
    for name, fn in TEXTURES.items():
        if only and name not in only:
            continue
        tex = fn()
        out = os.path.join(BUILD, name + ".jpg")
        # (the rooms' surfaces decode during a level's build: 4:2:0 there, half the chroma blocks)
        sub = 2 if name in ROOM_TEXTURES else 0
        T.save_jpeg(tex, out, QUALITY, sub)
        T.save_jpeg(T.tile3(tex)[::3, ::3], os.path.join(BUILD, name + "_tiled.jpg"), 85)
        dest = os.path.join(DEST, name + ".jpg")
        if os.path.exists(dest):
            a = np.asarray(Image.open(out), dtype=np.float32)
            b = np.asarray(Image.open(dest), dtype=np.float32)
            diff = float(np.abs(a - b).mean()) if a.shape == b.shape else float("inf")
        else:
            diff = float("inf")
        worst = max(worst, diff)
        print(f"{name}: {tex.shape[1]}x{tex.shape[0]}, {os.path.getsize(out) // 1024} KB, mean sRGB {np.round(tex.reshape(-1, 3).mean(0) * 255, 1)}; differs from the committed file by {diff:.2f} levels")
        if write:
            os.makedirs(DEST, exist_ok=True)
            os.replace(out, dest)
    if not write and worst > 1.0:
        print("some textures differ from the committed ones (a different Pillow, NumPy or SciPy can move them by a level or two); look at target/textures/ and rebuild with --write")


if __name__ == "__main__":
    main()

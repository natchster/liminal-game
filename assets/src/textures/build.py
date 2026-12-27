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
import wear as W  # noqa: E402
from wear import blob_mask, grain, line_mask, match_mean, mix, noise1d, wrapped_mask  # noqa: E402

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
    # (the panel's height a third of the repeat exactly: an integer of pixels
    # is not, and the repeat's last row stood a pixel off its first)
    PW, PH = S // 2, S / 3
    # each form panel a pour of its own
    panel = (yy // PH).clip(0, 2).astype(int) * 2 + (xx // PW).astype(int)
    lin *= np.array([rng.uniform(0.93, 1.07) for _ in range(6)], np.float32)[panel][..., None]
    lin *= (1 + 0.06 * T.smooth_noise(16, S, rng))[..., None]
    # the seams: a dark line, a light fin of grout beside it (each centred on
    # the boundary between two pixels, so the repeat's own seam is one line
    # and not a dark half beside a pale one)
    rough = T.smooth_noise(32, S, rng)
    dx = np.minimum((xx + 0.5) % PW, PW - (xx + 0.5) % PW)
    dy = np.minimum((yy + 0.5) % PH, PH - (yy + 0.5) % PH)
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
    d = np.minimum(np.minimum((yy + 0.5) % (S / 2), S / 2 - (yy + 0.5) % (S / 2)), np.minimum((xx + 0.5) % (S / 2), S / 2 - (xx + 0.5) % (S / 2)))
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
    """The Building's painted steel (X16, `MILESTONES.md` 16; refreshed in the
    materials remake stage 3): light painted rough scratched steel
    (ambientCG Metal016, CC0, seamless), 2 m a repeat. The photograph's own
    light is divided out of it, a third of its colour is kept, and the rest
    is the place's grey-green."""
    img = T.load(ambientcg("Metal016", "Color"))
    img = T.delight(img, 0.05 * img.shape[1], 1.0)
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
# The rooms' walls, floors and ceilings are photographs with the wear of a
# real room over them (`wear.py`: one surface aging in place, grime 0..3,
# each graded to the mean colour of the canvas surface it replaced).

TEXTURES = {"view": view, "glass": glass, "panel": panel, "ashlar": ashlar, "poured": poured, "formwork": formwork, "deck": deck, "stone": stone, "factory": factory, "ribbed": ribbed, "interior": interior,
            "paper": paper, "carpet": carpet, "acoustic": acoustic, "plaster": plaster, "concrete": concrete, "concrete_floor": concrete_floor,
            "shotcrete": shotcrete, "shotcrete_grain": shotcrete_grain, "twotone": twotone, "liner": liner, "steel": steel, "granite": granite, "steel_grain": steel_grain,
            "station_brick": station_brick}

ROOM_TEXTURES = set(W.room_textures())
TEXTURES.update(W.room_textures())
# (the rooms' surfaces decode during a level's build: 4:2:0 there, half the chroma blocks)
SUB420 = set(ROOM_TEXTURES)


# the lobby carpet, the acoustic ceiling tiles, the wallpaper substrate (stage 2)


# ---------------------------------------------------------------------------
# the lobby carpet, the acoustic ceiling tiles, the wallpaper substrate (stage 2)
# ---------------------------------------------------------------------------
# Names: carpet_0..4 (0 clean .. 3 ruined, 4 moss), ceiling_0..4, wallpaper (the
# paper under the wallpapers). Carpet and ceilings are one 4 m repeat at 1024
# px; graded to the old canvas mean colours (target/texture-stats.tsv before
# the remake), so a floor keeps its light.

# The mean sRGB colour (0-255) of the old canvas surface for each variant.
CARPET_TARGET = [(130.55, 112.09, 76.19), (109.98, 92.30, 63.31), (92.58, 77.50, 52.44), (62.62, 51.20, 32.35), (45.88, 55.46, 27.36)]
CEIL_TARGET = [(205.98, 200.22, 182.91), (176.32, 169.73, 152.12), (161.29, 152.98, 132.06), (113.04, 105.46, 89.27), (76.14, 95.67, 59.21)]
CEIL_GRID = [(143, 136, 122), (125, 119, 104), (106, 101, 88), (91, 85, 72), (44, 53, 36)]


def _soft(targets, g):
    """A level's mean brought back toward the aged one (`wear.KEEP`): the
    light fails with the grime, and the marks carry the rest of the wear."""
    if g >= 4:
        return targets[g]
    aged, own = targets[1], targets[g]
    return tuple(a + (o - a) * W.KEEP[g] for a, o in zip(aged, own))


def carpet_target(g):
    return _soft(CARPET_TARGET, g)


def ceil_target(g):
    return _soft(CEIL_TARGET, g)


def carpet_photo(w=1024, h=1024):
    """The lobby carpet's woven photograph (Fabric028), its slow light evened
    and its ribs softened a little before the resize (they are close to the
    pixel pitch at 4 m a repeat)."""
    lin = T.delight(T.load(ambientcg("Fabric028", "Color")), 200, 0.65)
    lin = ndimage.gaussian_filter(lin, (0.35, 0.35, 0), mode="wrap")
    return np.clip(T.resize(lin, w, h), 0.0, 1.0)


def carpet_tex(g):
    """The lobby carpet (0 clean, 1 aged, 2 dirty, 3 ruined, 4 moss), one 4 m
    repeat: its woven photograph from one stream, the same at every level,
    and its wear from another laid in a fixed order (`wear.py`), so a dirtier
    carpet holds every mark of the cleaner one (`docs/research/wear.md`).
    Aged: the pile laid by traffic in broad patches that take the light
    differently, the first mats, the seams of the tiles dark with the dust
    the pile filtered. Dirty: soil driven in, ring stains where drops dried,
    a damp patch with the line where it dried. Ruined: worn through to the
    backing in a patch, torn spots, a burn. The moss (4) keeps its own look.
    Graded to the old carpet's mean colour."""
    rb = np.random.default_rng(2070)
    rw = np.random.default_rng(3070)
    h = w = 1024
    gf = float(min(g, 3))
    lin = T.to_lin(carpet_photo(w, h))
    lin *= grain(rb, h, w, 0.55, 0.025)[..., None]
    # ---- the wear, in a fixed order: each level keeps the last one's marks
    # the pile laid by traffic: broad patches lighter one way, darker the other
    for k in range(6):
        cx, cy, r = rw.uniform(0, w), rw.uniform(0, h), rw.uniform(120, 320)
        m = blob_mask(h, w, [(cx, cy, r, r * rw.uniform(0.5, 0.9), rw.uniform(0, 3.14), 1.0, 1.0)])
        lin *= (1 + (1 if k % 2 == 0 else -1) * (0.03 + 0.035 * gf) * m)[..., None]
    # matted traffic paths: the first three always, three more when aged, three when dirty
    mats = [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(120, 280), rw.uniform(70, 170), rw.uniform(0, 3.14), 1.0) for _ in range(9)]
    lin = mix(lin, blob_mask(h, w, mats[:3]) * (0.14 + 0.03 * gf), (50, 42, 28))
    if g >= 1:
        lin = mix(lin, blob_mask(h, w, mats[3:6]) * (0.14 + 0.03 * (gf - 1)), (50, 42, 28))
        # the seams of the 50 cm tiles: the dust the pile filtered, darker with the years
        seam = np.maximum(line_mask(w, [k * w / 8.0 for k in range(8)], 2.2)[None, :], line_mask(h, [k * h / 8.0 for k in range(8)], 2.2)[:, None]).astype(np.float32)
        lin = mix(lin, seam * (0.22 + 0.14 * gf), (20, 16, 10))
        # the first ring stain where a drop dried
        f, r = W.ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(14, 30))
        lin = mix(lin, f * 0.12, (80, 56, 30))
        lin = mix(lin, r * 0.3, (50, 34, 16))
    # moist stains: the first of a fixed sequence always, more when dirty
    lin = mix(lin, W.blobs_fixed(h, w, rw, 65, size=(14, 104), size2=(10, 60), amp=(0.08, 0.14), take=int(20 + 15 * gf)), (28, 20, 6))
    if g >= 2:
        lin = mix(lin, blob_mask(h, w, mats[6:9]) * 0.2, (50, 42, 28))
        for k in range(2):
            f, r = W.ring_stain(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(20, 44), rings=(1.0, 0.72, 0.5))
            lin = mix(lin, f * 0.14, (80, 56, 30))
            lin = mix(lin, r * 0.32, (50, 34, 16))
        # a damp patch darker, with the line where it dried
        cx, cy, r = rw.uniform(0, w), rw.uniform(0, h), rw.uniform(90, 180)
        lin = mix(lin, blob_mask(h, w, [(cx, cy, r, r * 0.75, rw.uniform(0, 3.14), 1.0, 1.0)]) * 0.2, (30, 24, 12))
        f, rim = W.ring_stain(h, w, rw, cx, cy, r * 0.9, rings=(1.0,))
        lin = mix(lin, rim * 0.2, (60, 44, 20))
    if g >= 3:
        # worn through to the backing: dark brown, a pale fringe of frayed pile
        inside, edge, _ = W.island(h, w, rw, rw.uniform(0, w), rw.uniform(0, h), rw.uniform(30, 60), amp=(0.2, 0.4))
        lin = mix(lin, np.roll(edge, 3, axis=0) * (1 - inside) * 0.5, (130, 118, 96))
        lin = lin * (1 - inside[..., None]) + T.to_lin(np.array([78, 62, 44], np.float32) / 255.0) * grain(rw, h, w, 1.0, 0.12)[..., None] * inside[..., None]
        lin = mix(lin, edge * 0.4, (24, 20, 14))
        # torn/curling spots
        torn = []
        for _ in range(4):
            cx, cy = rw.uniform(0, w), rw.uniform(0, h)
            pts = []
            for q in range(8):
                ang = (q / 8.0) * 2.0 * np.pi + rw.uniform(-0.4, 0.4)
                r = rw.uniform(12, 30)
                pts.append((cx + np.cos(ang) * r, cy + np.sin(ang) * r))
            torn.append(pts)

        def draw_torn(d, ox, oy):
            for pts in torn:
                d.polygon([(x + ox, y + oy) for x, y in pts], fill=int(255 * 0.55))

        lin = mix(lin, wrapped_mask(w, h, draw_torn, blur=0.8), (120, 95, 55))
        # a burn: a black spot, a brown halo
        bx, by = rw.uniform(0, w), rw.uniform(0, h)
        scorch = blob_mask(h, w, [(bx, by, 18, 16, rw.uniform(0, 3.14), 0.55, 1.4)]) * np.clip(0.6 + 0.8 * T.smooth_noise(64, w, rw), 0, 1)
        lin = mix(lin, scorch, (70, 50, 24))
        lin = mix(lin, blob_mask(h, w, [(bx, by, 5, 4, 0.0, 0.9, 1.6)]), (12, 10, 8))
    if g >= 4:
        # moss thick over the carpet, in fuzzy green patches
        low = T.smooth_noise(6, w, rb)
        lin = mix(lin, np.clip(0.5 + 0.5 * low, 0.0, 1.0) * 0.55, (58, 78, 40))
        moss = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(60, 200), rb.uniform(60, 200), rb.uniform(0, 3.14), 1.0) for _ in range(20)]
        lin = mix(lin, blob_mask(h, w, moss) * 0.5, (40, 70, 25))
        specks = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(1.6, 4.0), rb.uniform(1.6, 4.0), rb.uniform(0.2, 0.5)) for _ in range(1200)]

        def draw_specks(d, ox, oy):
            for x, y, sw, sh, a in specks:
                d.rectangle([x + ox, y + oy, x + sw + ox, y + sh + oy], fill=int(255 * a))

        lin = mix(lin, wrapped_mask(w, h, draw_specks), (48, 84, 34))
        puddles = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(40, 120), rb.uniform(40, 120), rb.uniform(0, 3.14), 0.7) for _ in range(3)]
        lin = mix(lin, blob_mask(h, w, puddles), (10, 20, 15))
    lin *= grain(rb, h, w, 0.55, 0.025)[..., None]
    return T.to_srgb(match_mean(lin, carpet_target(g), sat=1.0 if g == 4 else 0.95, warm=1.0 if g == 4 else 0.85))


_CEIL_FACES = []


def ceiling_faces():
    """Three colour faces of the mineral-fibre tiles of the Commons Soviet
    dropped ceiling (ussr_ceiling), each cut well inside its T-bars, its slow
    light divided out, 160 px square."""
    if _CEIL_FACES:
        return _CEIL_FACES
    src = T.load(commons("ussr_ceiling"))
    crops = ((1720, 290, 2020, 480), (1060, 305, 1370, 470), (420, 570, 780, 740))
    for x0, y0, x1, y1 in crops:
        # (inset a little: the tile's edge must not bring its T-bar in)
        sx, sy = (x1 - x0) * 0.07, (y1 - y0) * 0.09
        c = src[int(y0 + sy):int(y1 - sy), int(x0 + sx):int(x1 - sx)]
        lin = np.clip(T.to_lin(c), 0.0, 1.0)
        L = T.lum(lin)
        smooth = ndimage.gaussian_filter(L, 14.0, mode="nearest")
        lin_d = lin / np.maximum(smooth[..., None], 1e-4) * float(smooth.mean())
        f = np.clip(T.to_srgb(np.clip(lin_d, 0.0, 1.0)), 0.0, 1.0)
        _CEIL_FACES.append(np.clip(T.resize(f, 160, 160), 0.0, 1.0))
    return _CEIL_FACES


def drip_point(lin, h, w, rng, cx, cy):
    """Where the water came through: a dark core, a brown ring round it where
    the first water dried, a fainter one further out."""
    f, rims = W.ring_stain(h, w, rng, cx, cy, rng.uniform(10, 16), rings=(1.0, 0.6), rim_w=0.14)
    lin = mix(lin, f * 0.5, (40, 28, 12))
    lin = mix(lin, rims * 0.3, (90, 60, 22))
    return lin


def ceiling_tex(g):
    """Acoustic dropped ceiling (0 clean, 1 aged, 2 dirty, 3 ruined, 4 moss),
    6 x 6 tiles on the T-bar grid (a cell 0.67 m at the 4 m repeat): the
    photographed mineral-fibre faces turned and toned a tile at a time, the
    T-bars and their shadow. One ceiling aging in place (`wear.py`): the tiles
    from one stream, the same at every level, the wear from another, each
    level holding the last one's marks. Aged: dust in the grid, the first
    stains with their rims, some tiles yellowed. Dirty: more stains with
    older rims inside, a drip point, mould round one and in the grid, cracks
    from a bar. Ruined: a missing tile on a pipe, holes, many-rimmed stains,
    heavy mould. The moss (4) keeps its own look. Graded to the old ceiling's
    mean colour."""
    rb = np.random.default_rng(2310)
    rw = np.random.default_rng(3310)
    h = w = 1024
    n = 6
    gf = float(min(g, 3))
    faces = ceiling_faces()
    bx = [int(round(k * w / n)) for k in range(n + 1)]
    lin = np.zeros((h, w, 3), np.float32)
    # the tile faces: a row of cells spans (r - 0.5) .. (r + 0.5) of a cell
    # (the horizontal bars sit half a cell off the edge); each its own face,
    # turn and tone, the same tiles at every level
    cells = []
    for c in range(n):
        x0, x1 = bx[c], bx[c + 1]
        cw = x1 - x0
        for r in range(n):
            y0 = int(round((r - 0.5) * h / n))
            y1 = int(round((r + 0.5) * h / n))
            ch = y1 - y0
            fi = int(rb.integers(len(faces))) if rb.random() < 0.15 else 1 + int(rb.integers(len(faces) - 1))
            f = np.rot90(faces[fi], int(rb.integers(4)))
            if rb.random() < 0.5:
                f = np.fliplr(f)
            tone = 1.0 - rb.uniform(0.01, 0.05) * 0.7
            cast = 1.0 + rb.uniform(-0.018, 0.018, 3).astype(np.float32)
            cells.append((x0, x1, y0, y1, T.to_lin(np.clip(T.resize(np.ascontiguousarray(f), cw, ch), 0.0, 1.0)) * tone * cast))
    for (x0, x1, y0, y1, fl) in cells:
        ys = np.arange(y0, y1) % h
        lin[np.ix_(ys, np.arange(x0, x1))] = fl
    if g == 4:
        # moss all over the tiles
        low = T.smooth_noise(8, w, rb)
        lin = mix(lin, np.clip(0.6 + 0.4 * low, 0.0, 1.0), (74, 92, 54))
    # the T-bar grid: 6 px bars at 1024 (3 px at 512) and their 2 px shadow
    barm = np.zeros((h, w), np.float32)
    shm = np.zeros((h, w), np.float32)
    for k in range(n):
        x = bx[k]
        for xx in range(x - 3, x + 3):
            barm[:, xx % w] = 1.0
        for xx in range(x + 3, x + 5):
            shm[:, xx % w] = 1.0
        if k == 0:
            for xx in range(w - 5, w - 3):
                shm[:, xx] = 1.0
        y = int(round((k + 0.5) * h / n))
        for yy in range(y - 3, y + 3):
            barm[yy % h, :] = 1.0
        for yy in range(y + 3, y + 5):
            shm[yy % h, :] = 1.0
    lin *= (1.0 - 0.22 * shm)[..., None]
    lin = mix(lin, barm, CEIL_GRID[g])
    # ---- the wear, in a fixed order: each level keeps the last one's marks
    # the stains of leaks: a rim where the water dried, older rims inside, a drip point
    stains = [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(64, 170)) for _ in range(6)]
    n_stains = [0, 2, 4, 6, 0][g]
    for k, (cx, cy, r) in enumerate(stains[:n_stains]):
        f, rims = W.ring_stain(h, w, rw, cx, cy, r, rings=(1.0, 0.74, 0.52, 0.34)[: 2 + (k % 3)], rim_w=0.07)
        lin = mix(lin, f * (0.16 + 0.03 * gf), (120, 80, 30) if k % 2 else (150, 110, 44))
        lin = mix(lin, rims * (0.2 + 0.04 * gf), (90, 60, 22))
    if g >= 1:
        # dust in the grid and on the bars' edges; some tiles yellowed
        lin = mix(lin, shm * 0.2 * gf, (60, 50, 32))
        lin = mix(lin, barm * 0.16 * gf, (40, 36, 28))
        yel = W.blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(120, 260), rw.uniform(100, 200), rw.uniform(0, 3.14), 1.0) for _ in range(3)]) * 0.08 * gf
        L = T.lum(lin)[..., None]
        lin = L + (lin - L) * (1 - yel[..., None]) + yel[..., None] * T.to_lin(np.array([1.0, 0.9, 0.7], np.float32)) * L
        # the first stain's drip point
        cx, cy, _ = stains[0]
        lin = drip_point(lin, h, w, rw, cx, cy)
    if g >= 2:
        cx, cy, _ = stains[1]
        lin = drip_point(lin, h, w, rw, cx, cy)
        # mould round one stain and in the grid's corners
        mould = W.blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(6, 18), rw.uniform(5, 14), rw.uniform(0, 3), 1.0) for _ in range(12)]) * np.clip(T.smooth_noise(12, w, rw) + 0.3, 0, 1)
        lin = mix(lin, mould * (0.3 + 0.15 * (gf - 2)), (36, 42, 24))
        # hairline cracks from a bar
        for k in range(2):
            x0 = bx[int(rw.integers(1, n))] + rw.normal(0, 2)
            lin = mix(lin, W.cracks(h, w, rw, 1, lambda r, kk, x0=x0: (x0, r.uniform(0, h)), step=60, turns=8, width=1.4, alpha=0.4) * (1 - barm), (40, 34, 26))
    # grime: small dark ellipses, the first of a fixed sequence always
    lin = mix(lin, W.blobs_fixed(h, w, rw, 90, size=(12, 104), size2=(8, 60), amp=(0.05, 0.16), take=[6, 40, 60, 90][min(g, 3)]), (28, 20, 6))
    if g >= 3:
        # a missing tile: the dark behind it, a pipe across (never the edge cells)
        tx = int(rw.integers(1, 5))
        ty = int(rw.integers(1, 4))
        x0, x1 = bx[tx] + 4, bx[tx + 1] - 4
        y0 = int(round((ty - 0.5) * h / n)) + 4
        y1 = int(round((ty + 0.5) * h / n)) - 4
        ys = np.arange(y0, y1) % h
        xs = np.arange(x0, x1)
        # the plenum behind: near dark, a little of the slab's grey; the tiles
        # round the opening stained where the water came through
        lin[np.ix_(ys, xs)] *= 0.3
        lin = mix(lin, blob_mask(h, w, [((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) * 0.9, (y1 - y0) * 0.9, 0.0, 1.0, 1.2)]) * 0.3, (110, 80, 36))
        lin[np.ix_(ys, xs)] *= 0.7
        py = y0 + int((y1 - y0) * 0.35)
        pipe = T.to_lin(np.array([80, 70, 55], np.float32) / 255.0) * 0.7
        lin[np.ix_(np.arange(py - 3, py + 3) % h, xs)] = pipe
        # dark round holes
        for _ in range(3):
            cx, cy = rw.uniform(60, w - 60), rw.uniform(60, h - 60)
            r = rw.uniform(32, 68)
            lin = mix(lin, blob_mask(h, w, [(cx, cy, r, r, 0.0, 1.0, 1.2)]) * 0.9, (0, 0, 0))
        mould = W.blob_mask(h, w, [(rw.uniform(0, w), rw.uniform(0, h), rw.uniform(8, 22), rw.uniform(6, 16), rw.uniform(0, 3), 1.0) for _ in range(18)]) * np.clip(T.smooth_noise(12, w, rw) + 0.4, 0, 1)
        lin = mix(lin, mould * 0.5, (36, 42, 24))
    if g >= 4:
        # green fuzzy patches and dark hanging drip spots
        green = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(60, 180), rb.uniform(60, 180), rb.uniform(0, 3.14), 0.6) for _ in range(40)]
        for _ in range(3):
            col = (int(rb.integers(40, 70)), int(rb.integers(70, 100)), int(rb.integers(25, 55)))
            lin = mix(lin, blob_mask(h, w, green) * 0.33, col)
        specks = [(rb.uniform(0, w), rb.uniform(0, h), rb.uniform(1.4, 3.6), rb.uniform(1.4, 3.6), rb.uniform(0.15, 0.45)) for _ in range(1400)]

        def draw_specks(d, ox, oy):
            for x, y, sw, sh, a in specks:
                d.rectangle([x + ox, y + oy, x + sw + ox, y + sh + oy], fill=int(255 * a))

        lin = mix(lin, wrapped_mask(w, h, draw_specks), (48, 84, 34))
        drips = [(rb.uniform(0, w), rb.uniform(h * 0.6, h), rb.uniform(12, 28), rw.uniform(12, 28), 0.0, 0.7) for _ in range(15)]
        lin = mix(lin, blob_mask(h, w, drips), (0, 0, 0))
    lin *= grain(rb, h, w, 0.6, 0.02)[..., None]
    return T.to_srgb(match_mean(lin, ceil_target(g), sat=1.0 if g == 4 else 0.9, warm=1.0 if g == 4 else 0.85))


def wallpaper_paper():
    """The paper under the rooms' wallpapers: Wallpaper002A woodchip paper's
    relief (its slow light divided out), a neutral grey tile (mean 0.5) that
    the wallpaper canvas lays over its paint with overlay."""
    lin = T.to_lin(T.load(ambientcg("Wallpaper002A", "Color")))
    L = T.lum(lin)
    g = L - ndimage.gaussian_filter(L, 12.0, mode="wrap")
    g = T.resize(np.repeat(g[..., None], 3, -1), 512, 512)[..., 0]
    g = g / (g.std() + 1e-6)
    v = np.clip(0.5 + 0.11 * g, 0.0, 1.0)
    return np.repeat(v[..., None], 3, -1).astype(np.float32)


LOBBY_TEXTURES = {"wallpaper": wallpaper_paper}
for _g in range(5):
    LOBBY_TEXTURES[f"carpet_{_g}"] = (lambda g=_g: carpet_tex(g))
    LOBBY_TEXTURES[f"ceiling_{_g}"] = (lambda g=_g: ceiling_tex(g))
TEXTURES.update(LOBBY_TEXTURES)
SUB420 = set(ROOM_TEXTURES) | {f"carpet_{g}" for g in range(5)} | {f"ceiling_{g}" for g in range(5)}


# ------------------------------------------------------ shared materials ---
# The props' and facilities' shared materials (visuals::textures): painted
# steel, work wood, murky water. 512 px, each a CC0 photograph with the wear
# of the real thing over it, graded to the mean sRGB colour of the 128 px
# canvas it replaces (PAINTED_STEEL_TARGET, WORK_WOOD_TARGET,
# MURKY_WATER_TARGET), so every prop keeps its light. Clamp (not repeating)
# for the steel and the wood, repeating for the water.

PAINTED_STEEL_TARGET = (205.87, 205.57, 203.51)
WORK_WOOD_TARGET = (67.60, 52.41, 30.28)
MURKY_WATER_TARGET = (95.60, 109.22, 94.95)
SHARED = 512


def _soft_ellipses(h, w, blobs, wrap=False):
    """Alpha-over Gaussian ellipses: (cx, cy, rx, ry, rot, alpha)."""
    m = np.zeros((h, w), np.float32)
    yy = np.arange(h)[:, None].astype(np.float32)
    xx = np.arange(w)[None, :].astype(np.float32)
    for cx, cy, rx, ry, rot, a in blobs:
        dx = xx - cx
        dy = yy - cy
        if wrap:
            dx -= w * np.round(dx / w)
            dy -= h * np.round(dy / h)
        c, s = np.cos(rot), np.sin(rot)
        u = (dx * c + dy * s) / rx
        v = (-dx * s + dy * c) / ry
        k = np.exp(-(u * u + v * v) * 2.2)
        m = m + (1 - m) * a * k
    return m


def _grey_mask(w, h, draw, blur=0.0, wrap=False):
    """A grey mask drawn by draw(image_draw, ox, oy), optionally at the nine
    wrapped copies (a repeating texture), blurred a little."""
    from PIL import Image as _I, ImageDraw as _D, ImageFilter as _F
    im = _I.new("L", (w, h), 0)
    d = _D.Draw(im)
    if wrap:
        for ox in (-w, 0, w):
            for oy in (-h, 0, h):
                draw(d, ox, oy)
    else:
        draw(d, 0, 0)
    if blur:
        im = im.filter(_F.GaussianBlur(blur))
    return np.asarray(im, np.float32) / 255.0


def painted_steel():
    """The shared painted-steel enamel: ambientCG Metal016 (light painted,
    rough, scratched steel), its slow light divided out, a third of its colour
    kept so a coat's tint is the coat's; over it the roller's laps, soft dark
    blotches, a few hairline scratches, the light at the top edge, grime of
    the floor at the foot, rust runs down from the fastenings and peels of the
    coat at the low edges, graded to the old canvas's mean (205.9, 205.6,
    203.5). Clamp: a prop's face maps it once."""
    W = H = SHARED
    S = 4.0  # the old canvas was 128 px: the marks keep their proportions
    rng = np.random.default_rng(1601)
    img = T.delight(T.load(ambientcg("Metal016", "Color")), 120.0, 1.0)
    img = np.clip(T.resize(img, W, H), 0.0, 1.0)
    lin = match_mean(T.to_lin(img), PAINTED_STEEL_TARGET, sat=0.35, warm=0.9)
    # the roller's laps
    col = noise1d(96, W, rng)
    lin *= (1.0 + 0.016 * col[None, :])[..., None]
    # soft dark blotches
    blots = [(rng.uniform(0, W), rng.uniform(0, H), (20 + rng.uniform(0, 40)) * S, (12 + rng.uniform(0, 24)) * S, rng.uniform(0, np.pi), 0.04 + rng.uniform(0, 0.05)) for _ in range(9)]
    lin = mix(lin, _soft_ellipses(H, W, blots), (40, 40, 36))
    # a few hairline scratches through to the primer
    def scratches(d, ox, oy):
        for _ in range(11):
            x = rng.uniform(0, W)
            y = H * (0.3 + rng.uniform(0, 0.65))
            dx, dy = rng.uniform(-14, 14) * S, rng.uniform(-5, 5) * S
            d.line([(x - dx + ox, y - dy + oy), (x + dx + ox, y + dy + oy)], fill=int(255 * (0.45 + rng.uniform(0, 0.4))), width=int(0.6 + rng.uniform(0, 0.8) * 2))
    lin = mix(lin, _grey_mask(W, H, scratches, blur=0.7), (250, 250, 246))
    # the top edge catches the light
    lin *= (1.0 + 0.05 * np.exp(-np.arange(H, dtype=np.float32)[:, None] / 6.0) * np.ones((1, W), np.float32))[..., None]
    # grime of the floor at the foot
    gr = []
    for _ in range(80):
        x = rng.uniform(0, W)
        y = H - rng.uniform(0, 1) ** 2 * H * 0.6
        rx = (2 + rng.uniform(0, 8)) * S
        gr.append((x, y, rx, rx * 0.5, rng.uniform(0, np.pi), 0.06 + rng.uniform(0, 0.12)))
    lin = mix(lin, _soft_ellipses(H, W, gr), (20, 18, 12))
    # rust runs down from the fastenings
    yy = np.arange(H)[:, None].astype(np.float32)
    xx = np.arange(W)[None, :].astype(np.float32)
    rm = np.zeros((H, W), np.float32)
    bolts = []
    for _ in range(7):
        x = rng.uniform(0, W)
        y = H * (0.15 + rng.uniform(0, 0.5))
        ln = (8 + rng.uniform(0, 46)) * S
        run = np.exp(-((xx - x) / (1.1 * S)) ** 2) * np.clip(1.0 - (yy - y) / ln, 0.0, 1.0) * (yy >= y) * 0.5
        rm = rm + (1 - rm) * run
        bolts.append((x, y, 1.3 * S, 1.3 * S, 0.0, 0.85))
    lin = mix(lin, rm, (120, 62, 22))
    lin = mix(lin, _soft_ellipses(H, W, bolts), (52, 44, 34))
    # the coat peels at the low edges: small irregular flakes, a dark rim first
    def flake_draw(seed, grow, alpha):
        rr = np.random.default_rng(seed)

        def f(d, ox, oy):
            for _ in range(4):
                x = rr.uniform(0, W)
                y = H - rr.uniform(0, 1) * H * 0.14
                r = rr.uniform(1.6, 4.4) * S
                rot = rr.uniform(0, np.pi)
                pts = []
                for k in range(14):
                    th = k / 14.0 * 2.0 * np.pi
                    rad = r * rr.uniform(0.72, 1.22) + grow
                    px = x + np.cos(th) * rad * np.cos(rot) - np.sin(th) * rad * 0.7 * np.sin(rot)
                    py = y + np.cos(th) * rad * np.sin(rot) + np.sin(th) * rad * 0.7 * np.cos(rot)
                    pts.append((px + ox, py + oy))
                d.polygon(pts, fill=int(255 * alpha))

        return f
    lin = mix(lin, _grey_mask(W, H, flake_draw(1602, 3.0, 0.4), blur=0.7), (30, 26, 20))
    lin = mix(lin, _grey_mask(W, H, flake_draw(1603, 0.0, 0.55), blur=0.7), (228, 230, 228))
    lin = match_mean(lin, PAINTED_STEEL_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(lin)


def work_wood():
    """The shared work wood: ambientCG Wood051 (dark brown hardwood, its
    grain along the image's length), its slow light divided out, graded to
    the old canvas's mean (67.6, 52.4, 30.3); over it tight wandering grain
    streaks, broader figure bands, the saw's faint cross arcs and the grime
    of hands along the middle edges. Clamp: a face maps it once."""
    W = H = SHARED
    S = 4.0
    rng = np.random.default_rng(2451)
    img = T.delight(T.load(ambientcg("Wood051", "Color")), 120.0, 1.0)
    img = np.clip(T.resize(img, W, H), 0.0, 1.0)
    lin = match_mean(T.to_lin(img), WORK_WOOD_TARGET, sat=0.85, warm=0.85)
    # tight grain streaks wandering a little
    def grain_lines(d, ox, oy):
        for _ in range(72):
            y = rng.uniform(0, H)
            a = rng.uniform(0.08, 0.20)
            wd = int(1.2 + rng.uniform(0, 1.8))
            pts = [(x + ox, y + np.sin(x * 0.012 + y * 0.05) * 3.0 * S * 0.5 + oy) for x in range(0, W + 8, 8)]
            d.line(pts, fill=int(255 * a), width=wd)
    lin = mix(lin, _grey_mask(W, H, grain_lines, blur=0.8), (28, 20, 10))
    # figure: broader bands of denser grain
    yy = np.arange(H)[:, None].astype(np.float32)
    bm = np.zeros((H, W), np.float32)
    for _ in range(5):
        y = rng.uniform(0, H)
        bm = np.maximum(bm, np.exp(-((yy - y) / (3.0 * S)) ** 2) * 0.14 * np.ones((1, W), np.float32))
    lin = mix(lin, bm, (96, 74, 44))
    # the saw's faint cross arcs
    def saw(d, ox, oy):
        for x in range(0, W, int(28 * S)):
            d.arc([x + 14 * S - H * 1.2 + ox, -8 - H * 1.2 + oy, x + 14 * S + H * 1.2 + ox, -8 + H * 1.2 + oy], 30, 75, fill=int(255 * 0.10), width=2)
    lin = mix(lin, _grey_mask(W, H, saw, blur=0.6), (140, 116, 80))
    # the grime of hands along the middle edges
    yn = np.arange(H, dtype=np.float32)[:, None] / H
    gm = 0.22 * np.clip(1 - np.minimum(yn, 1 - yn) / 0.35, 0, 1) ** 1.5 * np.ones((1, W), np.float32)
    lin = mix(lin, gm, (16, 12, 8))
    lin = match_mean(lin, WORK_WOOD_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(lin)


def murky_water():
    """Murky tank water, repeating: the glint-free top of the Commons
    Wasser1 photograph (dark rippling water from above), its slow light
    divided out, quilted seamless from patches of itself, graded to the old
    canvas's mean (95.6, 109.2, 95.0); over it the soft light and dark arcs
    of ripples that came and stopped and the dust that settles on still
    water."""
    W = H = SHARED
    rng = np.random.default_rng(3401)
    src = T.load(commons("wasser"))
    crop = src[0:1200, 0:1200]
    img = T.delight(crop, 160.0, 1.0)
    img = np.clip(T.resize(img, 1024, 1024), 0.0, 1.0)
    pool = [img[y:y + 384, x:x + 384] for y in range(0, 640, 128) for x in range(0, 640, 128)]
    q = T.quilt(pool, W, H, 128, 40, np.random.default_rng(3402), tries=160, tol=0.5)
    lin = match_mean(T.to_lin(np.clip(q, 0.0, 1.0)), MURKY_WATER_TARGET, sat=0.28, warm=1.0)
    # ripples that came and stopped: soft light and dark arcs (wrapped)
    def arcs(seed, n, lo, hi):
        rr = np.random.default_rng(seed)

        def f(d, ox, oy):
            for _ in range(n):
                x = rr.uniform(0, W)
                y = rr.uniform(0, H)
                r = 32 + rr.uniform(0, 108)
                a = rr.uniform(0, np.pi)
                ry = r * (0.3 + rr.uniform(0, 0.4))
                d.arc([x - r + ox, y - ry + oy, x + r + ox, y + ry + oy], np.degrees(a), np.degrees(a) + 120 + rr.uniform(0, 110), fill=int(255 * (lo + rr.uniform(0, hi - lo))), width=int(2 + rr.uniform(0, 5)))

        return _grey_mask(W, H, f, blur=2.0, wrap=True)
    lin = mix(lin, arcs(3403, 20, 0.05, 0.13), (210, 222, 214))
    lin = mix(lin, arcs(3404, 16, 0.05, 0.12), (20, 28, 22))
    # dust on still water: fine specks
    def dust(d, ox, oy):
        for _ in range(900):
            d.point((rng.uniform(0, W) + ox, rng.uniform(0, H) + oy), fill=int(255 * (0.04 + rng.uniform(0, 0.05))))
    lin = mix(lin, _grey_mask(W, H, dust, blur=0.5, wrap=True), (150, 160, 150))
    lin = match_mean(lin, MURKY_WATER_TARGET, sat=1.0, warm=0.6)
    return T.to_srgb(lin)




# -------------------------------------------- pool room tiles and kraft ---
# The pool room's tiled bottom, side walls and curb (core_props::tail,
# visuals::photo::pool_*_tex) and the shared corrugated kraft board of the
# cardboard boxes (visuals::textures::corrugated_kraft). The pool keeps the
# old canvases' grids and sizes so its tiles stay the size they were: the
# bottom 4 x 4 aqua tiles at 512 px (1.5 m a repeat), the walls 4 x 4 at
# 256 px (0.7 m a repeat) and the curb 4 x 4 pale tiles at 128 px (0.3 m a
# repeat). Their faces are CC0 photographs laid a tile at a time, turned and
# toned, in a procedural grout bed (Tiles132B's 144 aqua tiles for the bottom
# and walls, Tiles141's pale tiles for the curb); the depth mark "3 FT" stays
# stencilled on the bottom's first tile. Graded to the old canvases' mean
# colours so the pool keeps its light.

POOL_BOTTOM_TARGET = (58.04, 115.55, 141.49)
POOL_WALL_TARGET = (98.41, 146.63, 165.51)
POOL_CURB_TARGET = (212.49, 206.70, 179.81)
CORRUGATED_KRAFT_TARGET = (148.84, 115.56, 72.40)

_POOL_FACES = []


def pool_faces():
    """The 144 glazed aqua pool tile faces of Tiles132B (12 x 12 a repeat),
    cut inside their grout, each its own light divided out, 128 px square."""
    if _POOL_FACES:
        return _POOL_FACES
    img = T.load(ambientcg("Tiles132B", "Color"))
    hh, ww = img.shape[:2]
    L = T.lum(T.to_lin(img))
    pitch = ww / 12.0

    def phase(prof):
        bins = int(round(pitch))
        fold = np.zeros(bins, np.float64)
        for i, v in enumerate(prof):
            fold[int(((i % pitch) / pitch) * bins) % bins] += v
        return (int(np.argmin(ndimage.gaussian_filter1d(fold, 2.0))) + 0.5) / bins * pitch

    ox, oy = phase(L.mean(0)), phase(L.mean(1))
    for r in range(12):
        for c in range(12):
            x0 = int(round(ox + (c + 0.12) * pitch))
            x1 = int(round(ox + (c + 0.88) * pitch))
            y0 = int(round(oy + (r + 0.12) * pitch))
            y1 = int(round(oy + (r + 0.88) * pitch))
            xs = np.arange(x0, x1) % ww
            ys = np.arange(y0, y1) % hh
            f = np.clip(T.resize(img[np.ix_(ys, xs)], 128, 128), 0.0, 1.0)
            f = T.delight(f, 40, 0.5)
            # (the cracked, rusted and stained tiles are left out: the pool's
            # bed repeats, and a distinct blemish would repeat with it)
            if float(((f[..., 0] - f[..., 2]) * 255.0).max()) > 0.0:
                continue
            m = f.reshape(-1, 3).mean(0, keepdims=True)
            _POOL_FACES.append(m + (f - m) * 0.82)
    return _POOL_FACES


def _stencil_3ft(w, h):
    """The shallow-end depth mark, "3 FT", in dark paint on the pool's floor:
    a crisp stencilled sans at the place and size the old canvas drew it
    (x 40..87, y 51..67 of 512)."""
    from PIL import Image as _I, ImageDraw as _D
    s = 4
    im = _I.new("L", (w * s, h * s), 0)
    d = _D.Draw(im)

    def rect(x0, y0, x1, y1):
        d.rectangle([int(round(x0 * s)), int(round(y0 * s)), int(round(x1 * s)) - 1, int(round(y1 * s)) - 1], fill=255)

    # 3: the two bowls of a bold rounded three, as one stroked path
    pts = [(41.5, 52.8), (44.0, 52.0), (46.8, 52.2), (49.0, 54.2), (49.3, 56.2), (47.6, 58.2), (45.3, 59.0), (47.8, 59.9), (49.6, 61.8), (49.7, 64.2), (48.0, 66.0), (45.4, 66.6), (42.8, 66.2), (40.9, 65.0)]
    d.line([(int(round(x * s)), int(round(y * s))) for x, y in pts], fill=255, width=int(3.3 * s), joint="curve")
    # F, T: bold stencil bars
    rect(61.0, 51.0, 64.3, 67.8)
    rect(61.0, 51.0, 72.8, 54.2)
    rect(61.0, 58.0, 71.6, 61.1)
    rect(75.0, 51.0, 88.0, 54.2)
    rect(81.2, 51.0, 84.5, 67.8)
    im = im.resize((w, h), _I.LANCZOS)
    return np.asarray(im, np.float32) / 255.0


def _pool_tiles(faces, n, size, gh, grout_c, seed, tone, cast, bevel):
    """A tile bed n x n tiles in a size square, grout lines 2 * gh wide: the
    photograph's faces laid a tile at a time, turned and toned, in the grout
    colour with its grain; returns the linear light, the grout mask and the
    tile interior mask."""
    rb = np.random.default_rng(seed)
    h = w = size
    cell = size // n
    interior = cell - 2 * gh
    lin = np.zeros((h, w, 3), np.float32) + T.to_lin(np.array(grout_c, np.float32) / 255.0)
    lin *= grain(rb, h, w, 1.0, 0.10)[..., None]
    for r in range(n):
        for c in range(n):
            f = faces[int(rb.integers(len(faces)))]
            f = np.rot90(f, int(rb.integers(4)))
            tn = rb.uniform(tone[0], tone[1])
            ct = 1.0 + rb.uniform(-cast, cast, 3).astype(np.float32)
            fl_srgb = T.to_srgb(np.clip(T.to_lin(f) * tn * ct, 0.0, 1.0))
            fl = T.to_lin(np.clip(T.resize(fl_srgb, interior, interior), 0.0, 1.0))
            y0, x0 = r * cell + gh, c * cell + gh
            lin[y0:y0 + interior, x0:x0 + interior] = fl
    yy, xx = np.mgrid[0:h, 0:w]
    mx = np.minimum(xx % cell, cell - 1 - xx % cell)
    my = np.minimum(yy % cell, cell - 1 - yy % cell)
    edge = np.minimum(mx - gh, my - gh).astype(np.float32)
    inside = (edge >= 0).astype(np.float32)
    bev = np.clip(1.0 - np.clip(edge, 0, None) / max(1.5, gh * 1.2), 0, 1) * inside
    lin *= (1.0 - bevel * bev ** 1.5)[..., None]
    grout = (1.0 - inside).astype(np.float32)
    return lin, grout, inside


def pool_bottom():
    """The pool room's tiled bottom (512 px, 1.5 m a repeat, 4 x 4 glazed
    aqua pool tiles): ambientCG Tiles132B's faces in a dark teal grout bed,
    the glaze's pits, dirt and algae in some joints, the "3 FT" depth mark
    stencilled on the shallow-end tile, graded to the old canvas's mean
    colour; repeating."""
    W = H = SHARED
    n, cell, gh = 4, 128, 3
    lin, grout, _inside = _pool_tiles(pool_faces(), n, W, gh, (26, 50, 68), 4201, (0.92, 1.06), 0.035, 0.12)
    rng = np.random.default_rng(4202)

    # the glaze's pits: small dark spots on the faces (old: six a tile)
    def specks(d, ox, oy):
        rr = np.random.default_rng(4203)
        for r in range(n):
            for c in range(n):
                for _ in range(6):
                    x = c * cell + rr.uniform(gh + 2, cell - gh - 6)
                    y = r * cell + rr.uniform(gh + 2, cell - gh - 6)
                    s = rr.uniform(2.0, 4.0)
                    d.rectangle([x + ox, y + oy, x + s + ox, y + s + oy], fill=int(255 * rr.uniform(0.10, 0.22)))
    lin = mix(lin, _grey_mask(W, H, specks, blur=0.5, wrap=True), (0, 20, 30))
    # dirt and algae in the grout
    lin = mix(lin, grout * np.clip(0.35 + 0.5 * T.smooth_noise(18, W, rng), 0, 1) * 0.35, (44, 72, 66))
    # mould at some joints (old: six circles at the crossings)
    rr = np.random.default_rng(4204)
    moulds = []
    for _ in range(6):
        gx = float(int(rr.integers(0, n))) * cell + rr.uniform(-4, 4)
        gy = float(int(rr.integers(0, n))) * cell + rr.uniform(-4, 4)
        r = rr.uniform(7.0, 17.0)
        moulds.append((gx, gy, r * rr.uniform(0.8, 1.25), r * rr.uniform(0.65, 1.05), rr.uniform(0, 3.14), rr.uniform(0.22, 0.42)))
    lin = mix(lin, blob_mask(H, W, moulds) * (0.5 + 0.5 * T.smooth_noise(64, W, rng)), (50, 90, 30))
    # the depth mark
    lin = mix(lin, _stencil_3ft(W, H) * 0.96, (10, 26, 36))
    lin = match_mean(lin, POOL_BOTTOM_TARGET, sat=0.9, warm=0.85)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def pool_wall():
    """The pool room's side walls (256 px, 0.7 m a repeat, 4 x 4 glazed aqua
    tiles): Tiles132B's faces in a dark teal grout bed, dirt and algae in the
    joints, a few faces clouded with limescale, graded to the old canvas's
    mean colour; repeating."""
    W = H = 256
    n, cell, gh = 4, 64, 2
    lin, grout, inside = _pool_tiles(pool_faces(), n, W, gh, (42, 70, 88), 4301, (0.93, 1.06), 0.035, 0.14)
    rw = np.random.default_rng(4302)
    runs = np.repeat(np.repeat(rw.random((n + 1, n + 1)), cell, axis=0), cell, axis=1)[:H, :W]
    dirt = grout * (0.3 + 0.55 * runs) * np.clip(0.5 + 0.5 * T.smooth_noise(16, W, rw), 0, 1)
    lin = mix(lin, dirt * 0.40, (40, 68, 60))
    for _ in range(2):
        r0, c0 = int(rw.integers(0, n)), int(rw.integers(0, n))
        tm = np.zeros((H, W), np.float32)
        tm[r0 * cell + gh:(r0 + 1) * cell - gh, c0 * cell + gh:(c0 + 1) * cell - gh] = 1.0
        cloud = np.clip(0.5 + 0.6 * T.smooth_noise(48, W, rw), 0, 1) * inside
        lin = mix(lin, tm * cloud * 0.055, (214, 230, 232))
    lin = match_mean(lin, POOL_WALL_TARGET, sat=0.88, warm=0.85)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def pool_curb():
    """The pool's perimeter curb (128 px, 0.3 m a repeat, 4 x 4 pale
    ceramic tiles): the rooms' glazed tile photograph (Tiles141) faces in a
    warm grey grout bed, puddle-wet stains on some tiles, graded to the old
    canvas's mean colour; repeating."""
    W = H = 128
    n, cell, gh = 4, 32, 1
    lin, grout, _inside = _pool_tiles(wear.tile_faces(), n, W, gh, (138, 133, 106), 4401, (0.97, 1.03), 0.012, 0.10)
    rw = np.random.default_rng(4402)
    lin = mix(lin, grout * np.clip(0.4 + 0.5 * T.smooth_noise(10, W, rw), 0, 1) * 0.30, (110, 104, 78))
    blobs = [(rw.uniform(0, W), rw.uniform(0, H), rw.uniform(6.0, 14.0), rw.uniform(4.0, 10.0), rw.uniform(0, 3.14), rw.uniform(0.10, 0.25)) for _ in range(6)]
    lin = mix(lin, blob_mask(H, W, blobs), (80, 80, 60))
    lin = match_mean(lin, POOL_CURB_TARGET, sat=0.78, warm=0.9)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def corrugated_kraft():
    """The shared corrugated kraft board for the boxes: ambientCG
    Cardboard004 (plain brown corrugated board: its fibres, dark specks and
    faint flutes), its slow light divided out, under the flute's fine
    vertical ribs, the ghost of torn tape's glue (a paler band and its dark
    edge), scuffs where the board is crushed and the grime tide at the foot,
    graded to the old canvas's mean colour (148.8, 115.6, 72.4); clamped (a
    box's face maps it once)."""
    W = H = SHARED
    rng = np.random.default_rng(4601)
    img = T.delight(T.load(ambientcg("Cardboard004", "Color")), 160.0, 1.0)
    img = np.clip(T.resize(img, W, H), 0.0, 1.0)
    lin = match_mean(T.to_lin(img), CORRUGATED_KRAFT_TARGET, sat=0.62, warm=0.85)
    # the paper's tooth and its slow mottle
    lin *= grain(rng, H, W, 0.8, 0.02)[..., None]
    lin *= (1.0 + 0.03 * T.smooth_noise(18, W, rng))[..., None]
    # the flute's ribs: a fine dark band every 12 px (42 to a face) with a
    # paler crest beside it
    xx = np.arange(W, dtype=np.float32)
    phase = rng.uniform(0.0, 12.0)
    rib = 0.5 + 0.5 * np.cos(2.0 * np.pi * (xx + phase) / 12.0)
    lin *= (1.0 + 0.022 * (rib - 0.5))[None, :, None]

    def rib_lines(d, ox, oy):
        rr = np.random.default_rng(4602)
        for x in range(0, W, 12):
            d.line([(x + ox, oy), (x + ox, H + oy)], fill=int(255 * (0.10 + rr.uniform(0, 0.14))), width=2)
    lin = mix(lin, _grey_mask(W, H, rib_lines, blur=1.2), (80, 54, 28))
    # the ghost of torn tape's glue: a paler band and its dark edge
    y0 = H * (0.2 + rng.uniform(0, 0.5))
    band = np.zeros((H, W), np.float32)
    band[int(round(y0)):int(round(y0 + H * 0.1))] = 1.0
    lin = mix(lin, band * 0.065, (220, 196, 150))
    wob = noise1d(24, W, rng)

    def tape_edge(d, ox, oy):
        pts = [(x + ox, y0 + oy + float(wob[x]) * 1.6) for x in range(0, W, 4)]
        d.line(pts, fill=int(255 * 0.16), width=2)
    lin = mix(lin, _grey_mask(W, H, tape_edge, blur=0.8), (70, 46, 24))
    # scuffs and dents, paler where the board is crushed
    scuffs = [(rng.uniform(0, W), rng.uniform(0, H), rng.uniform(20.0, 64.0), rng.uniform(8.0, 26.0), rng.uniform(0, np.pi), rng.uniform(0.04, 0.09)) for _ in range(10)]
    lin = mix(lin, _soft_ellipses(H, W, scuffs), (196, 164, 116))
    # the grime tide at the foot
    yy = np.arange(H, dtype=np.float32)[:, None]
    g = np.clip((yy - H * 0.72) / (H * 0.28), 0.0, 1.0) * 0.34 * np.ones((1, W), np.float32)
    lin = mix(lin, g, (40, 30, 16))
    lin = match_mean(lin, CORRUGATED_KRAFT_TARGET, sat=1.0, warm=0.6)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


# -------------------------------------------------------- door surfaces ---
# The doors' painted faces (core_props::doors, visuals::photo::door_*_tex):
# the exit door's red oak veneer (Poly Haven red_oak_veneer), the pressed-steel
# frame and the sprayed closer (ambientCG Metal016), the steel door's blue-grey
# enamel push and pull faces (ambientCG Metal032), the shelter door's grey-green
# enamel (ambientCG Metal033), the hairline stainless of the levers, kick plates
# and wheel (ambientCG Metal009), the lift's landing panels (ambientCG Metal010),
# the interior door's painted hardboard (ambientCG Plastic013B) and the exit
# sign's moulded thermoplastic (ambientCG Plastic010). Each is a CC0 photograph
# with the old canvas's wear laid over it in its own shapes; graded to the old
# canvas's mean colour so every door keeps its light.

DOOR_VENEER_TARGET = (145.71, 108.01, 59.53)
DOOR_FRAME_TARGET = (136.81, 131.75, 122.08)
DOOR_ENAMEL_TARGET = (113.30, 116.42, 118.83)
DOOR_HERMETIC_TARGET = (86.38, 95.33, 87.09)
DOOR_HAIRLINE_TARGET = (125.44, 126.64, 130.84)
DOOR_LIFT_PANEL_TARGET = (117.58, 117.98, 118.13)
DOOR_INTERIOR_TARGET = (231.72, 228.59, 221.33)
DOOR_THERMO_TARGET = (196.93, 188.53, 169.94)
DOOR_SPRAY_TARGET = (152.46, 151.37, 147.31)


def _door_photo(asset, w, h, sigma=120.0, rot=0, contrast=1.0):
    """An ambientCG colour photograph, its slow light divided out, turned
    rot quarter turns, resized, and its detail scaled about its mean."""
    img = T.delight(T.load(ambientcg(asset, "Color")), sigma, 1.0)
    if rot:
        img = np.ascontiguousarray(np.rot90(img, rot))
    img = np.clip(T.resize(img, w, h), 0.0, 1.0)
    if contrast != 1.0:
        m = img.reshape(-1, 3).mean(0)
        img = np.clip(m + (img - m) * contrast, 0.0, 1.0)
    return img


def door_veneer():
    """The exit door's red oak veneer: Poly Haven's red_oak_veneer (plain-sliced
    red oak), turned so the grain runs up the leaf and cut to the leaf's
    proportion; under the amber lacquer gone deeper at the foot, the open pores
    as dark dashes, the three slip-matched leaves (their faint joints and tone),
    the hands' grey round the lever and above it, the latch edge handled dark
    and the scuffs of feet low over the kick plate, graded to the old canvas's
    mean (145.7, 108.0, 59.5). Clamp: the leaf's face maps it whole."""
    W, H = 512, 1024
    rng = np.random.default_rng(5101)
    img = T.delight(T.load(polyhaven("red_oak_veneer", "diff")), 420.0, 0.8)
    img = np.ascontiguousarray(np.rot90(img, 1))
    hh, ww = img.shape[:2]
    cw = hh // 2
    img = np.ascontiguousarray(img[:, ww // 2 - cw // 2: ww // 2 + cw // 2])
    img = np.clip(T.resize(img, W, H), 0.0, 1.0)
    m = img.reshape(-1, 3).mean(0)
    img = np.clip(m + (img - m) * 1.40, 0.0, 1.0)
    lin = match_mean(T.to_lin(img), DOOR_VENEER_TARGET, sat=1.05, warm=1.0)
    # three slip-matched leaves: the joints, and each leaf's own shade
    xs = np.arange(W, dtype=np.float32)
    for i in range(1, 3):
        x = W * i / 3.0
        band = np.exp(-((xs - x) / 0.8) ** 2)
        lin = mix(lin, np.repeat(band[None, :], H, 0) * 0.26, (50, 28, 12))
    for i in range(3):
        x0, x1 = int(W * i / 3.0), int(W * (i + 1) / 3.0)
        if i % 2 == 0:
            lin[:, x0:x1] = mix(lin[:, x0:x1], np.full((H, x1 - x0), 0.05, np.float32), (70, 40, 15))
        else:
            lin[:, x0:x1] = mix(lin[:, x0:x1], np.full((H, x1 - x0), 0.035, np.float32), (255, 210, 150))
    # the open pores: short dashes along the grain
    def pores(d, ox, oy):
        for _ in range(3200):
            x = rng.uniform(0, W)
            y = rng.uniform(0, H)
            d.rectangle([x + ox, y + oy, x + 0.8 + ox, y + 2.0 + rng.uniform(0, 5.0) + oy], fill=int(255 * 0.16))
    lin = mix(lin, _grey_mask(W, H, pores, blur=0.5), (52, 30, 14))
    # the lacquer: a warm veil at the head, deeper toward the foot
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    top = np.clip(1.0 - yy / 0.8, 0.0, 1.0) * 0.05 * np.ones((1, W), np.float32)
    lin = mix(lin, top, (255, 200, 120))
    foot = np.clip((yy - 0.5) / 0.5, 0.0, 1.0) * 0.16 * np.ones((1, W), np.float32)
    lin = mix(lin, foot, (60, 35, 15))
    # hands round the lever and where a palm pushes
    lin = mix(lin, _soft_ellipses(H, W, [(0.92 * W, 0.52 * H, 0.16 * W, 0.16 * W, 0.0, 0.34), (0.86 * W, 0.38 * H, 0.13 * W, 0.13 * W, 0.0, 0.24)]), (58, 44, 30))
    lin = mix(lin, _soft_ellipses(H, W, [(0.90 * W, 0.45 * H, 0.10 * W, 0.10 * W, 0.0, 0.10)]), (150, 135, 115))
    # the latch edge handled all its height
    xx = (np.arange(W, dtype=np.float32) / W)[None, :]
    lin = mix(lin, np.clip((xx - 0.95) / 0.05, 0.0, 1.0) * 0.30 * np.ones((H, 1), np.float32), (40, 28, 18))
    # feet, over the kick plate: soft grey smudges
    sm = []
    for _ in range(12):
        x = rng.uniform(0, W)
        y = H * (0.80 + rng.uniform(0, 0.07))
        rx = 10.0 + rng.uniform(0, 26.0)
        ry = 3.0 + rng.uniform(0, 6.0)
        sm.append((x, y, rx * 2.0, ry * 2.0, 0.0, 0.10 + rng.uniform(0, 0.12)))
    lin = mix(lin, _soft_ellipses(H, W, sm), (52, 46, 40))
    lin = match_mean(lin, DOOR_VENEER_TARGET, sat=1.0, warm=0.8)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def door_frame():
    """The pressed-steel door frame's enamel, warm grey: Metal032 (smooth
    blue-grey steel) graded to the old canvas, under the old painter's soft
    blotches, the chips at the strike down to the primer and the steel, and
    the scuffs and rust where the mop's water stood at the jambs' feet,
    graded to the old canvas's mean (136.8, 131.8, 122.1). Clamp."""
    W, H, S = 512, 1024, 2.0
    rng = np.random.default_rng(5201)
    lin = match_mean(T.to_lin(_door_photo("Metal032", W, H, sigma=140.0, contrast=0.45)), DOOR_FRAME_TARGET, sat=0.22, warm=1.0)
    light, dark = [], []
    for _ in range(90):
        x = rng.uniform(0, W)
        y = rng.uniform(0, H)
        r = (6.0 + rng.uniform(0, 26.0)) * S * 0.85
        if rng.uniform() < 0.5:
            light.append((x, y, r, r, 0.0, 0.05))
        else:
            dark.append((x, y, r, r, 0.0, 0.06))
    lin = mix(lin, _soft_ellipses(H, W, light), (255, 250, 240))
    lin = mix(lin, _soft_ellipses(H, W, dark), (40, 36, 30))
    # chips at the strike (the latch jamb, at the lever's height)
    chips = []
    for _ in range(7):
        x = W * (0.955 + rng.uniform(0, 0.04))
        y = H * (0.51 + rng.uniform(0, 0.04))
        rx = (0.8 + rng.uniform(0, 1.8)) * S
        ry = (0.8 + rng.uniform(0, 2.6)) * S
        col = 0 if rng.uniform() < 0.5 else 1
        chips.append((x, y, rx, ry, col))

    def chip_draw(which, grow):
        def f(d, ox, oy):
            for (x, y, rx, ry, col) in chips:
                if which == "rim" or col == which:
                    d.ellipse([x - rx - grow + ox, y - ry - grow + oy, x + rx + grow + ox, y + ry + grow + oy], fill=255)
        return f
    lin = mix(lin, _grey_mask(W, H, chip_draw("rim", 0.6 * S), blur=0.5) * 0.35, (70, 66, 60))
    lin = mix(lin, _grey_mask(W, H, chip_draw(0, 0.0), blur=0.4), (112, 106, 98))
    lin = mix(lin, _grey_mask(W, H, chip_draw(1, 0.0), blur=0.4), (150, 148, 142))
    # the feet: rust where the mop's water stood, both jambs
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    xx = (np.arange(W, dtype=np.float32) / W)[None, :]
    ramp = np.clip((yy - 0.95) / 0.05, 0.0, 1.0) * 0.55
    fm = np.maximum(np.clip((0.05 - xx) / 0.05, 0.0, 1.0), np.clip((xx - 0.95) / 0.05, 0.0, 1.0))
    lin = mix(lin, (ramp * fm).astype(np.float32), (96, 62, 36))
    lin = match_mean(lin, DOOR_FRAME_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def _door_enamel(pull):
    """The steel door's enamel, blue-grey: Metal032 (smooth blue-grey steel)
    graded to the old canvas (#73777a), under the old painter's soft blotches,
    the hands' grime round the lock and above it, the chips round the lock to
    the primer and the steel, the rust come up at the foot and the cart's dent
    low on the hinge side (mirrored for the side that pulls). Graded to the old
    canvas's mean (113.3, 116.4, 118.8). Clamp."""
    W, H, S = 512, 1024, 2.0
    rng = np.random.default_rng(5301)
    lin = match_mean(T.to_lin(_door_photo("Metal032", W, H)), DOOR_ENAMEL_TARGET, sat=0.28, warm=0.9)
    u = (lambda x: 1.0 - x) if pull else (lambda x: x)
    light, dark = [], []
    for _ in range(70):
        x = rng.uniform(0, W)
        y = rng.uniform(0, H)
        r = (8.0 + rng.uniform(0, 30.0)) * S
        if rng.uniform() < 0.5:
            light.append((x, y, r, r, 0.0, 0.04))
        else:
            dark.append((x, y, r, r, 0.0, 0.05))
    lin = mix(lin, _soft_ellipses(H, W, light), (255, 255, 255))
    lin = mix(lin, _soft_ellipses(H, W, dark), (20, 22, 24))
    # hands, round the lock and above it
    lin = mix(lin, _soft_ellipses(H, W, [(u(0.92) * W, 0.52 * H, 0.18 * W, 0.18 * W, 0.0, 0.26)]), (40, 38, 34))
    lin = mix(lin, _soft_ellipses(H, W, [(u(0.85) * W, 0.40 * H, 0.14 * W, 0.14 * W, 0.0, 0.16)]), (45, 42, 38))
    # chips round the lock, to the primer and the steel
    chips = []
    for _ in range(14):
        x = W * u(0.86 + rng.uniform(0, 0.12))
        y = H * (0.49 + rng.uniform(0, 0.07))
        cw = (1.2 + rng.uniform(0, 3.5)) * S
        ch = (1.2 + rng.uniform(0, 3.5)) * S
        primer = rng.uniform() < 0.6
        chips.append((x, y, cw, ch, primer))

    def chip_draw(which):
        def f(d, ox, oy):
            for (x, y, cw, ch, primer) in chips:
                if which == "rim" or (which == "primer") == primer:
                    grow = 0.5 * S if which == "rim" else 0.0
                    d.rectangle([x - grow + ox, y - grow + oy, x + cw + grow + ox, y + ch + grow + oy], fill=255)
        return f
    lin = mix(lin, _grey_mask(W, H, chip_draw("rim"), blur=0.5) * 0.5, (36, 36, 36))
    lin = mix(lin, _grey_mask(W, H, chip_draw("primer"), blur=0.4), (140, 90, 60))
    lin = mix(lin, _grey_mask(W, H, chip_draw("steel"), blur=0.4), (154, 155, 154))
    # the foot: rust come through along it, run up a little
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    t = np.clip((yy - 0.955) / 0.045, 0.0, 1.0) * np.ones((1, W), np.float32)
    a1 = np.where(t < 0.6, t / 0.6 * 0.45, 0.45).astype(np.float32)
    lin = mix(lin, a1, (104, 60, 30))
    a2 = (np.clip((t - 0.6) / 0.4, 0.0, 1.0) * 0.55).astype(np.float32)
    lin = mix(lin, a2, (80, 44, 22))

    def streaks(d, ox, oy):
        for _ in range(22):
            x = rng.uniform(0, W)
            y = H * (0.93 + rng.uniform(0, 0.03))
            wd = (1.0 + rng.uniform(0, 2.0)) * S
            d.rectangle([x + ox, y + oy, x + wd + ox, y + H * 0.04 + oy], fill=int(255 * (0.15 + rng.uniform(0, 0.30))))
    lin = mix(lin, _grey_mask(W, H, streaks, blur=0.6), (98, 56, 28))
    # a cart's dent, low on the hinge side: lit above, shaded below
    dx, dy, dr = W * u(0.3), H * 0.83, W * 0.09
    lin = mix(lin, _soft_ellipses(H, W, [(dx, dy - 0.3 * dr, dr, dr * 0.8, 0.0, 0.10)]), (255, 255, 255))
    lin = mix(lin, _soft_ellipses(H, W, [(dx, dy + 0.3 * dr, dr, dr * 0.8, 0.0, 0.16)]), (0, 0, 0))
    lin = match_mean(lin, DOOR_ENAMEL_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def door_enamel_push():
    return _door_enamel(False)


def door_enamel_pull():
    return _door_enamel(True)


def door_hermetic():
    """The shelter door's enamel, grey-green over red-brown primer: Metal033
    (smooth slate-blue steel) graded to the old canvas's grey-green, under the
    old painter's mottled coats, the worn edges chipped to the primer and the
    steel, the hub's wear where hands turned the wheel, the rust runs down from
    the hinges along the hinge edge and the rust come up at its foot, graded to
    the old canvas's mean (86.4, 95.3, 87.1). Clamp."""
    W, H = 512, 1024
    rng = np.random.default_rng(5401)
    lin = match_mean(T.to_lin(_door_photo("Metal033", W, H, sigma=140.0)), DOOR_HERMETIC_TARGET, sat=0.30, warm=1.0)
    light, dark = [], []
    for _ in range(60):
        x = rng.uniform(0, W)
        y = rng.uniform(0, H)
        r = 20.0 + rng.uniform(0, 90.0)
        if rng.uniform() < 0.5:
            light.append((x, y, r, r, 0.0, 0.20))
        else:
            dark.append((x, y, r, r, 0.0, 0.20))
    lin = mix(lin, _soft_ellipses(H, W, light), (120, 132, 118))
    lin = mix(lin, _soft_ellipses(H, W, dark), (52, 60, 54))
    # worn at its edges: chips to the primer, a few to the steel
    chips = []
    for _ in range(260):
        side = int(rng.uniform() * 4.0)
        t = rng.uniform()
        e = rng.uniform() * rng.uniform() * 18.0
        x, y = [(e, t * H), (W - e, t * H), (t * W, e), (t * W, H - e)][min(side, 3)]
        r = 0.8 + rng.uniform() * 2.6
        primer = rng.uniform() < 0.7
        ry = r * (0.5 + rng.uniform())
        chips.append((x, y, r, ry, primer))

    def chip_draw(primer):
        def f(d, ox, oy):
            for (x, y, r, ry, pr) in chips:
                if pr == primer:
                    d.ellipse([x - r + ox, y - ry + oy, x + r + ox, y + ry + oy], fill=255)
        return f
    lin = mix(lin, _grey_mask(W, H, chip_draw(True), blur=0.4) * 0.85, (122, 59, 40))
    lin = mix(lin, _grey_mask(W, H, chip_draw(False), blur=0.4) * 0.85, (140, 140, 134))
    # round the hub where hands turned the wheel
    cx, cy = W * 0.5, H * 0.5
    rects = []
    for _ in range(70):
        a = rng.uniform(0, np.pi * 2.0)
        dd = W * (0.06 + rng.uniform(0, 0.36))
        x = cx + np.cos(a) * dd
        y = cy + np.sin(a) * dd * 0.5
        primer = rng.uniform() < 0.6
        rects.append((x, y, 1.0 + rng.uniform(0, 2.5), 1.0 + rng.uniform(0, 2.0), primer))

    def hub_draw(primer):
        def f(d, ox, oy):
            for (x, y, rw, rh, pr) in rects:
                if pr == primer:
                    d.rectangle([x + ox, y + oy, x + rw + ox, y + rh + oy], fill=255)
        return f
    lin = mix(lin, _grey_mask(W, H, hub_draw(True), blur=0.3) * 0.7, (122, 59, 40))
    lin = mix(lin, _grey_mask(W, H, hub_draw(False), blur=0.3) * 0.7, (150, 150, 144))
    # rust run down from the hinges along the hinge edge
    yy = np.arange(H, dtype=np.float32)[:, None]
    xx = np.arange(W, dtype=np.float32)[None, :]
    runs = np.zeros((H, W), np.float32)
    for hy in (0.11, 0.79):
        for _ in range(9):
            x = rng.uniform(0, W * 0.07)
            ln = H * (0.04 + rng.uniform(0, 0.12))
            wd = 1.5 + rng.uniform(0, 3.0)
            y0 = H * hy
            prof_x = np.clip((xx - x) / wd + 1.0, 0.0, 1.0) * (xx >= x - wd) * (xx <= x + wd)
            prof_y = np.clip(1.0 - (yy - y0) / ln, 0.0, 1.0) * (yy >= y0)
            runs = np.maximum(runs, (0.80 * prof_x * prof_y).astype(np.float32))
    lin = mix(lin, runs, (110, 58, 28))
    # and come up at its foot, where the floor's wet stood
    foot = np.clip((yy / H - 0.93) / 0.07, 0.0, 1.0) * 0.60 * np.ones((1, W), np.float32)
    lin = mix(lin, foot.astype(np.float32), (100, 56, 30))
    lin = match_mean(lin, DOOR_HERMETIC_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def door_hairline():
    """Hairline stainless: Metal009 (brushed steel) turned so its grain runs
    down the sheet, graded to the old canvas, under fine vertical lines (a
    light and a dark half), the light down it as a brushed sheet takes a
    ceiling's, the hands' prints at hand height toward the middle and the
    scuffs at kick height, graded to the old canvas's mean (125.4, 126.6,
    130.8). Clamp."""
    W, H, S = 512, 1024, 2.0
    rng = np.random.default_rng(5501)
    lin = match_mean(T.to_lin(_door_photo("Metal009", W, H, rot=1)), DOOR_HAIRLINE_TARGET, sat=0.55, warm=0.9)
    # fine vertical lines, laid alpha-over along the width
    la = np.zeros(W, np.float32)
    da = np.zeros(W, np.float32)
    for _ in range(420):
        x = rng.uniform(0, W)
        wd = (0.6 + rng.uniform(0, 1.2)) * S
        light = rng.uniform() < 0.5
        a = 0.09 if light else 0.10
        x0, x1 = int(np.floor(x)), int(np.ceil(x + wd))
        for i in range(max(0, x0), min(W, x1)):
            cov = max(0.0, min(i + 1.0, x + wd) - max(float(i), x))
            if light:
                la[i] = la[i] + (1 - la[i]) * a * cov
            else:
                da[i] = da[i] + (1 - da[i]) * a * cov
    lin = mix(lin, np.repeat(la[None, :], H, 0), (255, 255, 255))
    lin = mix(lin, np.repeat(da[None, :], H, 0), (30, 32, 36))
    # the light down it
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    lin = mix(lin, np.clip(1.0 - yy / 0.6, 0.0, 1.0) * 0.08 * np.ones((1, W), np.float32), (255, 255, 255))
    lin = mix(lin, np.clip((yy - 0.6) / 0.4, 0.0, 1.0) * 0.10 * np.ones((1, W), np.float32), (20, 20, 24))
    # prints, 1.0-1.4 m up, at both edges
    prints = []
    for _ in range(26):
        x = W * rng.uniform(0, 0.25) if rng.uniform() < 0.5 else W * (1.0 - rng.uniform(0, 0.25))
        y = H * (0.33 + rng.uniform(0, 0.19))
        r = (4.0 + rng.uniform(0, 7.0)) * S
        prints.append((x, y, r, r, 0.0, 0.14))
    lin = mix(lin, _soft_ellipses(H, W, prints), (60, 58, 52))
    # scuffs at kick height
    scuffs = []
    for _ in range(16):
        x = rng.uniform(0, W)
        y = H * (0.86 + rng.uniform(0, 0.1))
        a = 0.06 + rng.uniform(0, 0.10)
        wd = (8.0 + rng.uniform(0, 30.0)) * S
        ht = (1.0 + rng.uniform(0, 2.0)) * S
        scuffs.append((x, y, wd, ht, a))

    def scuff_draw(d, ox, oy):
        for (x, y, wd, ht, a) in scuffs:
            d.rectangle([x + ox, y + oy, x + wd + ox, y + ht + oy], fill=int(255 * a))
    lin = mix(lin, _grey_mask(W, H, scuff_draw, blur=0.5), (40, 40, 40))
    lin = match_mean(lin, DOOR_HAIRLINE_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def door_lift_panel():
    """The lift panel's stainless, years on a landing: Metal010 (brushed,
    streaked steel) turned so its grain runs down, graded to the old canvas,
    under the old painter's fine broken grain runs, the light down it, the
    dulled clouds and the wipe's dried runs, the grey bands and prints where
    hands meet at both edges, the key's thin bright scratches, the foot grimed
    and kicked, graded to the old canvas's mean (117.6, 118.0, 118.1). Clamp."""
    W, H, S = 512, 1024, 2.0
    rng = np.random.default_rng(5601)
    lin = match_mean(T.to_lin(_door_photo("Metal010", W, H, rot=1)), DOOR_LIFT_PANEL_TARGET, sat=0.25, warm=0.85)
    # fine broken grain: runs of every length
    runs = []
    for _ in range(1600):
        x = rng.uniform(0, W)
        y0 = rng.uniform(0, H)
        ln = H * (0.15 + rng.uniform(0, 0.7))
        a = 0.03 + rng.uniform(0, 0.035)
        light = rng.uniform() < 0.5
        wd = (0.5 + rng.uniform(0, 0.5)) * S
        runs.append((x, y0 - ln / 2.0, wd, ln, a, light))

    def run_draw(light):
        def f(d, ox, oy):
            for (x, y, wd, ln, a, lt) in runs:
                if lt == light:
                    d.rectangle([x + ox, y + oy, x + wd + ox, y + ln + oy], fill=int(255 * a))
        return f
    lin = mix(lin, _grey_mask(W, H, run_draw(True), blur=0.4), (255, 255, 255))
    lin = mix(lin, _grey_mask(W, H, run_draw(False), blur=0.4), (28, 30, 32))
    # the light down it
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    lin = mix(lin, np.clip(1.0 - yy / 0.6, 0.0, 1.0) * 0.06 * np.ones((1, W), np.float32), (255, 255, 255))
    lin = mix(lin, np.clip((yy - 0.6) / 0.4, 0.0, 1.0) * 0.10 * np.ones((1, W), np.float32), (20, 20, 24))
    # dulled in clouds: wiped with a grey rag, never polished
    clouds = []
    for _ in range(14):
        x = rng.uniform(0, W)
        y = rng.uniform(0, H)
        r = (30.0 + rng.uniform(0, 70.0)) * S
        clouds.append((x, y, r, r, 0.0, 0.05 + rng.uniform(0, 0.07)))
    lin = mix(lin, _soft_ellipses(H, W, clouds), (74, 68, 58))
    # a wipe's runs, dried down it
    xx = np.arange(W, dtype=np.float32)[None, :]
    yv = np.arange(H, dtype=np.float32)[:, None]
    wipe = np.zeros((H, W), np.float32)
    for _ in range(7):
        x = rng.uniform(0, W)
        y0 = H * (0.15 + rng.uniform(0, 0.45))
        ln = H * (0.1 + rng.uniform(0, 0.3))
        wd = (1.5 + rng.uniform(0, 2.5)) * S
        prof = np.clip((yv - y0) / ln, 0.0, 1.0)
        tri = np.where(prof < 0.3, prof / 0.3, (1.0 - prof) / 0.7) * (yv <= y0 + ln)
        box = np.clip((xx - x) / wd + 1.0, 0.0, 1.0) * (xx >= x - wd) * (xx <= x + wd)
        wipe = np.maximum(wipe, (0.10 * tri * box).astype(np.float32))
    lin = mix(lin, wipe, (60, 56, 48))
    # hands at both edges (one is where the doors meet)
    band = np.zeros((H, W), np.float32)
    for x0 in (0.0, W * 0.82):
        prof = np.clip((yv / H - 0.24) / 0.33, 0.0, 1.0)
        tri = np.where(prof < 0.5, prof / 0.5, (1.0 - prof) / 0.5) * (prof > 0)
        prof_x = np.clip((xx - x0) / (W * 0.18), 0.0, 1.0) * (xx >= x0) * (xx <= x0 + W * 0.18)
        band = np.maximum(band, (0.16 * tri * prof_x).astype(np.float32))
    lin = mix(lin, band, (58, 54, 48))
    prints = []
    for _ in range(34):
        x = W * rng.uniform(0, 0.2) if rng.uniform() < 0.5 else W * (1.0 - rng.uniform(0, 0.2))
        y = H * (0.28 + rng.uniform(0, 0.26))
        r = (4.0 + rng.uniform(0, 8.0)) * S
        prints.append((x, y, r, r, 0.0, 0.22))
    lin = mix(lin, _soft_ellipses(H, W, prints), (52, 48, 42))
    # keyed: thin bright scratches through the grain, waist to chest
    keys = []
    for _ in range(14):
        x = rng.uniform(0, W)
        y = H * (0.3 + rng.uniform(0, 0.35))
        dx = (12.0 + rng.uniform(0, 50.0)) * S
        dy = (rng.uniform() - 0.5) * 18.0 * S
        a = 0.18 + rng.uniform(0, 0.2)
        keys.append((x, y, x + dx, y + dy, a))

    def key_draw(d, ox, oy):
        for (x0, y0, x1, y1, a) in keys:
            d.line([(x0 + ox, y0 + oy), (x1 + ox, y1 + oy)], fill=int(255 * a), width=int(0.8 * S))
    lin = mix(lin, _grey_mask(W, H, key_draw, blur=0.4), (214, 214, 208))
    # the foot grimed, and kicked
    g1 = (np.clip((yv / H - 0.88) / 0.084, 0.0, 1.0) * 0.30 * np.ones((1, W), np.float32)).astype(np.float32)
    lin = mix(lin, g1, (54, 46, 36))
    g2 = (np.clip((yv / H - 0.964) / 0.036, 0.0, 1.0) * 0.36 * np.ones((1, W), np.float32)).astype(np.float32)
    lin = mix(lin, g2, (40, 34, 26))
    kicks = []
    for _ in range(22):
        x = rng.uniform(0, W)
        y = H * (0.84 + rng.uniform(0, 0.14))
        a = 0.08 + rng.uniform(0, 0.14)
        wd = (8.0 + rng.uniform(0, 34.0)) * S
        ht = (1.0 + rng.uniform(0, 2.5)) * S
        kicks.append((x, y, wd, ht, a))

    def kick_draw(d, ox, oy):
        for (x, y, wd, ht, a) in kicks:
            d.rectangle([x + ox, y + oy, x + wd + ox, y + ht + oy], fill=int(255 * a))
    lin = mix(lin, _grey_mask(W, H, kick_draw, blur=0.5), (34, 32, 30))
    lin = match_mean(lin, DOOR_LIFT_PANEL_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def door_interior():
    """The interior door's painted hardboard under its paint's colour:
    Plastic013B (scratched white plastic) with its scratches toned to a
    paint's level, graded to the old canvas, under the old painter's faint
    pressed grain, the yellowing toward the top, the grime round the knob and
    up the latch edge, the latch edge chipped and the foot scuffed, graded to
    the old canvas's mean (231.7, 228.6, 221.3). Clamp."""
    W, H, S = 512, 1024, 2.0
    rng = np.random.default_rng(5701)
    img = np.clip(T.resize(T.delight(T.load(ambientcg("Plastic013B", "Color")), 140.0, 1.0), W, H), 0.0, 1.0)
    m = img.reshape(-1, 3).mean(0)
    img = np.clip(m + (img - m) * 0.62, 0.0, 1.0)
    lin = match_mean(T.to_lin(img), DOOR_INTERIOR_TARGET, sat=0.8, warm=0.8)
    # the faint grain pressed into the hardboard
    lines = []
    for _ in range(60):
        x = rng.uniform(0, W)
        a = 0.03 + rng.uniform(0, 0.05)
        wd = (0.6 + rng.uniform(0, 1.0)) * S
        pts = [(x, 0.0)]
        y = 0.0
        while y < H:
            y += 32.0 * S
            x += (rng.uniform() * 1.4 - 0.7) * S
            pts.append((x, y))
        lines.append((pts, a, wd))

    def grain_draw(d, ox, oy):
        for (pts, a, wd) in lines:
            d.line([(px + ox, py + oy) for (px, py) in pts], fill=int(255 * a), width=int(round(wd)))
    lin = mix(lin, _grey_mask(W, H, grain_draw, blur=0.5), (120, 110, 95))
    # the paint a little yellower toward the top
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    lin = mix(lin, np.clip(1.0 - yy, 0.0, 1.0) * 0.10 * np.ones((1, W), np.float32), (220, 190, 120))
    # grime round the knob and up the latch edge
    lin = mix(lin, _soft_ellipses(H, W, [(0.93 * W, 0.55 * H, 0.20 * W, 0.20 * W, 0.0, 0.42), (0.88 * W, 0.45 * H, 0.14 * W, 0.14 * W, 0.0, 0.22)]), (70, 60, 48))
    chips = []
    for _ in range(10):
        x = W * (0.965 + rng.uniform(0, 0.03))
        y = H * (0.3 + rng.uniform(0, 0.4))
        rx = (0.8 + rng.uniform(0, 1.4)) * S
        ry = (1.0 + rng.uniform(0, 2.5)) * S
        chips.append((x, y, rx, ry))

    def chip_draw(d, ox, oy):
        for (x, y, rx, ry) in chips:
            d.ellipse([x - rx + ox, y - ry + oy, x + rx + ox, y + ry + oy], fill=255)
    lin = mix(lin, _grey_mask(W, H, chip_draw, blur=0.4) * 0.8, (150, 140, 120))
    # the foot, scuffed by feet and a vacuum's head
    foot = np.clip((yy - 0.9) / 0.1, 0.0, 1.0) * 0.30 * np.ones((1, W), np.float32)
    lin = mix(lin, foot.astype(np.float32), (60, 54, 46))
    lin = match_mean(lin, DOOR_INTERIOR_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def door_thermo():
    """Moulded thermoplastic, a little yellowed: Plastic010 (smooth white
    plastic) graded to the old canvas, under the old painter's fine speckle
    and the years' yellowing at top and bottom, graded to the old canvas's
    mean (196.9, 188.5, 170.0). Clamp."""
    W = H = 256
    S = 2.0
    rng = np.random.default_rng(5801)
    lin = match_mean(T.to_lin(_door_photo("Plastic010", W, H, sigma=100.0)), DOOR_THERMO_TARGET, sat=0.30, warm=1.0)
    specks = []
    for _ in range(700):
        x = rng.uniform(0, W)
        y = rng.uniform(0, H)
        light = rng.uniform() < 0.5
        specks.append((x, y, light))

    def speck_draw(light):
        def f(d, ox, oy):
            for (x, y, lt) in specks:
                if lt == light:
                    d.rectangle([x + ox, y + oy, x + S + ox, y + S + oy], fill=int(255 * 0.08))
        return f
    lin = mix(lin, _grey_mask(W, H, speck_draw(True)), (255, 250, 240))
    lin = mix(lin, _grey_mask(W, H, speck_draw(False)), (96, 88, 70))
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    top = np.clip(1.0 - yy / 0.5, 0.0, 1.0) * 0.10
    bot = np.clip((yy - 0.5) / 0.5, 0.0, 1.0) * 0.14
    lin = mix(lin, ((top + bot) * np.ones((1, W), np.float32)).astype(np.float32), (150, 120, 60))
    lin = match_mean(lin, DOOR_THERMO_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def door_spray():
    """Sprayed aluminium's orange peel: Metal032 (smooth blue-grey steel)
    graded to the old canvas, under the old painter's soft mottle and the
    gun's speckle, graded to the old canvas's mean (152.5, 151.4, 147.3).
    Clamp."""
    W = H = 256
    S = 2.0
    rng = np.random.default_rng(5901)
    lin = match_mean(T.to_lin(_door_photo("Metal032", W, H, sigma=120.0, contrast=0.9)), DOOR_SPRAY_TARGET, sat=0.18, warm=0.85)
    blots = []
    for _ in range(26):
        x = rng.uniform(0, W)
        y = rng.uniform(0, H)
        r = (4.0 + rng.uniform(0, 9.0)) * S
        a = 0.07 + rng.uniform(0, 0.08)
        ry = r * (0.7 + rng.uniform(0, 0.5))
        blots.append((x, y, r, ry, a))

    def blot_draw(d, ox, oy):
        for (x, y, r, ry, a) in blots:
            d.ellipse([x - r + ox, y - ry + oy, x + r + ox, y + ry + oy], fill=int(255 * a))
    lin = mix(lin, _grey_mask(W, H, blot_draw, blur=0.5), (70, 68, 64))
    specks = []
    for _ in range(500):
        x = rng.uniform(0, W)
        y = rng.uniform(0, H)
        light = rng.uniform() < 0.5
        specks.append((x, y, light))

    def speck_draw(light):
        def f(d, ox, oy):
            for (x, y, lt) in specks:
                if lt == light:
                    d.rectangle([x + ox, y + oy, x + S + ox, y + S + oy], fill=255)
        return f
    lin = mix(lin, _grey_mask(W, H, speck_draw(True)) * 0.06, (230, 228, 222))
    lin = mix(lin, _grey_mask(W, H, speck_draw(False)) * 0.08, (60, 58, 54))
    lin = match_mean(lin, DOOR_SPRAY_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


SHARED_TEXTURES = {
    "painted_steel": painted_steel,
    "work_wood": work_wood,
    "murky_water": murky_water,
    "pool_bottom": pool_bottom,
    "pool_wall": pool_wall,
    "pool_curb": pool_curb,
    "corrugated_kraft": corrugated_kraft,
}
TEXTURES.update(SHARED_TEXTURES)

DOOR_TEXTURES = {
    "door_veneer": door_veneer,
    "door_frame": door_frame,
    "door_enamel_push": door_enamel_push,
    "door_enamel_pull": door_enamel_pull,
    "door_hermetic": door_hermetic,
    "door_hairline": door_hairline,
    "door_lift_panel": door_lift_panel,
    "door_interior": door_interior,
    "door_thermo": door_thermo,
    "door_spray": door_spray,
}
TEXTURES.update(DOOR_TEXTURES)


# ------------------------------------------------------------- blast doors ---
# The blast doors' five surfaces (core_props::blast_door): the leaf's painted
# field, its frame's coat, the bare steel of the rim, levers, sill and pins,
# the seal's rubber and the rusted block. Each is a CC0 photograph with the old
# canvas's wear laid over it in its own shapes; graded to the old canvas's mean
# colour so every blast door keeps its light.

BLAST_FIELD_TARGET = (105.35, 114.61, 93.21)
BLAST_COAT_TARGET = (99.97, 109.69, 89.56)
BLAST_STEEL_TARGET = (235.34, 234.91, 234.35)
BLAST_RUBBER_TARGET = (245.45, 245.45, 245.45)
BLAST_RUST_TARGET = (231.70, 229.34, 227.39)


def _blast_photo(asset, w, h, sigma=150.0, contrast=1.0):
    """An ambientCG colour photograph, its slow light divided out, resized,
    and its detail scaled about its mean."""
    img = np.clip(T.resize(T.delight(T.load(ambientcg(asset, "Color")), sigma, 1.0), w, h), 0.0, 1.0)
    if contrast != 1.0:
        m = img.reshape(-1, 3).mean(0)
        img = np.clip(m + (img - m) * contrast, 0.0, 1.0)
    return img


def _blast_paint(lin, w, h, s, chips, rng):
    """The old paint's coats a shade apart, and its chips to the grey primer
    and the steel, rust freckled through here and there (ref 15)."""
    light, dark = [], []
    for _ in range(50):
        x, y, r = rng.uniform(0, w), rng.uniform(0, h), (24.0 + rng.uniform(0, 110.0)) * s
        if rng.uniform() < 0.4:
            light.append((x, y, r, r, 0.0, 0.10))
        else:
            dark.append((x, y, r, r, 0.0, 0.16))
    lin = mix(lin, _soft_ellipses(h, w, light), (160, 170, 144))
    lin = mix(lin, _soft_ellipses(h, w, dark), (78, 86, 68))
    marks = []
    for _ in range(chips):
        x, y = rng.uniform(0, w), rng.uniform(0, h)
        r = (0.6 + rng.uniform(0, 2.2)) * s
        k = rng.uniform()
        kind = 0 if k < 0.6 else (1 if k < 0.9 else 2)
        marks.append((x, y, r, r * (0.5 + rng.uniform(0.0, 1.0)), kind))

    def mark_draw(kind):
        def f(d, ox, oy):
            for (x, y, rx, ry, k) in marks:
                if k == kind:
                    d.ellipse([x - rx + ox, y - ry + oy, x + rx + ox, y + ry + oy], fill=255)
        return f
    lin = mix(lin, _grey_mask(w, h, mark_draw(0), blur=0.4) * 0.8, (122, 122, 114))
    lin = mix(lin, _grey_mask(w, h, mark_draw(1), blur=0.4) * 0.85, (84, 80, 72))
    lin = mix(lin, _grey_mask(w, h, mark_draw(2), blur=0.4) * 0.8, (128, 82, 46))
    return lin


def blast_field():
    """The blast door leaf's painted field, as its face takes it whole (u
    across it from the hinges' axis, the texture's top its head): PaintedMetal013
    (pale green painted metal, chipped and rusted through) graded to the old
    canvas, under the old painter's coats a shade apart and its chips to the
    primer and the steel, worn to the steel round the levers near its free edge
    (0.55 and 1.62 m up) where hands threw them, the grime gathered toward its
    edges, the scuffs low where feet and carts went by, the rust come up at its
    foot, graded to the old canvas's mean (105.4, 114.6, 93.2). Clamp."""
    W, H, S = 512, 1024, 1.0
    rng = np.random.default_rng(6101)
    lin = match_mean(T.to_lin(_blast_photo("PaintedMetal013", W, H, contrast=0.5)), BLAST_FIELD_TARGET, sat=0.55, warm=1.0)
    lin = _blast_paint(lin, W, H, S, 160, rng)
    # (the leaf's part spans 1.33 m from the axis, its levers 1.1 m along it;
    # 2.12 m up, its levers 0.55 and 1.62 m up)
    rects = []
    for ly in [0.55, 1.62]:
        cx, cy = W * 1.1 / 1.33, H * (1.0 - (ly + 0.012) / 2.124)
        for _ in range(60):
            a = rng.uniform(0, np.pi * 2.0)
            dd = W * (0.02 + rng.uniform(0, 0.16))
            x, y = cx + np.cos(a) * dd, cy + np.sin(a) * dd * 0.6
            rects.append((x, y, 1.0 + rng.uniform(0, 2.5), 1.0 + rng.uniform(0, 2.0), rng.uniform() < 0.6))

    def hand_draw(light):
        def f(d, ox, oy):
            for (x, y, rw, rh, lt) in rects:
                if lt == light:
                    d.rectangle([x + ox, y + oy, x + rw + ox, y + rh + oy], fill=255)
        return f
    lin = mix(lin, _grey_mask(W, H, hand_draw(True), blur=0.3) * 0.7, (110, 108, 100))
    lin = mix(lin, _grey_mask(W, H, hand_draw(False), blur=0.3) * 0.7, (80, 76, 68))
    # grime gathered toward its edges, where no hand cleans it
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    dist = np.sqrt((xx - W * 0.5) ** 2 + (yy - H * 0.5) ** 2)
    edge = np.clip((dist - W * 0.35) / (H * 0.62 - W * 0.35), 0.0, 1.0) * 0.35
    lin = mix(lin, edge.astype(np.float32), (40, 42, 34))
    # scuffed low, grime at the foot
    scuffs = []
    for _ in range(90):
        x, y = rng.uniform(0, W), H * (0.86 + rng.uniform(0, 0.13))
        scuffs.append((x, y, 4.0 + rng.uniform(0, 26.0), 1.0 + rng.uniform(0, 2.0)))

    def scuff_draw(d, ox, oy):
        for (x, y, rw, rh) in scuffs:
            d.rectangle([x + ox, y + oy, x + rw + ox, y + rh + oy], fill=int(255 * 0.35))
    lin = mix(lin, _grey_mask(W, H, scuff_draw), (70, 68, 60))
    yyf = (np.arange(H, dtype=np.float32) / H)[:, None]
    foot = (np.clip((yyf - 0.9) / 0.1, 0.0, 1.0) * 0.55 * np.ones((1, W), np.float32)).astype(np.float32)
    lin = mix(lin, foot, (96, 70, 44))
    lin = match_mean(lin, BLAST_FIELD_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def blast_coat():
    """The frame's coat: the same paint, chipped, no hand's wear:
    PaintedMetal014 (pale mint-green painted metal, freckled with rust) graded
    to the old canvas, under the old painter's coats a shade apart and its
    chips to the primer and the steel, graded to the old canvas's mean
    (100.0, 109.7, 89.6). Clamp."""
    W, H, S = 512, 1024, 2.0
    rng = np.random.default_rng(6201)
    lin = match_mean(T.to_lin(_blast_photo("PaintedMetal014", W, H, contrast=0.45)), BLAST_COAT_TARGET, sat=0.55, warm=1.0)
    lin = _blast_paint(lin, W, H, S, 120, rng)
    lin = match_mean(lin, BLAST_COAT_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def blast_steel():
    """Bare steel for the leaf's rim, its levers and its sill: Metal020
    (mottled light steel with rust freckles) graded to the old near-white map,
    under the old painter's soft blotches dark and light, the bright scratches
    where things rubbed it and the rust freckles, graded to the old canvas's
    mean (235.3, 234.9, 234.4); the material's tint darkens it. Clamp."""
    W = H = 512
    S = 2.0
    rng = np.random.default_rng(6301)
    lin = match_mean(T.to_lin(_blast_photo("Metal020", W, H, contrast=0.55)), BLAST_STEEL_TARGET, sat=0.35, warm=1.0)
    dark, light = [], []
    for _ in range(40):
        x, y, r = rng.uniform(0, W), rng.uniform(0, H), (10.0 + rng.uniform(0, 40.0)) * S
        if rng.uniform() < 0.5:
            dark.append((x, y, r, r, 0.0, 0.22))
        else:
            light.append((x, y, r, r, 0.0, 0.12))
    lin = mix(lin, _soft_ellipses(H, W, dark), (60, 58, 52))
    lin = mix(lin, _soft_ellipses(H, W, light), (255, 250, 240))
    scratches = []
    for _ in range(70):
        x, y = rng.uniform(0, W), rng.uniform(0, H)
        scratches.append((x, y, (3.0 + rng.uniform(0, 16.0)) * S, (0.6 + rng.uniform(0, 0.8)) * S))

    def scratch_draw(d, ox, oy):
        for (x, y, rw, rh) in scratches:
            d.rectangle([x + ox, y + oy, x + rw + ox, y + rh + oy], fill=int(255 * 0.35))
    lin = mix(lin, _grey_mask(W, H, scratch_draw), (255, 255, 250))
    freckles = []
    for _ in range(50):
        x, y = rng.uniform(0, W), rng.uniform(0, H)
        r = (0.6 + rng.uniform(0, 2.0)) * S
        freckles.append((x, y, r, r * (0.6 + rng.uniform(0.0, 1.0))))

    def freckle_draw(d, ox, oy):
        for (x, y, rx, ry) in freckles:
            d.ellipse([x - rx + ox, y - ry + oy, x + rx + ox, y + ry + oy], fill=int(255 * 0.55))
    lin = mix(lin, _grey_mask(W, H, freckle_draw, blur=0.4), (150, 84, 40))
    lin = match_mean(lin, BLAST_STEEL_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def blast_rubber():
    """The seal's rubber: Rubber004 (fine-grained dark rubber) laid as its
    luminance grain over the old near-white map, under the old painter's
    dashes and soft dark blotches, graded to the old canvas's mean (245.5,
    245.5, 245.5); the material's near-black tint makes it the seal. Clamp."""
    W = H = 256
    S = 2.0
    rng = np.random.default_rng(6401)
    img = np.clip(T.resize(T.delight(T.load(ambientcg("Rubber004", "Color")), 110.0, 1.0), W, H), 0.0, 1.0)
    L = ndimage.gaussian_filter(T.lum(T.to_lin(img)), 0.6, mode="reflect")
    rel = ndimage.gaussian_filter((L - L.mean()) / (L.mean() + 1e-4), 0.5, mode="reflect")
    base = T.to_lin(np.array(BLAST_RUBBER_TARGET, np.float32) / 255.0)
    lin = np.clip(base[None, None, :] * (1.0 + 0.45 * np.clip(rel, -0.6, 0.6)[..., None]), 0.0, 1.0)
    dashes = []
    for _ in range(30):
        x, y = rng.uniform(0, W), rng.uniform(0, H)
        dashes.append((x, y, (1.0 + rng.uniform(0, 6.0)) * S, (0.6 + rng.uniform(0, 1.0)) * S))

    def dash_draw(d, ox, oy):
        for (x, y, rw, rh) in dashes:
            d.rectangle([x + ox, y + oy, x + rw + ox, y + rh + oy], fill=int(255 * 0.25))
    lin = mix(lin, _grey_mask(W, H, dash_draw), (0, 0, 0))
    blots = []
    for _ in range(30):
        x, y, r = rng.uniform(0, W), rng.uniform(0, H), (5.0 + rng.uniform(0, 15.0)) * S
        blots.append((x, y, r, r, 0.0, 0.24))
    lin = mix(lin, _soft_ellipses(H, W, blots), (0, 0, 0))
    lin = match_mean(lin, BLAST_RUBBER_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def blast_rust():
    """Rust through and through: Rust010 (orange-brown flaking rust) laid as
    its flaking detail over the old near-white map, under the old painter's
    dark pits and pale orange blooms, graded to the old canvas's mean (231.7,
    229.3, 227.4); the material's brown tint colours it. Clamp."""
    W = H = 256
    S = 2.0
    rng = np.random.default_rng(6501)
    img = np.clip(T.resize(T.delight(T.load(ambientcg("Rust010", "Color")), 110.0, 1.0), W, H), 0.0, 1.0)
    L = ndimage.gaussian_filter(T.lum(T.to_lin(img)), 1.4, mode="reflect")
    rel = ndimage.gaussian_filter((L - L.mean()) / (L.mean() + 1e-4), 1.0, mode="reflect")
    base = T.to_lin(np.array(BLAST_RUST_TARGET, np.float32) / 255.0)
    lin = np.clip(base[None, None, :] * (1.0 + 2.0 * np.clip(rel, -0.35, 0.35)[..., None]), 0.0, 1.0)
    dark, light = [], []
    for _ in range(50):
        x, y, r = rng.uniform(0, W), rng.uniform(0, H), (3.0 + rng.uniform(0, 14.0)) * S
        if rng.uniform() < 0.5:
            dark.append((x, y, r, r, 0.0, 0.50))
        else:
            light.append((x, y, r, r, 0.0, 0.33))
    lin = mix(lin, _soft_ellipses(H, W, dark), (40, 22, 12))
    lin = mix(lin, _soft_ellipses(H, W, light), (255, 190, 130))
    lin = match_mean(lin, BLAST_RUST_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


BLAST_TEXTURES = {
    "blast_field": blast_field,
    "blast_coat": blast_coat,
    "blast_steel": blast_steel,
    "blast_rubber": blast_rubber,
    "blast_rust": blast_rust,
}
TEXTURES.update(BLAST_TEXTURES)


# -------------------------------------------------------------- barricades ---
# The barricades' five surfaces (core_props::barricade): the 1x6 board, the
# pallet's pine, the mattress' ticking (and the bunk's), the sheathing
# plywood and the 2x4 stud. Each is a CC0 photograph under the old canvas's
# marks in its own shapes; graded to the old canvas's mean colour so every
# barricade keeps its light.

BARRICADE_BOARD_TARGET = (138.21, 119.20, 90.39)
BARRICADE_PALLET_TARGET = (149.15, 128.45, 98.15)
BARRICADE_MATTRESS_TARGET = (172.91, 162.66, 140.56)
BARRICADE_PLYWOOD_TARGET = (124.30, 107.65, 83.86)
BARRICADE_STUD_TARGET = (172.42, 147.88, 109.58)


def _cut_photo(asset, w, h, crop=(0.0, 1.0, 0.0, 1.0), rot=0, sigma=130.0, contrast=1.0):
    """An ambientCG colour photograph cut to crop (y0, y1, x0, x1 of its
    frame), turned rot quarter turns, its slow light divided out, resized,
    and its detail scaled about its mean."""
    img = T.load(ambientcg(asset, "Color"))
    hh, ww = img.shape[:2]
    y0, y1, x0, x1 = crop
    img = img[int(y0 * hh):int(y1 * hh), int(x0 * ww):int(x1 * ww)]
    if rot:
        img = np.rot90(img, rot)
    img = T.delight(img, sigma, 1.0)
    img = np.clip(T.resize(img, w, h), 0.0, 1.0)
    if contrast != 1.0:
        m = img.reshape(-1, 3).mean(0)
        img = np.clip(m + (img - m) * contrast, 0.0, 1.0)
    return img


def _barricade_mask(w, h, draw, blur=0.0):
    """A grey mask drawn by draw(image_draw) on a w x h canvas, blurred."""
    from PIL import Image as _I, ImageDraw as _D, ImageFilter as _F
    im = _I.new("L", (w, h), 0)
    d = _D.Draw(im)
    draw(d)
    if blur:
        im = im.filter(_F.GaussianBlur(blur))
    return np.asarray(im, np.float32) / 255.0


def barricade_board():
    """A 1x6 board: Planks021 (light pine planks, their grain running the
    length) cut to one board's strip, graded to the old canvas, under the old
    painter's weather stains along the grain and the nail heads near each end
    with their shadowed rings, graded to the old canvas's mean (138.2, 119.2,
    90.4). Clamp."""
    W, H = 512, 32
    rng = np.random.default_rng(7101)
    img = _cut_photo("Planks021", W, H, crop=(0.575, 0.645, 0.0, 1.0), sigma=90.0, contrast=1.15)
    lin = match_mean(T.to_lin(img), BARRICADE_BOARD_TARGET, sat=0.5, warm=1.0)
    # weather stains: soft bars along the grain
    bars = [(rng.uniform(0, W), 2.0 + rng.uniform(0, 18.0), 0.05 + rng.uniform(0, 0.12)) for _ in range(26)]

    def bar_draw(d):
        for x, wd, a in bars:
            d.rectangle([x, 0, x + wd, H], fill=int(255 * a))
    lin = mix(lin, _barricade_mask(W, H, bar_draw, blur=0.6), (60, 55, 48))

    # nail heads near each end, a shadowed ring round them
    def nail_ring(d):
        for x in [10.0, W - 12.0]:
            for y in [H * 0.3, H * 0.7]:
                d.ellipse([x - 3.0, y - 3.0, x + 3.0, y + 3.0], outline=int(255 * 0.35), width=1)
    lin = mix(lin, _barricade_mask(W, H, nail_ring), (50, 40, 26))

    def nail_head(d):
        for x in [10.0, W - 12.0]:
            for y in [H * 0.3, H * 0.7]:
                d.ellipse([x - 1.6, y - 1.6, x + 1.6, y + 1.6], fill=int(255 * 0.8))
    lin = mix(lin, _barricade_mask(W, H, nail_head), (40, 36, 32))
    lin = match_mean(lin, BARRICADE_BOARD_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def barricade_pallet():
    """A pallet's pine: Wood098 (pine boards with their knots, cut to the
    upper 70% and turned so the grain runs down the pallet) graded to the old
    canvas, under the old painter's soft damp stains, graded to the old
    canvas's mean (149.2, 128.4, 98.2). Clamp."""
    W = H = 256
    rng = np.random.default_rng(7201)
    img = _cut_photo("Wood098", W, H, crop=(0.0, 0.70, 0.0, 1.0), rot=1, sigma=160.0, contrast=0.9)
    lin = match_mean(T.to_lin(img), BARRICADE_PALLET_TARGET, sat=0.5, warm=1.0)
    blobs = []
    for _ in range(30):
        cx, cy = rng.uniform(0, W), rng.uniform(0, H)
        r = 2.0 + rng.uniform(0, 9.0)
        blobs.append((cx, cy, r, r, 0.0, 0.06 + rng.uniform(0, 0.12), 1.6))
    lin = mix(lin, blob_mask(H, W, blobs), (40, 32, 22))
    lin = match_mean(lin, BARRICADE_PALLET_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def barricade_mattress():
    """Mattress ticking: Fabric019 (a pale woven cloth, its weave kept) graded
    to the old canvas, under the old painter's damask arches in rows, its
    quilted stitch lines, the old stains (a pale field inside a darker uneven
    tide line) and the grime where hands and the floor have been, graded to
    the old canvas's mean (172.9, 162.7, 140.6). Clamp."""
    W, H = 256, 512
    rng = np.random.default_rng(7301)
    img = _cut_photo("Fabric019", W, H, sigma=140.0, contrast=0.8)
    lin = match_mean(T.to_lin(img), BARRICADE_MATTRESS_TARGET, sat=0.5, warm=1.0)

    # the damask: rows of little arches, alternating half a step
    def damask(d):
        y = 10.0
        row = 0
        while y < H:
            x = 8.0 if row % 2 == 0 else 21.0
            while x < W:
                pts = []
                for t in np.linspace(0.0, 1.0, 12):
                    bx = (1 - t) ** 3 * (x - 7) + 3 * (1 - t) ** 2 * t * (x - 7) + 3 * (1 - t) * t * t * (x + 7) + t ** 3 * (x + 7)
                    by = (1 - t) ** 3 * (y + 6) + 3 * (1 - t) ** 2 * t * (y - 8) + 3 * (1 - t) * t * t * (y - 8) + t ** 3 * (y + 6)
                    pts.append((bx, by))
                d.line(pts, fill=int(255 * 0.40), width=1)
                x += 26.0
            y += 22.0
            row += 1
    lin = mix(lin, _barricade_mask(W, H, damask, blur=0.3), (126, 114, 90))

    # the quilting's stitched lines
    def quilt(d):
        y = 0.0
        while y < H:
            d.line([(0, y), (W, y + 6.0)], fill=int(255 * 0.58), width=2)
            y += 48.0
    lin = mix(lin, _barricade_mask(W, H, quilt, blur=0.35), (104, 94, 74))

    # old stains: uneven outline, pale fill, darker tide line
    n_st = 2 + int(rng.uniform(0, 2.0))
    for _ in range(n_st):
        cx, cy = rng.uniform(0.15, 0.85) * W, rng.uniform(0.1, 0.9) * H
        r = rng.uniform(18.0, 55.0)
        n = 22
        pts = []
        for i in range(n):
            a = i / n * np.pi * 2.0
            rr = r * (0.7 + 0.45 * rng.uniform()) * (1.0 + 0.25 * np.sin(a * 3.0))
            aspect = rng.uniform(0.6, 0.9)
            pts.append((cx + np.cos(a) * rr, cy + np.sin(a) * rr * aspect))
        curve = []
        cur = pts[0]
        for i in range(1, n + 1):
            cp = pts[i % n]
            end = ((cp[0] + pts[(i + 1) % n][0]) / 2.0, (cp[1] + pts[(i + 1) % n][1]) / 2.0)
            for t in np.linspace(0.0, 1.0, 6, endpoint=False):
                bx = (1 - t) ** 2 * cur[0] + 2 * (1 - t) * t * cp[0] + t * t * end[0]
                by = (1 - t) ** 2 * cur[1] + 2 * (1 - t) * t * cp[1] + t * t * end[1]
                curve.append((bx, by))
            cur = end
        lin = mix(lin, _barricade_mask(W, H, lambda d, curve=curve: d.polygon(curve, fill=int(255 * 0.13))), (150, 120, 72))
        lw = int(round(1.5 + rng.uniform(0, 1.5)))
        lin = mix(lin, _barricade_mask(W, H, lambda d, curve=curve, lw=lw: d.line(curve + [curve[0]], fill=int(255 * 0.32), width=lw), blur=0.3), (118, 88, 48))

    # grime where hands and the floor have been
    yy = np.arange(H, dtype=np.float32)[:, None] / H
    top = np.clip(1.0 - yy / 0.5, 0.0, 1.0) * 0.18 * np.ones((1, W), np.float32)
    lin = mix(lin, top, (70, 60, 45))
    bot = np.clip((yy - 0.5) / 0.5, 0.0, 1.0) * 0.30 * np.ones((1, W), np.float32)
    lin = mix(lin, bot, (60, 50, 38))
    lin = match_mean(lin, BARRICADE_MATTRESS_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def barricade_plywood():
    """Sheathing plywood: Wood088 (fine straight grain, turned so it runs
    down the sheet) graded to the old canvas, under the old painter's long
    grain, the cathedral arches a rotary-cut log leaves (nested, opening to
    the floor), a football patch or two, the grey wash of years, the dark
    dirt toward the floor, a tide line across the foot, the blotches low
    down and the nails along its edges, graded to the old canvas's mean
    (124.3, 107.7, 83.9). Clamp."""
    W, H = 256, 512
    rng = np.random.default_rng(7401)
    img = _cut_photo("Wood088", W, H, rot=1, sigma=120.0, contrast=0.65)
    lin = match_mean(T.to_lin(img), BARRICADE_PLYWOOD_TARGET, sat=0.45, warm=1.0)

    # the long grain between the arches
    def fine(d):
        for _ in range(90):
            x = rng.uniform(0, W)
            a = 0.04 + rng.uniform(0, 0.08)
            d.line([(x, 0), (x + rng.uniform(-3, 3), H)], fill=int(255 * a), width=1)
    lin = mix(lin, _barricade_mask(W, H, fine, blur=0.4), (90, 68, 42))

    # the cathedral figure: nested arches opening to the floor
    cx = rng.uniform(0.30, 0.55) * W
    top = rng.uniform(0.22, 0.45) * H
    arches = []
    for k in range(6):
        half = 10.0 + k * rng.uniform(9.0, 12.5)
        y0 = top + k * rng.uniform(15.0, 20.0)
        arches.append((half, y0, 0.30 + rng.uniform(0, 0.20), int(round(1.8 + rng.uniform(0, 2.0)))))

    def cathedrals(d):
        for half, y0, a, wd in arches:
            pts = []
            for t in np.linspace(0.0, 1.0, 16):
                bx = (1 - t) ** 3 * (cx - half) + 3 * (1 - t) ** 2 * t * (cx - half) + 3 * (1 - t) * t * t * (cx - half * 0.4) + t ** 3 * cx
                by = (1 - t) ** 3 * H + 3 * (1 - t) ** 2 * t * (y0 + 60.0) + 3 * (1 - t) * t * t * y0 + t ** 3 * y0
                pts.append((bx, by))
            for t in np.linspace(0.0, 1.0, 16):
                bx = (1 - t) ** 3 * cx + 3 * (1 - t) ** 2 * t * (cx + half * 0.4) + 3 * (1 - t) * t * t * (cx + half) + t ** 3 * (cx + half)
                by = (1 - t) ** 3 * y0 + 3 * (1 - t) ** 2 * t * y0 + 3 * (1 - t) * t * t * (y0 + 60.0) + t ** 3 * H
                pts.append((bx, by))
            d.line(pts, fill=int(255 * a), width=wd)
    lin = mix(lin, _barricade_mask(W, H, cathedrals, blur=0.7), (96, 70, 42))

    # a football patch or two where a knot was cut out
    patches = [(rng.uniform(0, W), rng.uniform(0, H)) for _ in range(2)]
    lin = mix(lin, _barricade_mask(W, H, lambda d: [d.ellipse([x - 7.0, y - 18.0, x + 7.0, y + 18.0], fill=int(255 * 0.62)) for x, y in patches]), (168, 143, 104))
    lin = mix(lin, _barricade_mask(W, H, lambda d: [d.ellipse([x - 7.0, y - 18.0, x + 7.0, y + 18.0], outline=int(255 * 0.6), width=1) for x, y in patches]), (68, 50, 30))

    # years: greyed all over
    lin = mix(lin, np.full((H, W), 0.28, np.float32), (85, 82, 74))
    # darker and dirtier toward the floor
    yy = (np.arange(H, dtype=np.float32) / H)[:, None]
    low = np.clip((yy - 0.6) / 0.4, 0.0, 1.0) * 0.55 * np.ones((1, W), np.float32)
    lin = mix(lin, low, (46, 39, 29))

    # a tide line across the foot
    ty = H - 40.0 - rng.uniform(0, 30.0)
    tide_pts = [(0.0, float(ty))]
    x = 0.0
    while x < W:
        x += 8.0
        tide_pts.append((x, float(ty + np.sin(x * 0.05) * 5.0 + rng.uniform(-1.5, 1.5))))
    lin = mix(lin, _barricade_mask(W, H, lambda d: d.line(tide_pts, fill=int(255 * 0.45), width=2), blur=0.5), (68, 54, 38))

    # blotches low
    blobs = []
    for _ in range(100):
        bx, by = rng.uniform(0, W), rng.uniform(0.35, 1.0) * H
        r = 1.0 + rng.uniform(0, 4.5)
        blobs.append((bx, by, r, r, 0.0, 0.07 + rng.uniform(0, 0.14), 1.5))
    lin = mix(lin, blob_mask(H, W, blobs), (40, 34, 26))

    # nails along the edges, every foot or so
    nail_pts = []
    for nx in [6.0, W - 6.0]:
        t = 14.0
        while t < H - 8.0:
            nail_pts.append((nx + rng.uniform(-1, 1), t + rng.uniform(-1, 1)))
            t += 26.0 + rng.uniform(-3.0, 3.0)
    for ny in [6.0, H - 6.0]:
        t = 14.0
        while t < W - 8.0:
            nail_pts.append((t + rng.uniform(-1, 1), ny + rng.uniform(-1, 1)))
            t += 26.0 + rng.uniform(-3.0, 3.0)
    lin = mix(lin, _barricade_mask(W, H, lambda d: [d.ellipse([px - 1.4, py - 1.4, px + 1.4, py + 1.4], fill=int(255 * 0.78)) for px, py in nail_pts]), (52, 42, 35))
    lin = match_mean(lin, BARRICADE_PLYWOOD_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


def barricade_stud():
    """A 2x4: Wood098 (pine boards, cut to a band and turned so the grain
    runs its length) graded to the old canvas, under the old painter's mill
    stamp (SPF S-DRY STUD) and the dirt toward its ends, graded to the old
    canvas's mean (172.4, 147.9, 109.6). Clamp."""
    W, H = 512, 64
    rng = np.random.default_rng(7501)
    img = _cut_photo("Wood098", W, H, crop=(0.70, 0.92, 0.0, 1.0), rot=1, sigma=120.0, contrast=1.1)
    lin = match_mean(T.to_lin(img), BARRICADE_STUD_TARGET, sat=0.5, warm=1.0)

    # the mill stamp, worn
    def stamp(d):
        from PIL import ImageFont as _F
        try:
            font = _F.truetype("/System/Library/Fonts/Supplemental/Arial Bold.ttf", 12)
        except Exception:
            font = _F.load_default()
        d.text((W * 0.55, H * 0.30), "SPF  S-DRY  STUD", font=font, fill=int(255 * 0.35))
    lin = mix(lin, _barricade_mask(W, H, stamp, blur=0.3), (60, 50, 70))

    # darker, dirtier toward the ends
    xx = (np.arange(W, dtype=np.float32) / W)[None, :]
    ends = np.where(xx < 0.5, 0.18 - 0.13 * (xx / 0.5), 0.05 + 0.15 * ((xx - 0.5) / 0.5)).astype(np.float32)
    lin = mix(lin, ends, (60, 55, 45))
    lin = match_mean(lin, BARRICADE_STUD_TARGET, sat=1.0, warm=0.5)
    return T.to_srgb(np.clip(lin, 0.0, 1.0))


BARRICADE_TEXTURES = {
    "barricade_board": barricade_board,
    "barricade_pallet": barricade_pallet,
    "barricade_mattress": barricade_mattress,
    "barricade_plywood": barricade_plywood,
    "barricade_stud": barricade_stud,
}
TEXTURES.update(BARRICADE_TEXTURES)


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
        sub = 2 if name in SUB420 else 0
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

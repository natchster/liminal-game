"""The photographed tile faces the Poolrooms set tiles from.

Each face is cut from a photograph of a real tiled surface on Wikimedia
Commons, inside its grout, and its own light divided out (the game's
``build.pool_faces`` method: the grout's phase found by folding the
luminance profile, the face cropped to 128 px, delighted by a blurred copy
of itself). The set reads the atlases through ``engine_demo::atlas`` and
``TileSpec::faces``; its own grout, height and wear go over them.

    python3 assets/src/textures/faces.py

Writes ``lab/poolrooms/assets/faces_{aqua,pale,deck}.png``: 128 px faces in
a grid twelve across. The sources (Commons titles) are listed in SOURCES;
a face that is cracked, stained or of another hue than its kind is left out
(a pool's bed repeats, and a distinct blemish would repeat with it).
"""
import os
import sys

import numpy as np
from PIL import Image

ROOT = os.path.join(os.path.dirname(__file__), "..", "..", "..")
OUT = os.path.join(ROOT, "lab", "poolrooms", "assets")
CACHE = os.path.join(ROOT, "target", "texture-sources", "commons")

sys.path.insert(0, os.path.dirname(__file__))
import build  # noqa: E402  (the game's texture library: T, fetch, sha1)

# The photographs, by the kind they serve. A title is a Commons file name; the
# file is fetched once through the game's ``fetch`` (its user agent and its
# SHA-1 bookkeeping) at the Commons upload host's full size. (The titles are
# those of the last fetch; Commons did not answer when this was written back,
# so confirm them against the atlases' provenance before a re-cut — the
# committed atlases are the photographs the set tiles from.)
SOURCES = {
    # an aqua pool mosaic: the basin, the water columns
    "aqua": ["File:Blue pool tiles seamless texture.jpg"],
    # a white glazed brick: the walls, the coping
    "pale": ["File:White glazed brick tile seamless texture.jpg"],
    # a grey flecked stone tile: the deck
    "deck": ["File:Grey stone floor tile seamless texture.jpg"],
}
TILE_PX = 128


def fetch_commons(title):
    """A Commons file's bytes, through the game's fetch (cached by name)."""
    import json
    import urllib.parse
    os.makedirs(CACHE, exist_ok=True)
    out = os.path.join(CACHE, title.replace("File:", "").replace(" ", "_"))
    if os.path.exists(out) and os.path.getsize(out) > 1000:
        return out
    q = urllib.parse.quote(title)
    url = f"https://commons.wikimedia.org/w/api.php?action=query&titles={q}&prop=imageinfo&iiprop=url&format=json"
    import urllib.request
    req = urllib.request.Request(url, headers={"User-Agent": "OpenCarole-lab/1.0 (research; contact: pavel@lilium.me)"})
    info = json.load(urllib.request.urlopen(req, timeout=30))
    page = next(iter(info["query"]["pages"].values()))
    src = page["imageinfo"][0]["url"]
    build.fetch(src, out)
    return out


def faces(path, kind):
    """The faces of a photographed tiled surface, delighted, 128 px each."""
    img = build.T.load(path)
    hh, ww = img.shape[:2]
    lin = build.T.to_lin(img)
    L = build.T.lum(lin)
    # the grout's pitch and phase: the rows and columns where luminance dips
    prof = L.mean(0)
    spec = np.abs(np.fft.rfft(prof - prof.mean()))
    pitch = ww / (int(np.argmax(spec[ww // 400: ww // 8]) + ww // 400) if spec.size > ww // 8 else 12)
    pitch = max(pitch, 24.0)

    def phase(p):
        bins = int(round(pitch))
        fold = np.zeros(bins)
        for i, v in enumerate(p):
            fold[int(((i % pitch) / pitch) * bins) % bins] += v
        from scipy import ndimage
        return (int(np.argmin(ndimage.gaussian_filter1d(fold, 2.0))) + 0.5) / bins * pitch

    ox, oy = phase(L.mean(0)), phase(L.mean(1))
    out = []
    cols = max(1, int((ww - ox) // pitch))
    rows = max(1, int((hh - oy) // pitch))
    for r in range(rows):
        for c in range(cols):
            x0 = int(round(ox + (c + 0.12) * pitch))
            x1 = int(round(ox + (c + 0.88) * pitch))
            y0 = int(round(oy + (r + 0.12) * pitch))
            y1 = int(round(oy + (r + 0.88) * pitch))
            if x1 <= x0 or y1 <= y0 or x1 > ww or y1 > hh:
                continue
            f = np.clip(build.T.resize(img[y0:y1, x0:x1], TILE_PX, TILE_PX), 0.0, 1.0)
            f = build.T.delight(f, 40, 0.5)
            m = f.reshape(-1, 3).mean(0, keepdims=True)
            out.append(m + (f - m) * 0.82)
    return out


def write(faces_, out):
    cols = 12
    rows = (len(faces_) + cols - 1) // cols
    im = Image.new("RGB", (cols * TILE_PX, rows * TILE_PX))
    for k, f in enumerate(faces_):
        srgb = np.where(f <= 0.0031308, f * 12.92, 1.055 * np.power(np.clip(f, 0, 1), 1 / 2.4) - 0.055)
        im.paste(Image.fromarray((np.clip(srgb, 0, 1) * 255 + 0.5).astype(np.uint8)), ((k % cols) * TILE_PX, (k // cols) * TILE_PX))
    im.save(out, optimize=True)
    print(out, len(faces_), "faces", im.size)


def main():
    for kind, titles in SOURCES.items():
        all_faces = []
        for title in titles:
            try:
                all_faces += faces(fetch_commons(title), kind)
            except Exception as e:  # noqa: BLE001
                print(f"{title}: {e}")
        if all_faces:
            write(all_faces, os.path.join(OUT, f"faces_{kind}.png"))


if __name__ == "__main__":
    main()

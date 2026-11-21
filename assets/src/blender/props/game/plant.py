"""plant: the facility's runs where they are not the Utility Halls' (F11:
the Habitable Zone's halls, the Electrical Station, the vaults; where they
go: `world::plant_runs`; the research: docs/research/facility.md 7.2, 7.3).

Real things at their real sizes, each in its own frame, along +x from x = 0.

Duct__section   a galvanised rectangular duct's section, 30 x 18 in
                (0.762 x 0.457 m, 24 ga), 7 ft 10 in long (2.39 m: cut from
                an 8 ft sheet), open at its ends; each face cross-broken
                (the X crease, 6 mm deep, of a face over 18 in); a slip band
                at each end, half a joint's 25 mm (S-slips on the wide faces,
                drive slips on the narrow), Pittsburgh locks along its four
                corners, a 1 in girth angle round its middle (a 25-30 in
                duct is braced 4 ft from a joint); centred across (y, z)
Duct__trapeze   the trapeze it hangs from at each joint: a 2 x 2 x 3/16 in
                angle (51 mm) under it, 0.98 m across (z, centred), its top
                at y = 0, and the nuts on its two rods' ends
Tray__rails     a cable tray's two sides, 24 in apart (0.61 m), a 10 ft
                section (3.05 m): channels 4 in tall (102 mm), their webs
                outward, their bottoms at y = 0; a splice plate bolted at
                each end
Tray__floor     its bottom: a sheet of expanded metal between the rails' lower
                flanges (a picture cuts its diamonds), 3 mm thick

The Electrical Station's walls (their trays are `Run__tray`, their posts and
arms `Run__strut`, their conduits `Run__pipe` and `Run__elbow`, `lining.py`):

Conduit__coupling  a rigid conduit's threaded coupling round a conduit of
                   radius 1 along x (scaled by its radius): a sleeve 1.2
                   radii round and 2.6 long (a 2 in conduit's, 2.8 in
                   across and 2.9 in long), centred
Station__pullBox   a sheet-steel pull box, 16 x 20 x 6 in (0.41 x 0.51 x
                   0.15 m), its cover screwed on, lapping the body, an ear
                   bolted to the wall top and bottom: along the wall x, up
                   y, out of the wall z, its back at z = 0, centred in x, y
Station__switch    an enclosed safety switch of the era, a 60 A heavy-duty
                   one's 9 x 17 1/2 x 6 3/8 in (0.23 x 0.44 x 0.16 m): its door on two hinges at the
                   left, a pressed panel in it, a latch and a hasp; its
                   handle in a boss on the right side, up (on); framed as
                   the pull box
"""
from propkit import *
import propkit

IN = 0.0254
D_W, D_H, D_L = 30 * IN, 18 * IN, 2.39
CREASE = 0.006
T_W, T_H, T_L = 24 * IN, 4 * IN, 3.05


def auto(name, build, budget, smooth=35.0, flat=False):
    """A part as modelled: its frame is its own bounds, a box's."""
    shape = build()
    lo, hi = shape.bounds()
    part(name, ('box', tuple(lo), tuple(hi)), lambda: shape, smooth=smooth, budget=budget, flat=flat)


# --------------------------------------------------------------- the duct --
def crossbroken_tube(w, h, l, d):
    """An open rectangular tube along +x, each face folded in to an X: four
    triangles to a face meeting at its middle, pressed in by `d`."""
    v, f = [], []
    hw, hh = w / 2, h / 2
    # each face: its four corners going round, its outward normal
    faces = [
        ([(0, hh, -hw), (0, hh, hw), (l, hh, hw), (l, hh, -hw)], (0, 1, 0)),
        ([(0, -hh, hw), (0, -hh, -hw), (l, -hh, -hw), (l, -hh, hw)], (0, -1, 0)),
        ([(0, -hh, hw), (l, -hh, hw), (l, hh, hw), (0, hh, hw)], (0, 0, 1)),
        ([(0, hh, -hw), (l, hh, -hw), (l, -hh, -hw), (0, -hh, -hw)], (0, 0, -1)),
    ]
    for corners, n in faces:
        base = len(v)
        for c in corners:
            v.append(c)
        cx = sum(c[0] for c in corners) / 4
        cy = sum(c[1] for c in corners) / 4
        cz = sum(c[2] for c in corners) / 4
        v.append((cx - n[0] * d, cy - n[1] * d, cz - n[2] * d))
        m = base + 4
        for i in range(4):
            f.append((base + i, base + (i + 1) % 4, m))
    # (wound outward by hand, each face going round as seen from outside:
    # recalculating an open tube's normals may turn faces in)
    return propkit.Shape(v, f)


def ring(w, h, t, l, x):
    """A band round the duct at `x`, `l` along it and `t` proud of it."""
    hw, hh = w / 2 + t, h / 2 + t
    top = box(l, t, 2 * hw).move(x=x, y=h / 2 + t / 2)
    bot = box(l, t, 2 * hw).move(x=x, y=-h / 2 - t / 2)
    s1 = box(l, h, t).move(x=x, z=w / 2 + t / 2)
    s2 = box(l, h, t).move(x=x, z=-w / 2 - t / 2)
    return top + bot + s1 + s2


def duct():
    body = crossbroken_tube(D_W, D_H, D_L, CREASE)
    # the slip bands: half a 25 mm joint at each end, 3 mm proud
    bands = ring(D_W, D_H, 0.003, 0.0125, 0.00625) + ring(D_W, D_H, 0.003, 0.0125, D_L - 0.00625)
    # the Pittsburgh locks: a 6 mm bead along each corner
    beads = propkit.Shape()
    for (y, z) in [(1, 1), (1, -1), (-1, 1), (-1, -1)]:
        beads = beads + box(D_L, 0.006, 0.006).move(x=D_L / 2, y=y * (D_H / 2 + 0.002), z=z * (D_W / 2 + 0.002))
    # the girth angle round its middle, 1 in
    girth = ring(D_W, D_H, 0.0254, 0.0032, D_L / 2) + ring(D_W, D_H, 0.0032, 0.0254, D_L / 2 + 0.0127)
    return body + bands + beads + girth


def duct_trapeze():
    a = 0.051
    t = 0.0048
    across = 0.98
    # an angle: its horizontal leg at the top (y = 0 down to -t), its
    # vertical leg hanging below
    leg_h = box(a, t, across).move(y=-t / 2)
    leg_v = box(t, a, across).move(x=-a / 2 + t / 2, y=-a / 2)
    nuts = cyl(0.009, 0.009, 0.012, seg=6, bevel_r=0).move(y=-t - 0.006, z=across / 2 - 0.04) + \
        cyl(0.009, 0.009, 0.012, seg=6, bevel_r=0).move(y=-t - 0.006, z=-across / 2 + 0.04)
    return leg_h + leg_v + nuts


# --------------------------------------------------------------- the tray --
def channel(l, h, flange, t, side):
    """A C-channel along +x from 0 to l, its web at z = 0, its flanges
    pointing toward -side (inward)."""
    web = box(l, h, t).move(x=l / 2, y=h / 2)
    top = box(l, t, flange).move(x=l / 2, y=h - t / 2, z=-side * flange / 2)
    bot = box(l, t, flange).move(x=l / 2, y=t / 2, z=-side * flange / 2)
    return web + top + bot


def tray_rails():
    t = 0.003
    flange = 0.035
    s = propkit.Shape()
    for side in (1, -1):
        z = side * T_W / 2
        s = s + channel(T_L, T_H, flange, t, side).move(z=z)
        # splice plates outside the web at each end, two bolts each
        for x in (0.06, T_L - 0.06):
            s = s + box(0.12, T_H * 0.8, 0.004).move(x=x, y=T_H * 0.5, z=z + side * 0.004)
            for dx in (-0.03, 0.03):
                s = s + cyl(0.006, 0.006, 0.012, seg=6, bevel_r=0).rot(x=math.pi / 2).move(x=x + dx, y=T_H * 0.5, z=z + side * 0.01)
    return s


def tray_floor():
    return box(T_L, 0.003, T_W - 0.012).move(x=T_L / 2, y=0.0045)


# ------------------------------------------------- the Electrical Station --
PB_W, PB_H, PB_D = 16 * IN, 20 * IN, 6 * IN
SW_W, SW_H, SW_D = 9 * IN, 17.5 * IN, 6.375 * IN


def conduit_coupling():
    # a sleeve, its ends' edges eased; along x
    return cyl(1.2, 1.2, 2.6, seg=12, bevel_r=0.1, bevel_seg=1).rot(z=math.pi / 2)


def pull_box():
    t = 0.004
    body = box(PB_W, PB_H, PB_D - t).move(z=(PB_D - t) / 2)
    # the cover laps the body 6 mm all round, its screws along its edges
    cover = rbox(PB_W + 0.012, PB_H + 0.012, t, r=0.0015, seg=1).move(z=PB_D - t / 2)
    screws = propkit.Shape()
    for (x, y) in [(-1, -1), (-1, 0), (-1, 1), (1, -1), (1, 0), (1, 1), (0, -1), (0, 1)]:
        sx = x * (PB_W / 2 - 0.012)
        sy = y * (PB_H / 2 - 0.012)
        screws = screws + cyl(0.0055, 0.0055, 0.003, seg=6, bevel_r=0).rot(x=math.pi / 2).move(x=sx, y=sy, z=PB_D + 0.0015)
    # an ear top and bottom, bolted to the wall
    ears = propkit.Shape()
    for y in (1, -1):
        ears = ears + box(0.05, 0.035, 0.003).move(y=y * (PB_H / 2 + 0.0175), z=0.0015)
        ears = ears + cyl(0.008, 0.008, 0.006, seg=6, bevel_r=0).rot(x=math.pi / 2).move(y=y * (PB_H / 2 + 0.02), z=0.006)
    return body + cover + screws + ears


def safety_switch():
    t = 0.012
    body = rbox(SW_W, SW_H, SW_D - t, r=0.003, seg=1).move(z=(SW_D - t) / 2)
    # its door, a little in from the body's edge, a pressed panel in it
    door = rbox(SW_W - 0.006, SW_H - 0.006, t, r=0.004, seg=1).move(z=SW_D - t / 2)
    panel = rbox(SW_W - 0.08, SW_H - 0.13, 0.004, r=0.008, seg=2).move(y=-0.01, z=SW_D + 0.002)
    # two hinges at its left, their knuckles proud
    hinges = propkit.Shape()
    for y in (0.15, -0.15):
        hinges = hinges + cyl(0.0065, 0.0065, 0.055, seg=8, bevel_r=0).move(x=-SW_W / 2 - 0.003, y=y, z=SW_D - 0.006)
    # the latch at its right, and a hasp under it for a padlock
    latch = rbox(0.022, 0.055, 0.012, r=0.002, seg=1).move(x=SW_W / 2 - 0.028, y=0.0, z=SW_D + 0.006)
    hasp = box(0.006, 0.03, 0.022).move(x=SW_W / 2 - 0.028, y=-0.05, z=SW_D + 0.011)
    # the handle: a boss on the right side and a lever up from it, its grip
    hz = SW_D * 0.5
    boss = cyl(0.024, 0.024, 0.018, seg=14, bevel_r=0.002).rot(z=math.pi / 2).move(x=SW_W / 2 + 0.009, y=0.06, z=hz)
    lever = rbox(0.014, 0.12, 0.026, r=0.003, seg=1).move(x=SW_W / 2 + 0.025, y=0.06 + 0.055, z=hz)
    grip = cyl(0.013, 0.013, 0.05, seg=10, bevel_r=0.004).rot(z=math.pi / 2).move(x=SW_W / 2 + 0.032, y=0.06 + 0.115, z=hz)
    return body + door + panel + hinges + latch + hasp + boss + lever + grip


auto('Duct__section', duct, 900)
auto('Duct__trapeze', duct_trapeze, 200)
auto('Tray__rails', tray_rails, 900)
auto('Tray__floor', tray_floor, 40)
auto('Conduit__coupling', conduit_coupling, 120)
auto('Station__pullBox', pull_box, 500)
auto('Station__switch', safety_switch, 700)

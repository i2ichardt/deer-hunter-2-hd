# The nine weapons: read by weapons_blender.py, whose helpers these use.
# Long guns share one layout: the bore near z 0.025, the grip at y 0, the fore-end around y -0.45,
# so that the hands of the library fit all of them.


def scope(y0, y1, z, tube_r=0.0130, eye_r=0.0215, bell_r=0.0245, mounts=(0.3, 0.68), base=0.036):
    """A telescopic sight, from its eyepiece at y0 to its far end at y1 (y1 < y0)."""
    n = y1 - y0
    Y = lambda t: y0 + n * t
    line = [(Y(0.0), eye_r - 0.0030), (Y(0.0), eye_r - 0.0006), (Y(0.006), eye_r), (Y(0.05), eye_r), (Y(0.055), eye_r - 0.0012), (Y(0.066), eye_r - 0.0012), (Y(0.071), eye_r), (Y(0.12), eye_r), (Y(0.185), eye_r - 0.0030), (Y(0.190), eye_r - 0.0045), (Y(0.200), eye_r - 0.0045), (Y(0.205), eye_r - 0.0028), (Y(0.262), eye_r - 0.0028), (Y(0.268), eye_r - 0.0050), (Y(0.285), tube_r), (Y(0.72), tube_r), (Y(0.76), tube_r + 0.0018), (Y(0.86), bell_r - 0.0012), (Y(0.89), bell_r), (Y(0.975), bell_r), (Y(0.98), bell_r + 0.0008), (Y(0.997), bell_r + 0.0008), (Y(1.0), bell_r), (Y(1.0), bell_r - 0.0028), (Y(0.97), bell_r - 0.0032)]
    out = [lathe("scope", line, black(), (0, z), 64)]
    out.append(lathe("inside", [(Y(0.0), eye_r - 0.0030), (Y(0.05), eye_r - 0.0045), (Y(0.05), 0.0001)], hole(), (0, z), 48))
    out.append(lathe("eye lens", [(Y(0.022), eye_r - 0.0035), (Y(0.018), eye_r * 0.5), (Y(0.0165), 0.0001)], glass(), (0, z), 48))
    out.append(lathe("far lens", [(Y(0.975), bell_r - 0.0030), (Y(0.972), 0.0001)], glass(), (0, z), 48))
    # The power ring has ribs, and so do the caps of the turrets.
    for k in range(40):
        a = 2 * math.pi * k / 40
        r = eye_r - 0.0027
        out += [straight("rib", (r * math.cos(a), Y(0.208), z + r * math.sin(a)), (r * math.cos(a), Y(0.259), z + r * math.sin(a)), 0.0007, black(), 6)]
    out.append(box("power lug", (-0.002, 0.002), (Y(0.255), Y(0.212)), (z + eye_r - 0.0035, z + eye_r + 0.0015), black(), 0.0008))
    out.append(box("power mark", (-0.0004, 0.0004), (Y(0.112), Y(0.095)), (z + eye_r - 0.0003, z + eye_r + 0.0002), white(), 0))
    m = Y(0.49)
    out.append(lathe("saddle", [(m + 0.021, tube_r), (m + 0.019, tube_r + 0.0030), (m - 0.019, tube_r + 0.0030), (m - 0.021, tube_r)], black(), (0, z), 48))
    for way in ((0, 1), (-1, 0)):
        cap = [(0, 0.0128), (0.007, 0.0128), (0.0075, 0.0116), (0.0085, 0.0116), (0.009, 0.0140), (0.0205, 0.0140), (0.0215, 0.0130), (0.0215, 0.0001)]
        parts = [lathe("turret", cap, black(), (0, 0), 40)]
        parts += [straight("rib", (0.0139 * math.cos(a), 0.0098, 0.0139 * math.sin(a)), (0.0139 * math.cos(a), 0.0198, 0.0139 * math.sin(a)), 0.0006, black(), 6) for a in (2 * math.pi * k / 28 for k in range(28))]
        turn = Euler((math.pi / 2, 0, 0)) if way[1] else Euler((0, 0, math.pi / 2))
        for o in parts:
            o.data.transform(Matrix.Translation((way[0] * tube_r * 0.86, m, z + way[1] * tube_r * 0.86)) @ turn.to_matrix().to_4x4())
        out += parts
    # A flat knob on the left sets the distance.
    side = lathe("side knob", [(0, 0.0125), (0.0060, 0.0125), (0.0066, 0.0134), (0.0110, 0.0134), (0.0118, 0.0124), (0.0118, 0.0095), (0.0113, 0.0092), (0.0113, 0.0001)], black(), (0, 0), 40)
    side.data.transform(Matrix.Translation((tube_r * 0.86, m, z)) @ Euler((0, 0, -math.pi / 2)).to_matrix().to_4x4())
    out.append(side)
    for t in mounts:
        y = Y(t)
        out.append(lathe("ring", [(y + 0.0075, tube_r), (y + 0.0075, tube_r + 0.0030), (y + 0.0065, tube_r + 0.0040), (y - 0.0065, tube_r + 0.0040), (y - 0.0075, tube_r + 0.0030), (y - 0.0075, tube_r)], black(), (0, z), 48))
        out.append(box("foot", (-0.0085, 0.0085), (y - 0.0075, y + 0.0075), (base - 0.002, z - tube_r + 0.001), black(), 0.0015))
        out.append(box("clamp", (-0.0125, 0.0125), (y - 0.0085, y + 0.0085), (base - 0.002, base + 0.0055), black(), 0.0015))
        for s in (-1, 1):
            out.append(box("ear", (s * (tube_r + 0.0005), s * (tube_r + 0.0062)), (y - 0.0062, y + 0.0062), (z - 0.0045, z + 0.0045), black(), 0.0012))
            for dy in (-0.0033, 0.0033):
                screw = lathe("screw", [(0, 0.0017), (0.0008, 0.0017), (0.0008, 0.0009), (0.0003, 0.0009), (0.0003, 0.0001)], steel(), (0, 0), 12)
                screw.data.transform(Matrix.Translation((s * (tube_r + 0.0034), y + dy, z + 0.0043)) @ Euler((math.pi / 2, 0, 0)).to_matrix().to_4x4())
                out.append(screw)
        nut = lathe("nut", [(0, 0.0046), (0.003, 0.0046), (0.0035, 0.0040), (0.0035, 0.0001)], black(), (0, 0), 6)
        nut.data.transform(Matrix.Translation((0.0125, y, base + 0.0018)) @ Euler((0, 0, -math.pi / 2)).to_matrix().to_4x4())
        out.append(nut)
    return out


def panel(name, y0, y1, z0, z1, half, m, out=0.0006, slant=0.012):
    """A field of checkering on both sides of a stock: `half(y, z)` is the stock's half width."""
    parts = []
    for s in (-1, 1):
        rows, cols, v = 8, 14, []
        for i in range(rows + 1):
            for j in range(cols + 1):
                z = z0 + (z1 - z0) * i / rows
                y = y0 + (y1 - y0) * j / cols + slant * (i / rows - 0.5)
                v.append((s * (half(y, z) + out), y, z))
        f = [(i * (cols + 1) + j, i * (cols + 1) + j + 1, (i + 1) * (cols + 1) + j + 1, (i + 1) * (cols + 1) + j) for i in range(rows) for j in range(cols)]
        parts.append(mesh(name, v, f, m))
    return parts


def section(sections):
    """The stock's half width at a place, for what lies on it."""
    line = spline(sections, 12)

    def half(y, z):
        s = min(line, key=lambda s: abs(s[0] - y))
        t = min(abs((z - s[1]) / s[3]), 0.98)
        return s[2] * (1 - t ** s[4]) ** (1 / s[4])

    return half


def guard(y0, y1, z, drop=0.030, m=None, wide=0.0045):
    n = (y0 + y1) / 2
    return tube("guard", [(0, y0, z), (0, y0 - 0.004, z - drop * 0.75), (0, n, z - drop), (0, y1 + 0.004, z - drop * 0.75), (0, y1, z)], 0.0030, m or blued(), 12, 6, wide / 0.0045)


def trigger(y, z, m=None):
    return tube("trigger", [(0, y, z), (0, y - 0.002, z - 0.010), (0, y - 0.007, z - 0.020)], [0.0026, 0.0022, 0.0018], m or steel(), 10, 5)


def swivel(y, z):
    return [straight("stud", (0, y, z + 0.004), (0, y, z - 0.005), 0.0026, blued(), 10), tube("loop", [(-0.011, y, z - 0.004), (-0.012, y, z - 0.013), (0.012, y, z - 0.013), (0.011, y, z - 0.004)], 0.0013, blued(), 8, 5)]


def bead(y, z, ramp=0.012, m=None):
    return [box("ramp", (-0.004, 0.004), (y - 0.012, y + 0.018), (z - ramp, z - 0.004), blued(), 0.0015), box("blade", (-0.0011, 0.0011), (y - 0.006, y + 0.008), (z - 0.006, z - 0.0015), blued(), 0.0003), ball("bead", (0, y + 0.007, z), 0.0019, m or brass())]


def leaf(y, z, foot):
    """An open rear sight with a notch."""
    v = [(-0.009, foot), (0.009, foot), (0.009, z + 0.0032), (0.0028, z + 0.0032), (0.0009, z - 0.0012), (-0.0009, z - 0.0012), (-0.0028, z + 0.0032), (-0.009, z + 0.0032)]
    return [rings("leaf", [[(x, y + d, h) for x, h in v] for d in (-0.0012, 0.0012)], blued(), bevel=0.0003), box("leaf foot", (-0.007, 0.007), (y - 0.022, y + 0.004), (foot - 0.004, foot + 0.003), blued(), 0.001)]


def flash(y, z, size=1.0):
    """The burst of a shot: thin cones of light."""
    out, r = [], random.Random(7)
    for k in range(9):
        a, long = 2 * math.pi * k / 9 + r.random() * 0.4, (0.05 + 0.08 * r.random()) * size
        out.append(straight("burst", (0, y - 0.004, z), (math.cos(a) * long * 0.7, y - long * 1.2, z + math.sin(a) * long * 0.7), [0.010 * size, 0.0004], fire(), 7))
    out.append(straight("jet", (0, y, z), (0, y - 0.24 * size, z), [0.017 * size, 0.0006], fire(), 9))
    return out


def relook(parts, table, rest=None):
    """New materials for the library's parts, by the start of their names."""
    for o in parts:
        name = o.name.split(".", 1)[1]
        m = next((m for k, m in table.items() if name.startswith(k)), rest)
        o.data.materials.clear()
        o.data.materials.append(m)
    return parts


# ---- .30-06 bolt action

# After the drawing sheet: `at` turns its pixels into metres, with the grip at y 0.

def at(px, py=332.0):
    return (620 - px) * 0.000535, 0.0245 + (332 - py) * 0.000535


def profile(rows):
    """Sections of a stock from (x, top, bottom) in the sheet's pixels, half width and squareness."""
    return [(at(px)[0], (at(0, top)[1] + at(0, low)[1]) / 2, half, (low - top) * 0.000535 / 2, q) for px, top, low, half, q in rows]


def checks(rows, half, m, out=0.0005):
    """Checkering between an upper and a lower edge: (y, lower z, upper z) along the stock."""
    parts, line = [], spline([list(r) for r in rows], 5)
    for s in (-1, 1):
        v = [(s * (half(y, a + (b - a) * k / 8) + out), y, a + (b - a) * k / 8) for y, a, b in line for k in range(9)]
        parts.append(mesh("checks", v, [(i * 9 + k, i * 9 + k + 1, i * 9 + k + 10, i * 9 + k + 9) for i in range(len(line) - 1) for k in range(8)], m))
    return parts


def rifle3006():
    w = Weapon()
    rows = [(148, 392, 631, 0.0205, 2.5), (200, 387, 615, 0.0220, 2.5), (250, 374, 599, 0.0222, 2.5), (290, 371, 587, 0.0220, 2.5), (400, 371, 553, 0.0212, 2.4), (500, 371, 523, 0.0200, 2.3), (540, 372, 536, 0.0195, 2.2), (565, 380, 551, 0.0185, 2.2), (590, 392, 554, 0.0175, 2.2), (615, 393, 552, 0.0170, 2.2), (640, 387, 508, 0.0168, 2.2), (665, 379, 477, 0.0170, 2.2), (700, 367, 455, 0.0180, 2.3), (750, 350, 439, 0.0210, 2.6), (800, 341, 436, 0.0235, 3.0), (860, 336, 435, 0.0250, 3.2), (1000, 335, 432, 0.0250, 3.2), (1100, 335, 426, 0.0245, 3.0), (1250, 335, 416, 0.0225, 2.8), (1400, 335, 406, 0.0205, 2.6), (1530, 335, 398, 0.0190, 2.5)]
    stock = profile(rows)
    tip = profile([(1530, 335, 398, 0.0190, 2.5), (1600, 335, 393, 0.0182, 2.4), (1632, 337, 389, 0.0168, 2.3), (1646, 344, 381, 0.0125, 2.2), (1650, 354, 371, 0.0060, 2.0)])
    half = section(stock)
    w.add("gun", loft("stock", stock, walnut(), 56, 5), loft("tip", tip, stuff("horn"), 56, 5))
    w.add("gun", loft("spacer", profile([(140, 392, 634, 0.0207, 2.5), (149, 391, 632, 0.0208, 2.5)]), black(), 48, 2), loft("pad", profile([(103, 400, 632, 0.0190, 2.4), (106, 393, 638, 0.0205, 2.5), (141, 391, 635, 0.0207, 2.5)]), rubber(), 48, 4))
    w.add("gun", loft("grip cap", [(0.000, -0.0915, 0.0150, 0.0030, 2.5), (0.043, -0.0850, 0.0150, 0.0030, 2.5)], black(), 32, 2))
    z = lambda py: at(0, py)[1]
    w.add("gun", checks([(at(1165)[0], z(390), z(391)), (at(1185)[0], z(400), z(349)), (at(1300)[0], z(398), z(348)), (at(1440)[0], z(388), z(349)), (at(1480)[0], z(366), z(364))], half, checkered()))
    w.add("gun", checks([(at(552)[0], z(520), z(470)), (at(590)[0], z(530), z(420)), (at(618)[0], z(528), z(402)), (at(645)[0], z(488), z(390)), (at(690)[0], z(440), z(378)), (at(716)[0], z(392), z(374))], half, checkered()))
    bore = 0.0245
    w.add("gun", lathe("barrel", [(at(1165)[0], 0.0150), (at(1230)[0], 0.0146), (at(1400)[0], 0.0112), (at(1650)[0], 0.0100), (at(2190)[0], 0.0092), (at(2194)[0], 0.0085), (at(2194)[0], 0.0050), (at(2170)[0], 0.0042)], blued(), (0, bore), 64), lathe("bore", [(at(2192)[0], 0.0045), (at(2180)[0], 0.0001)], hole(), (0, bore), 24))
    # The receiver is open at its right, where the bolt shows.
    w.add("gun", lathe("bridge", [(at(826)[0], 0.0102), (at(828)[0], 0.0158), (at(904)[0], 0.0158), (at(905)[0], 0.0102)], blued(), (0, bore), 64), lathe("ring", [(at(1069)[0], 0.0102), (at(1070)[0], 0.0160), (at(1166)[0], 0.0160), (at(1168)[0], 0.0150)], blued(), (0, bore), 64))
    wall = [(r * math.sin(math.radians(a)), bore + r * math.cos(math.radians(a))) for r, turn in ((0.0157, range(48, 281, 8)), (0.0125, range(272, 47, -8))) for a in turn]
    w.add("gun", rings("wall", [[(x, at(px)[0], h) for x, h in wall] for px in (904, 1071)], blued()))
    w.add("gun", box("flat", (-0.0165, 0.0165), (at(1166)[0], at(826)[0]), (0.004, 0.0185), blued(), 0.002))
    w.add("gun", box("follower", (-0.0075, 0.0075), (at(1066)[0], at(908)[0]), (0.0125, 0.0190), hole(), 0.0))
    w.add("gun", box("release", (0.0150, 0.0185), (at(912)[0], at(835)[0]), (0.0180, 0.0270), blued(), 0.0012), box("release pad", (0.0180, 0.0195), (at(905)[0], at(880)[0]), (0.0190, 0.0260), blued(), 0.0010))
    # Its tail lies flush in the wood, a wide plate with a round end.
    top = lambda px: at(px, np.interp(px, [665, 700, 750, 800, 860], [379, 367, 350, 341, 336]))[1]
    w.add("gun", loft("tang", [(at(px)[0], top(px) - 0.0072, wide, 0.0080, 3.0) for px, wide in ((835, 0.0150), (800, 0.0148), (770, 0.0138), (745, 0.0122), (725, 0.0098), (712, 0.0068), (706, 0.0030))], black(), 48, 4))
    w.add("gun", scope(at(662)[0], at(1324)[0], 0.0764, 0.0155, 0.0230, 0.0250, (0.334, 0.663), 0.0425))
    for px in (883, 1101):
        y = at(px)[0]
        w.add("gun", box("base", (-0.0105, 0.0105), (y - 0.026, y + 0.0200), (0.0360, 0.0418), black(), 0.0014))
        w.add("gun", [box("slot", (-0.0107, 0.0107), (y + d - 0.0012, y + d + 0.0012), (0.0404, 0.0419), hole(), 0.0) for d in (-0.0215, -0.0145, 0.0145)])
    for px, py in ((857, 395), (1113, 377)):
        y, h = at(px, py)
        for s in (-1, 1):
            c = [lathe("cross bolt", [(0, 0.0062), (0.0008, 0.0062), (0.0011, 0.0056), (0.0008, 0.0050), (0.0007, 0.0001)], blued(), (0, 0), 28), box("slit", (-0.0042, 0.0042), (0.0006, 0.0010), (-0.0005, 0.0005), hole(), 0.0)]
            for o in c:
                o.data.transform(Matrix.Translation((s * (half(y, h) - 0.0002), y, h)) @ Euler((0, 0, -s * math.pi / 2)).to_matrix().to_4x4())
            w.add("gun", c)
    w.add("gun", guard(at(860)[0], at(750)[0], -0.030, 0.033), trigger(at(790)[0], -0.030, blued()), box("floorplate", (-0.0125, 0.0125), (at(1085)[0], at(862)[0]), (-0.0325, -0.027), blued(), 0.0015))
    # The front sight sits in a hood on a ramp; the rear one is folded behind the scope's end.
    y0, y1 = at(2167)[0], at(2122)[0]
    w.add("gun", mesh("ramp", [(x, y, h) for x in (-0.0042, 0.0042) for y, h in ((at(2045)[0], 0.0325), (y1, 0.0440), (y0, 0.0440), (y0 - 0.002, 0.0330))], [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], blued(), 0.0006))
    hood = [(r * math.cos(math.radians(a)), 0.0462 + r * math.sin(math.radians(a))) for r, turn in ((0.0062, range(-30, 211, 12)), (0.0050, range(210, -31, -12))) for a in turn]
    w.add("gun", rings("hood", [[(x, y, h) for x, h in hood] for y in (y0, y1)], blued()), box("blade", (-0.0008, 0.0008), (y0 + 0.008, y1 - 0.008), (0.043, 0.0465), blued(), 0.0), ball("bead", (0, y1 - 0.008, 0.0470), 0.0014, brass()))
    y = at(1403)[0]
    w.add("gun", box("rear base", (-0.0065, 0.0065), (y - 0.024, y + 0.024), (0.0330, 0.0385), blued(), 0.0020), box("rear leaf", (-0.0080, 0.0080), (y - 0.001, y + 0.001), (0.0375, 0.0460), blued(), 0.0004))
    w.add("gun", swivel(at(1534)[0], z(396)), swivel(at(266)[0], z(594)))
    w.add("bolt", lathe("shroud", [(at(828)[0], 0.0105), (at(806)[0], 0.0112), (at(803)[0], 0.0104), (at(790)[0], 0.0104), (at(787)[0], 0.0112), (at(778)[0], 0.0112), (at(775)[0], 0.0095), (at(752)[0], 0.0095), (at(748)[0], 0.0108), (at(735)[0], 0.0106), (at(733)[0], 0.0096), (at(733)[0], 0.0068), (at(738)[0], 0.0066), (at(738)[0], 0.0001)], blued(), (0, bore), 56))
    w.add("bolt", lathe("striker", [(at(742)[0], 0.0045), (at(733)[0], 0.0045), (at(731)[0], 0.0038), (at(731)[0], 0.0001)], black(), (0, bore), 28))
    w.add("bolt", lathe("bolt body", [(at(826)[0], 0.0098), (at(1120)[0], 0.0098), (at(1122)[0], 0.0070)], stuff("stainless"), (0, bore), 40))
    w.add("bolt", tube("arm", [(-0.006, at(812)[0], 0.0265), (-0.0165, at(812)[0], 0.0245), (-0.0255, at(808)[0], 0.0120), (-0.0350, at(795)[0], -0.0060), (-0.0395, at(787)[0], -0.0140)], [0.0072, 0.0060, 0.0046, 0.0044, 0.0052], blued(), 24, 7), ball("knob", (-0.0410, at(785)[0], -0.0165), 0.0094, blued()))
    w.add("bolt", box("safety", (-0.0155, -0.0095), (at(830)[0], at(800)[0]), (0.0305, 0.0345), blued(), 0.0010))
    w.add("case", cartridge((0, 0, 0), 0.085, 0.006, bullet=False), loose=True)
    w.add("shell", cartridge((0, 0, 0), 0.085, 0.006), loose=True)
    w.add("flash", flash(at(2196)[0], bore), loose=True)
    return w


# ---- For the others, after their sheets

class Sheet:
    """Turns the pixels of a drawing into metres: `x0` is where the grip is, `py` the height that is
    `z` in the model, and `way` 1 where the muzzle points to the right."""

    def __init__(self, scale, x0, py, z, way=1):
        self.scale, self.x0, self.py, self.z0, self.way = scale, x0, py, z, way

    def y(self, px):
        return (self.x0 - px) * self.scale * self.way

    def z(self, py):
        return self.z0 + (self.py - py) * self.scale

    def yz(self, points):
        return [(self.y(a), self.z(b)) for a, b in points]

    def profile(self, rows):
        """Sections of a stock from (x, top, bottom, half width, squareness)."""
        return [(self.y(px), (self.z(top) + self.z(low)) / 2, half, (low - top) * self.scale / 2, q) for px, top, low, half, q in rows]

    def turned(self, line):
        """The line of a lathe from (x, radius)."""
        return [(self.y(px), r) for px, r in line]

    def checks(self, rows, half, m=None):
        """From (x, top, bottom)."""
        return checks([(self.y(px), self.z(low), self.z(top)) for px, top, low in rows], half, m or checkered())


def plate(name, points, x, m, bevel=0.0008):
    """An outline of (y, z), as thick as from x[0] to x[1]."""
    return rings(name, [[(h, y, z) for y, z in points] for h in x], m, bevel=bevel)


def bar(name, points, wide, deep, m, steps=6, q=4.0, n=24):
    """Along a line of (y, z), with a rounded rectangle across; `deep` may be one for each point."""
    deep = deep if isinstance(deep, (list, tuple)) else [deep] * len(points)
    wide = wide if isinstance(wide, (list, tuple)) else [wide] * len(points)
    line, loops, e = spline([[y, z, d, w] for (y, z), d, w in zip(points, deep, wide)], steps), [], 2 / q
    curve = lambda c: math.copysign(abs(c) ** e, c)
    for i, (y, z, d, w) in enumerate(line):
        a = Vector(line[min(i + 1, len(line) - 1)][:2]) - Vector(line[max(i - 1, 0)][:2])
        a.normalize()
        loops.append([(w * curve(math.cos(t)), y - a.y * d * curve(math.sin(t)), z + a.x * d * curve(math.sin(t))) for t in (2 * math.pi * k / n for k in range(n))])
    return rings(name, loops, m)


def across(parts, at, side=1):
    """Turns what a lathe made so that it points out of a side: 1 to the left, -1 to the right."""
    for o in parts:
        o.data.transform(Matrix.Translation(at) @ Euler((0, 0, -side * math.pi / 2)).to_matrix().to_4x4())
    return parts


def screw(at, side, r=0.0032, m=None):
    c = [lathe("screw", [(0, r), (0.0007, r), (0.0010, r * 0.85), (0.0010, 0.0001)], m or steel(), (0, 0), 20), box("slit", (-r * 0.8, r * 0.8), (0.0008, 0.0012), (-r * 0.12, r * 0.12), hole(), 0.0)]
    return across(c, at, side)


def upright(name, rows, m, n=40, q=2.4, steps=6):
    """Sections (z, front y, back y, half width) of what stands, like a revolver's grip."""
    loops, e = [], 2 / q
    curve = lambda c: math.copysign(abs(c) ** e, c)
    for z, a, b, w in spline([list(r) for r in rows], steps):
        loops.append([(w * curve(math.cos(t)), (a + b) / 2 + (b - a) / 2 * curve(math.sin(t)), z) for t in (2 * math.pi * k / n for k in range(n))])
    return rings(name, loops, m)


def spokes(name, r, m, wide=0.004, holes=6, lie=False, flat=(1.0, 1.0)):
    """A wheel with windows around x 0, its axle along x (along z if it lies)."""
    out = []
    ring = lambda a, b, h, n=56: [[(x, q * math.cos(t) * flat[0], q * math.sin(t) * flat[1]) for t in (2 * math.pi * k / n for k in range(n))] for x, q in ((-h, a), (-h, b), (-h * 0.35, b * 0.955), (h * 0.35, b * 0.955), (h, b), (h, a), (-h, a))]
    out.append(rings(name, ring(r * 0.84, r, wide), m, closed=False))
    out.append(rings(name + " hub", ring(r * 0.10, r * 0.30, wide * 1.25), m, closed=False))
    for k in range(holes):
        a = 2 * math.pi * k / holes
        c, s = math.cos(a), math.sin(a)
        out.append(rings(name + " spoke", [[(x, (d * c - h * s) * flat[0], (d * s + h * c) * flat[1]) for x, h in ((-wide * 0.7, -w), (wide * 0.7, -w), (wide * 0.7, w), (-wide * 0.7, w))] for d, w in ((r * 0.25, r * 0.10), (r * 0.55, r * 0.055), (r * 0.88, r * 0.11))], m, bevel=0.0004))
    if lie:
        for o in out:
            o.data.transform(Euler((0, math.pi / 2, 0)).to_matrix().to_4x4())
    return out


def rib(s, x0, x1, z, posts, m, wide=0.0040):
    """The ventilated rib of a shotgun: a rail on posts, from x0 to x1 in the sheet."""
    out = [box("rib", (-wide, wide), (s.y(x1), s.y(x0)), (z - 0.0026, z), m, 0.0007)]
    out += [box("post", (-0.0024, 0.0024), (s.y(px) - 0.006, s.y(px) + 0.006), (z - 0.0085, z - 0.0020), m, 0.0008) for px in posts]
    return out + [box("matting", (-wide * 0.55, wide * 0.55), (s.y(x1) + 0.004, s.y(x0) - 0.004), (z - 0.001, z + 0.0002), knurled(), 0.0)]


# ---- .243 lever action: iron sights, as the game has it

def rifle243():
    w = Weapon()
    s = Sheet(0.000917, 334, 154, 0.0265)
    butt = s.profile([(72, 197, 326, 0.0200, 2.6), (100, 194, 317, 0.0208, 2.6), (150, 188, 300, 0.0212, 2.5), (200, 183, 281, 0.0208, 2.5), (250, 180, 265, 0.0198, 2.4), (272, 180, 262, 0.0190, 2.3), (286, 184, 267, 0.0182, 2.2), (300, 190, 276, 0.0175, 2.2), (318, 193, 280, 0.0170, 2.2), (332, 191, 274, 0.0166, 2.2), (346, 186, 254, 0.0162, 2.2), (362, 181, 234, 0.0160, 2.3), (384, 175, 219, 0.0162, 2.5), (414, 168, 208, 0.0165, 3.0)])
    fore = s.profile([(586, 156, 199, 0.0180, 3.0), (610, 156, 198, 0.0200, 2.8), (700, 156, 196, 0.0205, 2.6), (800, 157, 191, 0.0185, 2.6), (866, 157, 189, 0.0165, 2.6)])
    half, front = section(butt), section(fore)
    w.add("gun", loft("butt", butt, walnut(), 56, 6), loft("fore-end", fore, walnut(), 56, 6))
    w.add("gun", loft("pad", s.profile([(57, 203, 322, 0.0185, 2.5), (60, 197, 328, 0.0198, 2.6), (73, 196, 327, 0.0201, 2.6)]), rubber(), 48, 3))
    w.add("gun", loft("grip cap", [(s.y(324), s.z(279), 0.0142, 0.0028, 2.5), (s.y(290), s.z(272), 0.0142, 0.0028, 2.5)], black(), 32, 2))
    w.add("gun", s.checks([(290, 236, 262), (304, 214, 270), (322, 203, 270), (344, 196, 244), (372, 188, 222), (404, 178, 196)], half))
    w.add("gun", s.checks([(624, 176, 177), (668, 162, 190), (712, 162, 189), (770, 174, 175)], front))
    w.add("gun", plate("receiver", s.yz([(412, 168), (421, 207), (470, 206), (520, 199), (586, 198), (587, 143), (442, 141), (434, 146)]), (-0.0158, 0.0158), blued(), 0.0022))
    w.add("gun", box("port", (-0.0163, -0.0150), (s.y(563), s.y(481)), (s.z(160), s.z(144)), hole(), 0.0))
    gate = [(s.y(529) + 0.021 * math.copysign(abs(math.cos(t)) ** 0.7, math.cos(t)), s.z(176) + 0.0083 * math.sin(t)) for t in (2 * math.pi * k / 28 for k in range(28))]
    w.add("gun", plate("gate", gate, (-0.0163, -0.0150), stuff("stainless"), 0.0004), plate("gate well", [(y * 1.0 + (y - s.y(529)) * 0.07, z + (z - s.z(176)) * 0.14) for y, z in gate], (-0.01605, -0.0150), hole(), 0.0))
    for px, py in ((424, 172), (430, 186), (452, 191), (565, 190)):
        for side in (-1, 1):
            w.add("gun", screw((side * 0.0157, s.y(px), s.z(py)), side, 0.0028, blued()))
    w.add("gun", lathe("barrel", s.turned([(586, 0.0118), (640, 0.0108), (860, 0.0084), (1148, 0.0077), (1151, 0.0070), (1151, 0.0039), (1130, 0.0036)]), blued(), (0, 0.0265), 56), lathe("bore", s.turned([(1150, 0.0038), (1146, 0.0001)]), hole(), (0, 0.0265), 24))
    tube_z = s.z(176)
    w.add("gun", lathe("magazine", s.turned([(860, 0.0086), (1118, 0.0086), (1119, 0.0079), (1122, 0.0079), (1123, 0.0089), (1138, 0.0089), (1140, 0.0078), (1140, 0.0001)]), blued(), (0, tube_z), 40))
    # Two bands hold the barrel and the magazine together.
    for px, r, low in ((819, 0.0175, 0.0170), (1073, 0.0098, 0.0104)):
        ring = [(r * math.copysign(abs(math.cos(t)) ** 0.9, math.cos(t)), (s.z(165) + ((0.0265 - s.z(165)) + 0.0092) * math.sin(t)) if math.sin(t) > 0 else (s.z(165) + ((s.z(165) - tube_z) + low) * math.sin(t))) for t in (2 * math.pi * k / 48 for k in range(48))]
        w.add("gun", rings("band", [[(x * k, y, s.z(165) + (z - s.z(165)) * k) for x, z in ring] for y, k in ((s.y(px - 6.5), 0.93), (s.y(px - 6), 1.0), (s.y(px + 6), 1.0), (s.y(px + 6.5), 0.93))], blued()))
    w.add("gun", swivel(s.y(819), s.z(194)), swivel(s.y(141), s.z(303)))
    # Sights: a hood over the blade, and a leaf with a notch on its ramp.
    top = 0.0500
    y0, y1 = s.y(1138), s.y(1110)
    w.add("gun", plate("ramp", [(s.y(1082), 0.0325), (y1, 0.0420), (y0, 0.0420), (y0 - 0.002, 0.0330)], (-0.0042, 0.0042), blued(), 0.0006))
    hood = [(r * math.cos(math.radians(a)), 0.0478 + r * math.sin(math.radians(a))) for r, turn in ((0.0070, range(-40, 221, 12)), (0.0059, range(220, -41, -12))) for a in turn]
    w.add("gun", rings("hood", [[(x, y, h) for x, h in hood] for y in (y0, y1)], blued()), box("blade", (-0.0008, 0.0008), (y0 + 0.008, y1 - 0.008), (0.041, top - 0.0008), blued(), 0.0), ball("bead", (0, y1 - 0.008, top), 0.0014, brass()))
    w.add("gun", leaf(s.y(642), top, 0.040), plate("sight ramp", [(s.y(638), 0.0360), (s.y(638), 0.0405), (s.y(668), 0.0405), (s.y(720), 0.0362)], (-0.0050, 0.0050), blued(), 0.0008))
    w.add("gun", trigger(s.y(431), s.z(206), blued()))
    w.add("hammer", tube("hammer", [(0, s.y(436), s.z(168)), (0, s.y(425), s.z(152)), (0, s.y(414), s.z(146)), (0, s.y(400), s.z(139))], [0.0058, 0.0050, 0.0040, 0.0036], blued(), 16, 6))
    for k in range(5):
        w.add("hammer", box("ridge", (-0.0036, 0.0036), (s.y(414 - k * 2.8) - 0.0006, s.y(414 - k * 2.8) + 0.0006), (s.z(142 - k * 0.9), s.z(139.5 - k * 0.9)), blued(), 0.0003))
    # The lever: its plate under the receiver, the ring around the trigger, and the long loop.
    w.add("lever", plate("lever plate", s.yz([(470, 201), (520, 197), (522, 203), (512, 214), (500, 219), (486, 215), (472, 210)]), (-0.0062, 0.0062), blued(), 0.0015), screw((-0.0063, s.y(505), s.z(209)), -1, 0.0036, blued()), screw((0.0063, s.y(505), s.z(209)), 1, 0.0036, blued()))
    w.add("lever", bar("ring", s.yz([(476, 207), (472, 224), (460, 240), (444, 246), (428, 243), (420, 233), (419, 218), (424, 207)]), 0.0048, 0.0022, blued(), 6))
    w.add("lever", bar("loop", s.yz([(421, 222), (414, 212), (398, 217), (372, 233), (350, 254), (346, 268), (353, 279), (366, 280), (384, 268), (404, 252), (418, 243), (428, 243)]), 0.0050, 0.0023, blued(), 7))
    w.add("bolt", box("bolt", (-0.0165, 0.0095), (s.y(562), s.y(482)), (s.z(161), s.z(145)), stuff("stainless"), 0.0022), box("extractor", (-0.0168, -0.0160), (s.y(562), s.y(500)), (s.z(154), s.z(151)), steel(), 0.0004))
    w.add("case", cartridge((0, 0, 0), 0.068, 0.006, bullet=False), loose=True)
    w.add("shell", cartridge((0, 0, 0), 0.068, 0.006), loose=True)
    w.add("flash", flash(s.y(1153), 0.0265), loose=True)
    return w


# ---- Shotguns

def humped(name, s, rows, wide, m):
    """A shotgun's receiver: it falls off behind to meet the grip."""
    return loft(name, s.profile([(px, top, low, wide * k, q) for px, top, low, k, q in rows]), m, 64, 6)


def pump():
    w = Weapon()
    s = Sheet(0.000577, 615, 253, 0.0295)
    butt = s.profile([(150, 324, 562, 0.0215, 2.5), (200, 320, 545, 0.0222, 2.5), (300, 311, 507, 0.0222, 2.5), (400, 301, 470, 0.0212, 2.4), (460, 296, 448, 0.0202, 2.4), (490, 294, 440, 0.0196, 2.3), (512, 293, 444, 0.0190, 2.2), (532, 295, 455, 0.0183, 2.2), (560, 302, 465, 0.0176, 2.2), (590, 303, 469, 0.0172, 2.2), (608, 298, 450, 0.0170, 2.2), (625, 290, 418, 0.0170, 2.2), (650, 278, 390, 0.0174, 2.3), (690, 261, 365, 0.0184, 2.6), (732, 252, 345, 0.0188, 3.2)])
    half = section(butt)
    w.add("gun", loft("butt", butt, walnut(), 56, 6), loft("spacer", s.profile([(148, 324, 565, 0.0216, 2.5), (151, 324, 564, 0.0217, 2.5)]), black(), 48, 2), loft("pad", s.profile([(100, 335, 568, 0.0190, 2.4), (106, 327, 577, 0.0212, 2.5), (147, 325, 566, 0.0216, 2.5)]), rubber(), 48, 4))
    w.add("gun", s.checks([(517, 400, 420), (540, 372, 434), (580, 340, 440), (612, 318, 402), (650, 296, 362), (690, 280, 330), (714, 326, 328)], half))
    w.add("gun", humped("receiver", s, [(722, 252, 345, 0.92, 3.6), (742, 240, 346, 0.97, 4.0), (770, 229, 346, 1.0, 4.4), (820, 219, 346, 1.0, 5.0), (880, 216, 346, 1.0, 5.5), (1118, 216, 348, 1.0, 5.5), (1124, 218, 347, 0.97, 5.5)], 0.0205, blued()))
    for px, py in ((764, 313), (867, 313)):
        for side in (-1, 1):
            w.add("gun", screw((side * 0.0204, s.y(px), s.z(py)), side, 0.0036, blued()))
    w.add("gun", box("port", (-0.0212, -0.0190), (s.y(1086), s.y(936)), (s.z(279), s.z(233)), hole(), 0.0), box("gate", (-0.0125, 0.0125), (s.y(1080), s.y(935)), (s.z(349.5), s.z(345)), hole(), 0.0), box("lifter", (-0.0105, 0.0105), (s.y(1070), s.y(945)), (s.z(350.5), s.z(347)), blued(), 0.0006))
    w.add("gun", lathe("barrel", s.turned([(1122, 0.0165), (1155, 0.0163), (1158, 0.0152), (1300, 0.0136), (2212, 0.0127), (2214, 0.0121), (2214, 0.0095), (2150, 0.0093)]), blued(), (0, 0.0295), 64), lathe("bore", s.turned([(2213, 0.0094), (2200, 0.0001)]), hole(), (0, 0.0295), 32))
    top = s.z(214)
    w.add("gun", rib(s, 1235, 2212, top, [1255 + 116 * k for k in range(9)], blued()), ball("bead", (0, s.y(2187), top + 0.0026), 0.0025, brass()), straight("stem", (0, s.y(2187), top - 0.001), (0, s.y(2187), top + 0.002), 0.0015, brass(), 10))
    mz = s.z(318)
    w.add("gun", lathe("magazine", s.turned([(1118, 0.0143), (1700, 0.0143), (1702, 0.0160), (1735, 0.0160), (1737, 0.0172), (1758, 0.0172), (1762, 0.0160), (1762, 0.0060), (1764, 0.0048), (1776, 0.0045), (1777, 0.0001)]), blued(), (0, mz), 48))
    w.add("gun", box("barrel ring", (-0.0068, 0.0068), (s.y(1733), s.y(1705)), (mz + 0.010, s.z(268)), blued(), 0.0022))
    w.add("gun", [straight("ridge", (0.0171 * math.cos(a), s.y(1739), mz + 0.0171 * math.sin(a)), (0.0171 * math.cos(a), s.y(1757), mz + 0.0171 * math.sin(a)), 0.0007, blued(), 6) for a in (2 * math.pi * k / 40 for k in range(40))])
    w.add("gun", plate("trigger plate", s.yz([(735, 344), (742, 358), (770, 352), (850, 352), (880, 364), (905, 362), (935, 344)]), (-0.0072, 0.0072), black(), 0.0014), bar("guard", s.yz([(752, 352), (752, 378), (772, 399), (806, 405), (838, 396), (858, 374), (872, 358)]), 0.0056, 0.0022, black(), 6), trigger(s.y(772), s.z(352), blued()))
    # The slide: grooved wood on two bars.
    fore = [(1322, 291, 362, 0.0275, 2.8), (1328, 285, 364, 0.0300, 2.7), (1360, 280, 364, 0.0308, 2.6), (1378, 273, 364, 0.0312, 2.5)]
    for k in range(13):
        x = 1382 + k * 20
        fore += [(x, 273, 364, 0.0312, 2.5), (x + 1.5, 276, 361, 0.0292, 2.5), (x + 6, 276, 361, 0.0292, 2.5), (x + 7.5, 273, 364, 0.0312, 2.5)]
    fore += [(1655, 273, 364, 0.0310, 2.5), (1680, 283, 359, 0.0288, 2.5), (1692, 296, 351, 0.0240, 2.4), (1695, 302, 346, 0.0200, 2.3)]
    # The barrel lies in a trough of it: the wood ends beside it.
    w.add("fore", loft("slide", s.profile(fore), walnut(), 56, 1))
    for side in (-1, 1):
        w.add("fore", box("slide bar", (side * 0.0118, side * 0.0142), (s.y(1330), s.y(1090)), (s.z(300), s.z(285)), steel(), 0.0005))
    w.add("bolt", box("bolt", (-0.0214, 0.0100), (s.y(1084), s.y(938)), (s.z(276), s.z(236)), stuff("stainless"), 0.0025), box("extractor", (-0.0217, -0.0210), (s.y(1084), s.y(1066)), (s.z(258), s.z(251)), hole(), 0.0004))
    w.add("shell", shell((0, 0, 0)), loose=True)
    w.add("case", shell((0, 0, 0)), loose=True)
    w.add("flash", flash(s.y(2216), 0.0295, 1.3), loose=True)
    return w


def auto():
    w = Weapon()
    s = Sheet(0.001127, 343, 150, 0.0300)
    butt = s.profile([(91, 183, 303, 0.0215, 2.5), (130, 178, 291, 0.0222, 2.5), (180, 173, 276, 0.0222, 2.5), (230, 169, 258, 0.0210, 2.4), (262, 167, 245, 0.0200, 2.4), (272, 168, 245, 0.0194, 2.3), (284, 171, 251, 0.0186, 2.2), (298, 176, 257, 0.0178, 2.2), (314, 175, 259, 0.0172, 2.2), (325, 170, 243, 0.0170, 2.2), (338, 163, 224, 0.0171, 2.3), (358, 154, 207, 0.0180, 2.6), (384, 150, 195, 0.0192, 3.2)])
    fore = s.profile([(583, 160, 204, 0.0225, 3.4), (612, 158, 205, 0.0240, 3.2), (626, 153, 205, 0.0262, 2.9), (700, 152, 205, 0.0268, 2.8), (800, 152, 204, 0.0262, 2.7), (840, 153, 203, 0.0250, 2.7), (851, 158, 200, 0.0225, 2.6)])
    half, front = section(butt), section(fore)
    w.add("gun", loft("butt", butt, walnut(), 56, 6), loft("fore-end", fore, walnut(), 56, 6))
    w.add("gun", loft("spacer", s.profile([(89, 183, 304, 0.0216, 2.5), (92, 183, 304, 0.0217, 2.5)]), black(), 48, 2), loft("pad", s.profile([(65, 188, 304, 0.0190, 2.4), (68, 184, 309, 0.0212, 2.5), (89, 183, 304, 0.0216, 2.5)]), rubber(), 48, 4))
    w.add("gun", s.checks([(277, 226, 236), (290, 212, 242), (308, 196, 244), (326, 182, 226), (346, 170, 204), (370, 160, 190), (381, 176, 177)], half))
    w.add("gun", s.checks([(652, 179, 180), (690, 178, 202), (780, 178, 201), (820, 180, 181)], front))
    w.add("gun", humped("receiver", s, [(380, 152, 194, 0.93, 3.6), (390, 146, 195, 0.97, 4.0), (412, 135, 196, 1.0, 4.5), (440, 131, 197, 1.0, 5.2), (584, 131, 199, 1.0, 5.5), (589, 132, 198, 0.97, 5.5)], 0.0212, blued()))
    w.add("gun", box("port", (-0.0218, -0.0195), (s.y(573), s.y(491)), (s.z(162), s.z(139)), hole(), 0.0), box("slot", (-0.0216, -0.0195), (s.y(492), s.y(441)), (s.z(159), s.z(155)), hole(), 0.0), box("gate", (-0.012, 0.012), (s.y(570), s.y(500)), (s.z(200.3), s.z(197)), hole(), 0.0))
    for px, py in ((403, 180), (457, 180)):
        for side in (-1, 1):
            w.add("gun", screw((side * 0.0210, s.y(px), s.z(py)), side, 0.0034, blued()))
    w.add("gun", lathe("barrel", s.turned([(588, 0.0160), (605, 0.0155), (680, 0.0132), (1146, 0.0120), (1148, 0.0114), (1148, 0.0093), (1118, 0.0092)]), blued(), (0, 0.0300), 64), lathe("bore", s.turned([(1147.5, 0.0092), (1140, 0.0001)]), hole(), (0, 0.0300), 32))
    top = s.z(131)
    w.add("gun", rib(s, 640, 1147, top, [650 + 61 * k for k in range(9)], blued()), ball("bead", (0, s.y(1133), top + 0.0026), 0.0025, brass()), straight("stem", (0, s.y(1133), top - 0.001), (0, s.y(1133), top + 0.002), 0.0015, brass(), 10))
    mz = s.z(181)
    w.add("gun", lathe("cap", s.turned([(850, 0.0175), (861, 0.0175), (862, 0.0162), (863, 0.0190), (873, 0.0190), (876, 0.0168), (876, 0.0052), (884, 0.0046), (885, 0.0001)]), black(), (0, mz), 48), [straight("ridge", (0.0190 * math.cos(a), s.y(864), mz + 0.0190 * math.sin(a)), (0.0190 * math.cos(a), s.y(872), mz + 0.0190 * math.sin(a)), 0.0008, black(), 6) for a in (2 * math.pi * k / 40 for k in range(40))])
    w.add("gun", plate("trigger plate", s.yz([(388, 194), (392, 202), (406, 199), (446, 199), (462, 207), (476, 205), (490, 195)]), (-0.0072, 0.0072), black(), 0.0014), bar("guard", s.yz([(397, 199), (397, 212), (407, 223), (424, 226), (440, 221), (450, 211), (458, 202)]), 0.0056, 0.0022, black(), 6), trigger(s.y(408), s.z(199), blued()))
    bz = (s.z(160), s.z(141))
    w.add("bolt", box("bolt", (-0.0221, 0.0120), (s.y(571), s.y(493)), bz, stuff("stainless"), 0.0030), tube("handle", [(-0.0205, s.y(552), s.z(156)), (-0.0330, s.y(552), s.z(156)), (-0.0420, s.y(549), s.z(156))], [0.0034, 0.0036, 0.0048], blued(), 16, 5))
    w.add("shell", shell((0, 0, 0)), loose=True)
    w.add("case", shell((0, 0, 0)), loose=True)
    w.add("flash", flash(s.y(1150), 0.030, 1.3), loose=True)
    return w


# ---- Bows: the hand holds the grip around (0, 0.02, -0.10); the arrow lies at x 0.0085, z -0.032

ARROW = (0.0085, -0.032)


def arrow(long, broad=True):
    """From its nock at y 0 forward."""
    x, z = 0.0, 0.0
    out = [lathe("shaft", [(0.0, 0.0001), (0.0, 0.0024), (-0.008, 0.0027), (-0.010, 0.0030), (-long, 0.0030), (-long, 0.0001)], carbon(), (x, z), 16)]
    out.append(lathe("nock", [(0.004, 0.0016), (0.001, 0.0030), (-0.012, 0.0032), (-0.014, 0.0030)], stuff("glow green"), (x, z), 14))
    out.append(lathe("wrap", [(-0.014, 0.00305), (-0.11, 0.00305)], white(), (x, z), 16))
    for k in range(3):
        a = math.radians(90 + 120 * k)
        c, s = math.cos(a), math.sin(a)
        line = [(-0.025, 0.003), (-0.030, 0.0125), (-0.045, 0.0135), (-0.085, 0.004), (-0.088, 0.003)]
        v = [(c * r - s * t, y, s * r + c * t) for t in (-0.0004, 0.0004) for y, r in line]
        out.append(mesh("vane", v, [(0, 1, 2, 3, 4), (5, 6, 7, 8, 9)] + [(i, i + 1, i + 6, i + 5) for i in range(4)], stuff("yellow" if k == 0 else "red"), smooth=False))
    out.append(lathe("head", [(-long, 0.0033), (-long - 0.022, 0.0030), (-long - 0.044, 0.0002)], steel(), (x, z), 16))
    for k in range(3 if broad else 0):
        a = math.radians(30 + 120 * k)
        c, s = math.cos(a), math.sin(a)
        v = [(c * r - s * t, y, s * r + c * t) for t in (-0.0003, 0.0003) for y, r in ((-long - 0.006, 0.003), (-long - 0.008, 0.0145), (-long - 0.040, 0.0015))]
        out.append(mesh("blade", v, [(0, 1, 2), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], stuff("stainless"), smooth=False))
    return out


def cord(r=0.0011):
    """A piece of string one metre long, from 0 along +Y: the movements stretch it."""
    return [lathe("string", [(0, r), (1, r)], string(), (0, 0), 8)]


def limb(name, points, wide, thick, x=0.0, skins=((0.0, 1.0),), m=None, steps=8):
    """A flat spring along (y, z): layers of (offset, thickness) times its own."""
    out, line = [], spline([[y, z, a, t] for (y, z), a, t in zip(points, wide, thick)], steps)
    for (off, k), look in zip(skins, m):
        loops = []
        for i, (y, z, a, t) in enumerate(line):
            d = Vector(line[min(i + 1, len(line) - 1)][:2]) - Vector(line[max(i - 1, 0)][:2])
            n = Vector((d.y, -d.x)).normalized()
            q = t * k
            loops.append([(x + h, y + n.x * (off * t + v), z + n.y * (off * t + v)) for h, v in ((-a, -q), (-a * 0.92, -q * 1.08), (a * 0.92, -q * 1.08), (a, -q), (a, q), (a * 0.92, q * 1.08), (-a * 0.92, q * 1.08), (-a, q))])
        out.append(rings(name, loops, look))
    return out


def recurve():
    w = Weapon()
    s = Sheet(0.00225, 150, 376, -0.036, -1)
    # The riser is cut out at the arrow's side, between the shelf and the upper limb.
    rows = [(501, 177, 183, 0.0240, 0), (490, 168, 186, 0.0245, 0), (478, 162, 187, 0.0240, 0), (462, 156, 187, 0.0225, 0), (446, 152, 183, 0.0190, 0), (434, 152, 187, 0.0170, 0), (424, 151, 183, 0.0155, 0), (408, 148, 174, 0.0140, 0), (396, 145, 170, 0.0140, 0), (386, 143, 172, 0.0160, 0), (380, 142, 180, 0.0180, 0), (376.5, 142, 181, 0.0180, 0)]
    cut = [(375.5, 142, 180, 0.0100, -0.0085), (360, 144, 180, 0.0095, -0.0088), (335, 148, 181, 0.0095, -0.0088), (316, 151, 184, 0.0105, -0.0082), (306, 153, 186, 0.0165, -0.0040), (298, 157, 187, 0.0215, 0), (284, 165, 186, 0.0240, 0), (272, 171, 184, 0.0242, 0), (262, 176, 180, 0.0235, 0)]

    def body(name, rows, m, part=(0.0, 1.0), more=0.0, steps=5, soft=0.62):
        loops, curve = [], lambda c: math.copysign(abs(c) ** soft, c)
        for z, a, b, wide, x in spline([[s.z(py), s.y(f), s.y(k), wide, x] for py, f, k, wide, x in rows], steps):
            y0, y1 = a + (b - a) * part[0] - more, a + (b - a) * part[1]
            # What belongs to a part keeps the whole's outline.
            loop = []
            for t in (2 * math.pi * k / 48 for k in range(48)):
                y = (a + b) / 2 - (b - a) / 2 * curve(math.sin(t))
                h = (wide + more) * curve(math.cos(t))
                loop.append((x + h, min(max(y, y0), y1), z))
            loops.append(loop)
        return rings(name, loops, m)

    for r in (rows, cut):
        w.add("gun", body("riser", r, walnut()), body("face", r, stuff("fruitwood"), (0.0, 0.34), 0.0005), body("stripe", r, white(), (0.34, 0.375), 0.0004))
    w.add("gun", box("rest", (-0.0005, 0.0165), (s.y(150), s.y(178)), (-0.0370, -0.0350), rubber(), 0.0006), plate("plate", s.yz([(156, 376), (158, 364), (163, 361), (172, 361), (176, 364), (177, 376)]), (-0.0005, 0.0018), rubber(), 0.0008))
    up = [(158, 302), (164, 275), (170, 250), (178, 224), (192, 192), (214, 158), (236, 122), (252, 92), (261, 66), (257, 46)]
    down = [(158, 462), (164, 490), (171, 512), (180, 536), (194, 566), (215, 598), (237, 632), (253, 662), (262, 690), (258, 710)]
    for sign, group, line, z in ((1, "upper", up, 288), (-1, "lower", down, 474)):
        wide = [0.0236, 0.0236, 0.0236, 0.0232, 0.0215, 0.0190, 0.0160, 0.0125, 0.0092, 0.0060]
        thick = [0.0040, 0.0040, 0.0039, 0.0036, 0.0032, 0.0029, 0.0027, 0.0027, 0.0031, 0.0040]
        w.add(group, limb("limb", s.yz(line), wide, thick, 0, ((0.0, 0.70), (-1.0, 0.38), (1.0, 0.38)), (maple(), black(), black())))
        # The wedge that the limb lies on, its bolt, and the tip with the string's groove.
        w.add("gun", limb("wedge", s.yz(line[:3]), [0.0232, 0.0232, 0.0225], [0.0075, 0.0052, 0.0010], 0, ((0.9, 1.0),), (black(),)))
        knob = lathe("limb bolt", [(0.0, 0.0165), (0.0065, 0.0165), (0.0080, 0.0150), (0.0085, 0.0060), (0.0070, 0.0050), (0.0070, 0.0001)], black(), (0, 0), 36)
        knob.data.transform(Matrix.Translation((0, s.y(154), s.z(z))) @ Euler((math.radians(-14 * sign), 0, 0)).to_matrix().to_4x4() @ Euler((0, 0, math.pi)).to_matrix().to_4x4())
        w.add("gun", knob)
        a, b = s.yz(line[-2:])
        w.add(group, tube("tip", [(0, a[0], a[1]), (0, (a[0] + b[0]) / 2 + 0.002, (a[1] + b[1]) / 2), (0, b[0], b[1]), (0, b[0] - 0.004, b[1] + sign * 0.010)], [0.0062, 0.0070, 0.0072, 0.0040], horn(), 16, 5))
    w.add("string up", cord(), loose=True)
    w.add("string down", cord(), loose=True)
    w.add("arrow", arrow(0.72), loose=True)
    return w


def compound():
    w = Weapon()
    s = Sheet(0.000738, 380, 725, -0.032, -1)
    camo = stuff("camo")
    # A machined riser: two rails with struts between them, and one piece where the hand goes. It
    # makes room for the arrow, to the right.
    zone = lambda py: -0.0120 if 400 < py < 700 else 0.0

    def rail(name, points, deep, m, wide=0.0105):
        """Like `bar`, with an x for each place."""
        parts = bar(name, s.yz(points), wide, deep, m, 6, 5.0)
        for v in parts.data.vertices:
            py = s.py - (v.co.z - s.z0) / s.scale
            t = max(0.0, min(1.0, (py - 330) / 90, (740 - py) / 50))
            v.co.x += -0.0120 * t * t * (3 - 2 * t)
        return parts

    w.add("gun", rail("front rail", [(247, 362), (292, 415), (335, 465), (360, 530), (368, 600), (369, 680), (369, 745)], 0.0060, camo), rail("back rail", [(316, 325), (352, 362), (388, 385), (410, 440), (424, 500), (425, 600), (425, 700), (424, 745)], 0.0060, camo))
    w.add("gun", rail("end", [(247, 362), (270, 335), (316, 322)], 0.0070, camo, 0.0135))
    for a, b in (((262, 372), (322, 328)), ((300, 420), (352, 362)), ((318, 440), (392, 398)), ((345, 490), (396, 412)), ((350, 495), (420, 505)), ((362, 545), (420, 505)), ((366, 585), (424, 575)), ((368, 640), (424, 582)), ((368, 660), (425, 660)), ((368, 705), (425, 700))):
        w.add("gun", rail("strut", [a, b], 0.0042, camo, 0.0088))
    w.add("gun", rail("block", [(397, 738), (397, 772)], 0.0290, camo, 0.0120))
    w.add("gun", bar("spine", s.yz([(378, 765), (376, 800), (384, 850), (398, 900), (404, 930)]), 0.0108, [0.0120, 0.0095, 0.0095, 0.0110, 0.0130], camo, 6, 4.0))
    grip = s.yz([(398, 768), (393, 800), (400, 840), (412, 880), (418, 905)])
    w.add("gun", bar("grip", grip, [0.0135, 0.0140, 0.0150, 0.0148, 0.0120], [0.0170, 0.0165, 0.0160, 0.0150, 0.0110], rubber(), 7, 2.6, 36))
    w.add("gun", bar("lower front", s.yz([(385, 905), (368, 940), (345, 990), (300, 1050), (247, 1092)]), 0.0105, 0.0060, camo, 6, 5.0), bar("lower back", s.yz([(424, 905), (428, 960), (418, 1010), (396, 1075), (355, 1115), (318, 1135)]), 0.0105, 0.0060, camo, 6, 5.0), bar("lower end", s.yz([(247, 1092), (270, 1120), (318, 1137)]), 0.0135, 0.0070, camo, 5, 5.0))
    for a, b in (((372, 935), (426, 940)), ((350, 985), (424, 985)), ((335, 1005), (402, 1062)), ((300, 1050), (400, 1065)), ((290, 1060), (330, 1132))):
        w.add("gun", bar("lower strut", s.yz([a, b]), 0.0088, 0.0042, camo, 1, 5.0))
    for f in (lambda py: py, lambda py: 1460 - py):
        w.add("gun", plate("riser end", s.yz([(px, f(py)) for px, py in ((236, 372), (228, 344), (298, 296), (326, 312), (322, 332), (262, 380))]), (-0.0125, 0.0125), camo, 0.0030))
    # Limbs in pairs, their pockets, dampers, and the cams between their ends.
    lines = {"upper": [(226, 338), (262, 300), (302, 264), (350, 233), (405, 211), (470, 191), (530, 182), (600, 181)], "lower": [(226, 1122), (262, 1160), (302, 1196), (350, 1227), (405, 1249), (470, 1269), (530, 1278), (600, 1279)]}
    for group, line in lines.items():
        k = 1 if group == "upper" else -1
        for x in (-0.0225, 0.0225):
            w.add(group, limb("limb", s.yz(line), [0.0085] * 8, [0.0058, 0.0058, 0.0056, 0.0052, 0.0048, 0.0046, 0.0050, 0.0062], x, ((0.0, 1.0),), (camo,), 5))
        z = (lambda py: py) if k == 1 else (lambda py: 1460 - py)
        for (px, py), size, turn in (((235, z(334)), 0.0165, 40), ((305, z(292)), 0.0135, 35)):
            b = box("pocket", (-0.0330, 0.0330), (-size, size), (-size * 0.75, size * 0.75), black(), 0.0040)
            b.data.transform(Matrix.Translation((0, s.y(px), s.z(py))) @ Euler((math.radians(turn * k), 0, 0)).to_matrix().to_4x4())
            w.add("gun", b)
            w.add("gun", [across([lathe("limb screw", [(0, 0.0072), (0.0020, 0.0072), (0.0026, 0.0060), (0.0026, 0.0032), (0.0012, 0.0030), (0.0012, 0.0001)], steel(), (0, 0), 24)], (side * 0.0328, s.y(px), s.z(py)), side) for side in (-1, 1)])
        w.add("gun", straight("riser link", (0, s.y(238), s.z(z(338))), (0, s.y(300), s.z(z(345))), 0.0100, black(), 16))
        for d in (-1, 0, 1):
            y, h = s.yz([(405 + d * 19, z(213 - d * 7))])[0]
            w.add(group, box("damper", (-0.0320, 0.0320), (y - 0.0048, y + 0.0048), (h - 0.0170, h + 0.0170), rubber(), 0.0025))
        axle = (s.y(586), s.z(z(181)))
        w.add(group, straight("axle", (-0.0340, *axle), (0.0340, *axle), 0.0036, steel(), 16), [across([lathe("axle cap", [(0, 0.0065), (0.0025, 0.0065), (0.0032, 0.0050), (0.0032, 0.0001)], black(), (0, 0), 20)], (side * 0.0320, *axle), side) for side in (-1, 1)])
        cam = spokes("cam", 0.0590, black(), 0.0042, 7, flat=(1.0, 1.02))
        inner = spokes("module", 0.0280, black(), 0.0085, 5)
        for o in cam:
            o.data.transform(Matrix.Translation((0, s.y(577), s.z(z(189)))))
        for o in inner:
            o.data.transform(Matrix.Translation((0, *axle)))
        w.add(f"cam {group}", cam, inner)
        w.add(f"cam {group}", across([lathe("peg", [(-0.006, 0.0050), (0.006, 0.0050), (0.0065, 0.0040), (0.0065, 0.0001)], steel(), (0, 0), 16)], (0, s.y(616), s.z(z(216)))))
    # Cables that cross beside the arrow, held away by a rod.
    for x, a, b in ((-0.0260, 533, 580), (-0.0300, 585, 533)):
        w.add("gun", tube("cable", [(-0.006, s.y(a), s.z(225)), (x * 0.75, s.y(a * 0.55 + 560 * 0.45), s.z(480)), (x, s.y(560), s.z(673)), (x * 0.75, s.y(b * 0.55 + 560 * 0.45), s.z(960)), (-0.006, s.y(b), s.z(1235))], 0.0013, string(), 10, 8))
    w.add("gun", straight("cable rod", (-0.022, s.y(425), s.z(673)), (-0.022, s.y(632), s.z(673)), 0.0046, carbon(), 18), box("cable slide", (-0.0325, -0.0170), (s.y(546), s.y(573)), (s.z(684), s.z(661)), black(), 0.0025))
    # Rest: a cup with a gap above for the arrow.
    cup = [(0.0085 + 0.0125 * math.cos(math.radians(a)), s.y(440), -0.0290 + 0.0125 * math.sin(math.radians(a))) for a in range(128, 413, 16)]
    w.add("gun", tube("rest cup", cup, 0.0030, black(), 12, 2), tube("rest arm", [(-0.0260, s.y(420), s.z(712)), (-0.0180, s.y(440), s.z(735)), (0.0010, s.y(440), s.z(742)), (0.0085, s.y(440), s.z(740))], 0.0040, black(), 12, 5), box("rest clamp", (-0.0320, -0.0210), (s.y(395), s.y(445)), (s.z(730), s.z(695)), black(), 0.0025))
    w.add("gun", across([lathe("rest wheel", [(0, 0.0130), (0.0070, 0.0130), (0.0080, 0.0115), (0.0080, 0.0001)], black(), (0, 0), 28)], (-0.0310, s.y(425), s.z(712)), -1))
    # The sight: a ring with four glowing pins.
    sx, sz = 0.0085, s.z(617)
    ring = [(s.y(237), 0.0268), (s.y(237), 0.0302), (s.y(281), 0.0302), (s.y(281), 0.0268), (s.y(237), 0.0268)]
    w.add("gun", lathe("sight ring", ring, black(), (sx, sz), 64), lathe("sight glow", [(s.y(281) - d, q) for d, q in ((0.0002, 0.0272), (0.0002, 0.0286), (0.0005, 0.0286), (0.0005, 0.0272), (0.0002, 0.0272))], stuff("glow green"), (sx, sz), 64))
    for k, c in enumerate(("glow green", "glow red", "yellow", "glow red")):
        h = sz + 0.0060 - k * 0.0062
        w.add("gun", straight("pin", (sx - 0.0275, s.y(262), h), (sx, s.y(262), h), 0.0008, black(), 8), ball("dot", (sx, s.y(263), h), 0.0014, stuff(c)))
    w.add("gun", box("sight block", (-0.0300, sx - 0.0268), (s.y(255), s.y(300)), (s.z(640), s.z(596)), black(), 0.0020), box("sight bar", (-0.0320, -0.0245), (s.y(290), s.y(405)), (s.z(624), s.z(602)), black(), 0.0018), straight("sight knob", (sx - 0.0268, s.y(263), s.z(575)), (sx - 0.0268, s.y(263), s.z(552)), 0.0062, black(), 20))
    sy = s.z(945)
    w.add("gun", lathe("stabilizer", [(s.y(350), 0.0120), (s.y(346), 0.0140), (s.y(320), 0.0140), (s.y(280), 0.0118), (s.y(240), 0.0135), (s.y(232), 0.0140)] + [(s.y(px), r) for x in (222, 208, 194, 180) for px, r in ((x + 8, 0.0128), (x + 7, 0.0158), (x - 3, 0.0158), (x - 4, 0.0128))] + [(s.y(172), 0.0145), (s.y(171), 0.0001)], rubber(), (0, sy), 36))
    w.add("gun", straight("joint", (0, s.y(345), sy), (0, s.y(400), sy), 0.0105, black(), 20), straight("side rod", (-0.018, s.y(400), sy), (-0.026, s.y(585), s.z(938)), 0.0040, carbon(), 14), lathe("side weight", [(s.y(580), 0.0050), (s.y(612), 0.0110), (s.y(652), 0.0110), (s.y(654), 0.0001)], rubber(), (-0.027, s.z(936)), 24))
    w.add("gun", tube("sling", [(0.0, s.y(372), s.z(940)), (0.020, s.y(410), s.z(925)), (0.034, s.y(462), s.z(906)), (0.020, s.y(492), s.z(900)), (0.004, s.y(480), s.z(912)), (0.0, s.y(420), s.z(938))], 0.0034, rubber(), 12, 7))
    w.add("string up", cord(), loose=True)
    w.add("string down", cord(), loose=True)
    w.add("peep", tube("peep", [(0.0045 * math.cos(a), 0, 0.0055 * math.sin(a)) for a in (2 * math.pi * k / 16 for k in range(17))], 0.0016, black(), 10, 2), loose=True)
    w.add("arrow", arrow(0.70), loose=True)
    return w


# ---- Crossbow

def crossbow():
    w = Weapon()
    s = Sheet(0.001544, 444, 183, 0.0255, -1)
    camo = stuff("camo")
    body = s.profile([(505, 186, 214, 0.0170, 3.0), (488, 184, 220, 0.0195, 3.2), (470, 186, 222, 0.0205, 3.4), (430, 190, 224, 0.0210, 3.6), (380, 190, 226, 0.0210, 3.6), (350, 192, 236, 0.0230, 3.2), (320, 194, 243, 0.0255, 3.0), (270, 194, 238, 0.0250, 3.0), (240, 194, 226, 0.0220, 3.0), (228, 194, 212, 0.0180, 3.0)])
    w.add("gun", loft("body", body, camo, 56, 5), loft("belly", s.profile([(336, 228, 246, 0.0215, 3.0), (320, 229, 246.5, 0.0225, 3.0), (262, 226, 240, 0.0220, 3.0), (240, 222, 229, 0.0180, 2.8)]), rubber(), 40, 4))
    # A deck with a groove for the arrow, from the latch to the riser.
    deck = [(-0.0150, s.z(196)), (0.0150, s.z(196)), (0.0150, 0.0235), (0.0060, 0.0255), (0.0026, 0.0230), (-0.0026, 0.0230), (-0.0060, 0.0255), (-0.0150, 0.0235)]
    w.add("gun", rings("deck", [[(x, y, z) for x, z in deck] for y in (s.y(428), s.y(132))], black()))
    w.add("gun", [box("slot", (side * 0.0149, side * 0.0153), (s.y(a), s.y(a + 34)), (s.z(192), s.z(188)), hole(), 0.0) for side in (-1, 1) for a in (258, 304, 350)])
    w.add("gun", plate("latch", s.yz([(488, 186), (474, 168), (425, 166), (418, 174), (424, 192), (486, 194)]), (-0.0175, 0.0175), black(), 0.0025), box("latch mouth", (-0.0130, 0.0130), (s.y(417.5), s.y(424)), (0.0245, 0.0335), hole(), 0.0))
    w.add("gun", plate("grip", s.yz([(425, 222), (476, 218), (476, 240), (471, 262), (478, 292), (468, 298), (446, 301), (440, 288), (436, 272), (432, 262), (430, 250), (426, 240)]), (-0.0148, 0.0148), synthetic(), 0.0060))
    w.add("gun", bar("guard", s.yz([(378, 224), (380, 240), (392, 247), (412, 248), (426, 246)]), 0.0075, 0.0026, camo, 6), trigger(s.y(400), s.z(224), black()))
    w.add("gun", [plate("safety", s.yz([(409, 206), (424, 207), (427, 211), (410, 211)]), (side * 0.0205, side * 0.0235), black(), 0.0008) for side in (-1, 1)])
    # The stock is a frame with a cheek rest.
    w.add("gun", bar("top", s.yz([(500, 197), (560, 197), (632, 196)]), 0.0135, 0.0125, camo, 3, 3.0), bar("brace", s.yz([(503, 212), (530, 226), (580, 256), (628, 281)]), 0.0115, [0.0095, 0.0085, 0.0085, 0.0105], camo, 4, 4.0), bar("back", s.yz([(630, 188), (630, 240), (629, 286)]), 0.0140, 0.0085, camo, 3, 4.0), bar("cross", s.yz([(598, 204), (606, 266)]), 0.0095, 0.0050, camo, 1, 4.0))
    w.add("gun", loft("cheek", s.profile([(613, 180, 199, 0.0170, 2.8), (606, 177, 200, 0.0195, 2.8), (560, 177, 200, 0.0200, 2.8), (534, 178, 199, 0.0195, 2.8), (526, 184, 196, 0.0165, 2.6)]), rubber(), 40, 4), loft("pad", s.profile([(634, 186, 289, 0.0170, 2.8), (640, 186, 289, 0.0180, 2.8), (648, 189, 286, 0.0165, 2.7)]), rubber(), 40, 3))
    w.add("gun", plate("scope rail", s.yz([(370, 162), (478, 162), (484, 170), (474, 172), (440, 172), (425, 168), (370, 166)]), (-0.0105, 0.0105), black(), 0.0010), [box("notch", (-0.0107, 0.0107), (s.y(374 + 9 * k), s.y(377 + 9 * k)), (s.z(163.2), s.z(161.8)), hole(), 0.0) for k in range(11)])
    w.add("gun", plate("scope foot", s.yz([(436, 164), (478, 164), (480, 178), (430, 178)]), (-0.0085, 0.0085), black(), 0.0010))
    w.add("gun", scope(s.y(495), s.y(348), s.z(140), 0.0140, 0.0195, 0.0205, (0.36, 0.70), s.z(162)))
    # The riser, the foot for cocking, and the limbs in pairs above each other.
    w.add("gun", box("riser", (-0.0400, 0.0400), (s.y(108), s.y(150)), (s.z(210), s.z(171)), black(), 0.0060), box("riser neck", (-0.0190, 0.0190), (s.y(140), s.y(235)), (s.z(208), s.z(184)), black(), 0.0040), box("under rail", (-0.0100, 0.0100), (s.y(180), s.y(222)), (s.z(219), s.z(208)), black(), 0.0020))
    fz = s.z(221)
    w.add("gun", tube("foot", [(-0.030, s.y(150), fz), (-0.066, s.y(108), fz), (-0.066, s.y(62), fz), (-0.056, s.y(54), fz), (0.056, s.y(54), fz), (0.066, s.y(62), fz), (0.066, s.y(108), fz), (0.030, s.y(150), fz)], 0.0070, black(), 16, 5, 1.0, (0, 0, 1)), box("foot plate", (-0.0330, 0.0330), (s.y(120), s.y(168)), (fz - 0.006, fz + 0.012), black(), 0.0030))
    for side, group in ((1, "left"), (-1, "right")):
        line = [(0.040, -0.500), (0.075, -0.490), (0.108, -0.478), (0.142, -0.456), (0.176, -0.424), (0.204, -0.386), (0.224, -0.350)]
        for h, z in ((0.0115, 0.0375), (0.0115, -0.0055)):
            loops = []
            pts = spline([list(p) for p in line], 5)
            for i, (x, y) in enumerate(pts):
                d = Vector(pts[min(i + 1, len(pts) - 1)]) - Vector(pts[max(i - 1, 0)])
                n, t = Vector((-d.y, d.x)).normalized() * 0.0052, i / (len(pts) - 1)
                loops.append([(side * (x + n.x * a), y + n.y * a, z + b * h * (1 - 0.25 * t)) for a, b in ((-1, -0.9), (-0.9, -1), (0.9, -1), (1, -0.9), (1, 0.9), (0.9, 1), (-0.9, 1), (-1, 0.9))])
            w.add(group, rings("limb", loops, camo))
        for d in (-0.013, 0.0, 0.013):
            c = Vector((0.142 + d * 0.75, -0.456 + d * 0.75))
            b = box("damper", (-0.0175, 0.0175), (-0.0038, 0.0038), (-0.0090, 0.0520), rubber(), 0.0020)
            b.data.transform(Matrix.Translation((side * c.x, c.y, 0)) @ Euler((0, 0, math.radians(-side * 47))).to_matrix().to_4x4())
            w.add(group, b)
        w.add("gun", plate("pocket", [(-0.505, -0.0090), (-0.505, 0.0510), (-0.452, 0.0440), (-0.452, -0.0020)], (side * 0.036, side * 0.074), black(), 0.0050), box("arm", (side * 0.016, side * 0.052), (-0.480, -0.430), (0.004, 0.0225), black(), 0.0040), straight("bumper rod", (side * 0.036, -0.470, 0.014), (side * 0.036, -0.375, 0.014), 0.0042, black(), 14), straight("bumper", (side * 0.036, -0.392, 0.014), (side * 0.036, -0.362, 0.014), 0.0082, rubber(), 20))
        at = (side * 0.222, -0.3525, 0.0160)
        wheel = spokes("wheel", 0.0355, black(), 0.0036, 6, lie=True)
        for o in wheel:
            o.data.transform(Matrix.Translation(at))
        w.add(group, wheel, straight("axle", (at[0], at[1], -0.0180), (at[0], at[1], 0.0500), 0.0032, steel(), 14))
        w.add("gun", tube("cable", [(side * 0.205, -0.372, 0.0150), (side * 0.10, -0.360, 0.0090), (0.0, -0.352, 0.0040), (-side * 0.10, -0.348, 0.0070), (-side * 0.200, -0.342, 0.0110)], 0.0014, string(), 8, 5))
    w.add("string left", cord(0.0017), loose=True)
    w.add("string right", cord(0.0017), loose=True)
    w.add("arrow", arrow(0.44), loose=True)
    return w


# ---- Flintlock

def flintlock():
    w = Weapon()
    s = Sheet(0.001292, 300, 151, 0.0265)
    curly = stuff("curly maple")
    stock = s.profile([(76, 198, 300, 0.0205, 2.6), (110, 190, 289, 0.0220, 2.6), (160, 181, 268, 0.0225, 2.5), (210, 176, 250, 0.0218, 2.4), (248, 173, 236, 0.0200, 2.3), (264, 174, 231, 0.0190, 2.2), (290, 180, 220, 0.0172, 2.1), (310, 176, 211, 0.0168, 2.1), (330, 167, 204, 0.0180, 2.3), (350, 158, 198, 0.0205, 2.8), (372, 152, 195, 0.0225, 3.2), (480, 150, 192, 0.0220, 3.0), (510, 151, 190, 0.0195, 2.6), (690, 151, 188, 0.0178, 2.5), (722, 151, 180, 0.0168, 2.4), (1112, 152, 178, 0.0155, 2.4)])
    half = section(stock)
    w.add("gun", loft("stock", stock, curly, 56, 6), loft("nose", s.profile([(1111, 152, 178.5, 0.0159, 2.4), (1153, 152, 178.5, 0.0159, 2.4)]), brass(), 48, 2))
    w.add("gun", loft("cheek piece", [(s.y(150), s.z(226), 0.0120, 0.022, 2.2), (s.y(180), s.z(222), 0.0140, 0.021, 2.2), (s.y(212), s.z(212), 0.0110, 0.012, 2.2)], curly, 32, 5))
    w["gun"][-1].data.transform(Matrix.Translation((0.0135, 0, 0)))
    # The butt plate is hollow like a crescent.
    outer, inner = [(54, 197), (62, 212), (69, 235), (71, 256), (68, 278), (62, 306)], [(110, 188), (84, 197), (78, 212), (80, 235), (81, 256), (78, 278), (70, 304)]
    w.add("gun", rings("butt plate", [[(0.0212 * k, s.y(a + (1 - abs(k)) * -2.0), s.z(b)) for a, b in outer + inner[:0:-1]] for k in (-1, -0.8, 0, 0.8, 1)], brass(), bevel=0.0008), loft("butt top", s.profile([(56, 194, 201, 0.0120, 2.2), (80, 191, 199, 0.0150, 2.2), (109, 187.5, 196, 0.0150, 2.2)]), brass(), 32, 3))
    w.add("gun", lathe("barrel", s.turned([(404, 0.0126), (1153, 0.0112), (1154, 0.0104), (1154, 0.0064), (1130, 0.0062)]), iron(), (0, 0.0265), 8, math.pi / 8), lathe("bore", s.turned([(1153.5, 0.0063), (1146, 0.0001)]), hole(), (0, 0.0265), 24))
    w.add("gun", plate("tang", s.yz([(406, 143), (404, 152), (375, 156), (352, 162), (351, 158), (376, 148), (395, 142)]), (-0.0068, 0.0068), iron(), 0.0012), lathe("tang screw", [(0, 0.0036), (0.0008, 0.0036), (0.0008, 0.0001)], steel(), (0, 0), 16))
    w["gun"][-1].data.transform(Matrix.Translation((0, s.y(372), s.z(150.5))) @ Euler((math.pi / 2, 0, 0)).to_matrix().to_4x4())
    rz = s.z(184)
    for a, b in ((690, 722), (870, 912), (1034, 1074)):
        w.add("gun", lathe("thimble", s.turned([(a, 0.0060), (a, 0.0074), (a + 3, 0.0078), (a + 5, 0.0070), (b - 5, 0.0070), (b - 3, 0.0078), (b, 0.0074), (b, 0.0060)]), brass(), (0, rz), 32))
    w.add("gun", loft("entry", s.profile([(684, 186, 190, 0.0060, 2.2), (700, 178, 190, 0.0135, 2.2), (722, 177, 190.5, 0.0100, 2.2)]), brass(), 32, 4))
    # The patch box: a lid with a hinge, and a scrolled head.
    def flat(name, points, m, out, side=-1):
        """Lies on the stock's side."""
        p = s.yz(points)
        n = len(p)
        c = (sum(y for y, _ in p) / n, sum(z for _, z in p) / n)
        v, f = [], []
        steps = (1.0, 0.75, 0.5, 0.25)
        for k in steps:
            for y, z in p:
                y, z = c[0] + (y - c[0]) * k, c[1] + (z - c[1]) * k
                v.append((side * (half(y, z) + out), y, z))
        for y, z in p:
            v.append((side * (half(y, z) - 0.001), y, z))
        v.append((side * (half(*c) + out), *c))
        for r in range(len(steps) - 1):
            f += [(r * n + i, r * n + (i + 1) % n, (r + 1) * n + (i + 1) % n, (r + 1) * n + i) for i in range(n)]
        f += [(4 * n + i, 4 * n + (i + 1) % n, (i + 1) % n, i) for i in range(n)]
        f += [(3 * n + i, 3 * n + (i + 1) % n, 5 * n) for i in range(n)]
        return mesh(name, v, f, m)

    w.add("gun", flat("patch box", [(80, 218), (92, 207), (104, 213), (118, 206), (134, 211), (148, 205), (162, 208), (163, 250), (150, 257), (138, 254), (124, 263), (108, 262), (96, 271), (84, 273), (78, 262)], brass(), 0.0008), flat("lid", [(84, 224), (161, 217), (162, 243), (86, 256)], brass(), 0.0018), flat("head", [(164, 207), (176, 204), (182, 211), (192, 206), (200, 211), (210, 210), (221, 217), (210, 224), (201, 226), (194, 235), (184, 231), (176, 241), (165, 248)], brass(), 0.0010))
    for px, py in ((94, 214), (90, 264), (157, 211), (158, 247), (203, 218), (174, 222)):
        y, z = s.y(px), s.z(py)
        w.add("gun", screw((-half(y, z) - 0.0008, y, z), -1, 0.0024, steel()))
    # The lock at its right side: plate, pan, frizzen and the cock with its flint.
    lock = [(346, 183), (350, 172), (366, 163), (386, 158), (420, 157), (462, 158), (482, 163), (491, 174), (484, 184), (462, 189), (400, 188), (366, 188)]
    w.add("gun", plate("lock", s.yz(lock), (-0.0215, -0.0262), iron(), 0.0012), [screw((-0.0262, s.y(px), s.z(py)), -1, r, steel()) for px, py, r in ((361, 181, 0.0026), (478, 173, 0.0030), (446, 184, 0.0024))])
    w.add("gun", bar("spring", s.yz([(446, 178), (470, 181), (482, 176), (466, 171), (440, 170)]), 0.0028, 0.0013, steel(), 5))
    w["gun"][-1].data.transform(Matrix.Translation((-0.0290, 0, 0)))
    w.add("gun", loft("pan", [(s.y(424), s.z(161), 0.0070, 0.0040, 2.4), (s.y(436), s.z(163), 0.0085, 0.0070, 2.4), (s.y(449), s.z(161), 0.0070, 0.0040, 2.4)], iron(), 24, 4), box("powder", (-0.0055, 0.0055), (s.y(445), s.y(428)), (s.z(159), s.z(157.6)), hole(), 0.0))
    for o in w["gun"][-2:]:
        o.data.transform(Matrix.Translation((-0.0325, 0, 0)))
    cx = -0.0325
    frizzen = bar("frizzen", s.yz([(424, 157), (440, 156.5), (450, 155), (455, 147), (461, 132), (470, 119), (478, 110)]), 0.0078, [0.0014, 0.0020, 0.0036, 0.0036, 0.0030, 0.0025, 0.0018], steel(), 6)
    foot = bar("frizzen foot", s.yz([(452, 152), (460, 160), (468, 166)]), 0.0040, [0.0036, 0.0030, 0.0018], steel(), 5)
    for o in (frizzen, foot):
        o.data.transform(Matrix.Translation((cx, 0, 0)))
    w.add("frizzen", frizzen, foot)
    swan = bar("cock", s.yz([(389, 172), (398, 164), (400, 152), (394, 142), (397, 133), (406, 131)]), 0.0042, [0.0125, 0.0100, 0.0060, 0.0052, 0.0056, 0.0044], iron(), 7, 3.0)
    jaws = [plate("jaw", s.yz([(396, 131), (426, 134), (427, 138), (396, 137)]), (-0.0085, 0.0085), iron(), 0.0014), plate("top jaw", s.yz([(400, 119), (424, 124), (424, 128), (399, 124)]), (-0.0085, 0.0085), iron(), 0.0014), plate("flint", s.yz([(404, 125), (424, 128), (433, 132), (424, 134), (404, 131)]), (-0.0070, 0.0070), stuff("lead"), 0.0008), plate("leather", s.yz([(402, 124), (420, 127), (420, 135), (402, 132)]), (-0.0076, 0.0076), stuff("horn"), 0.0010), tube("jaw screw", [(0, s.y(411), s.z(133)), (0, s.y(414), s.z(113))], 0.0024, steel(), 14, 1), ball("screw head", (0, s.y(415), s.z(110)), 0.0052, steel()), bar("comb", s.yz([(398, 134), (400, 118), (404, 110), (402, 107)]), 0.0032, [0.0034, 0.0026, 0.0026, 0.0018], iron(), 5, 3.0)]
    for o in [swan] + jaws:
        o.data.transform(Matrix.Translation((cx, 0, 0)))
    w.add("cock", swan, jaws, screw((cx - 0.0044, s.y(390), s.z(171)), -1, 0.0050, steel()))
    side = [(495, 172), (480, 166), (462, 163), (440, 165), (420, 162), (400, 166), (384, 161), (362, 166), (350, 176), (362, 182), (384, 180), (410, 184), (440, 180), (470, 182)]
    w.add("gun", flat("side plate", side, brass(), 0.0012, 1), [screw((half(s.y(px), s.z(py)) + 0.0012, s.y(px), s.z(py)), 1, 0.0046, steel()) for px, py in ((394, 172), (480, 174))])
    w.add("gun", bar("guard", s.yz([(414, 193), (410, 210), (398, 222), (376, 227), (354, 222), (344, 212), (334, 211), (312, 216), (292, 226), (290, 238), (284, 244)]), 0.0068, [0.0022, 0.0020, 0.0020, 0.0021, 0.0020, 0.0024, 0.0020, 0.0020, 0.0024, 0.0020, 0.0018], brass(), 6, 3.0), bar("guard tail", s.yz([(294, 226), (276, 226), (256, 234)]), 0.0050, 0.0016, brass(), 5, 3.0), bar("guard foot", s.yz([(414, 193), (440, 191), (462, 190.5)]), 0.0060, 0.0014, brass(), 3, 3.0))
    w.add("gun", [bar("trigger", s.yz(p), 0.0034, 0.0014, iron(), 5, 3.0) for p in ([(382, 194), (379, 206), (383, 217)], [(362, 195), (358, 208), (354, 216)])])
    top = s.z(136)
    w.add("gun", leaf(s.y(573), top, s.z(141)), plate("sight foot", s.yz([(574, 145), (574, 140), (632, 140), (638, 145)]), (-0.0052, 0.0052), iron(), 0.0008))
    w.add("gun", plate("blade", [(s.y(1119), 0.0350), (s.y(1118), top - 0.0012), (s.y(1108), top + 0.0004), (s.y(1100), top - 0.0004), (s.y(1099), 0.0350)], (-0.0012, 0.0012), brass(), 0.0004), box("blade foot", (-0.0042, 0.0042), (s.y(1121), s.y(1097)), (0.0355, 0.0385), iron(), 0.0008))
    w.add("rod", lathe("ramrod", [(0.0, 0.0001), (0.0, 0.0042), (-0.86, 0.0042), (-0.862, 0.0050), (-0.895, 0.0058), (-0.896, 0.0001)], stuff("horn"), (0, 0), 20), loose=True)
    horn_line = [(0.0, 0.0, 0.0), (0.0, 0.05, 0.004), (0.0, 0.11, 0.022), (0.0, 0.165, 0.058), (0.0, 0.195, 0.095)]
    w.add("horn", tube("powder horn", horn_line, [0.0050, 0.0105, 0.0190, 0.0270, 0.0310], stuff("lead"), 28, 8), tube("tip", [(0, -0.020, -0.001), (0, 0.004, 0.0)], [0.0030, 0.0056], brass(), 16, 1), ball("plug", (0, 0.200, 0.101), 0.0300, maple()), loose=True)
    for o in w["horn"][:1]:
        o.data.materials[0] = stuff("bone")
    w.add("ball", ball("ball", (0, 0, 0), 0.0062, lead()), lathe("patch", [(-0.004, 0.0001), (-0.004, 0.012), (-0.0046, 0.012), (-0.0046, 0.0001)], white(), (0, 0), 16), loose=True)
    w.add("flash", flash(s.y(1156), 0.0265, 1.3), loose=True)
    y, z = s.y(436), s.z(157)
    w.add("spark", [straight("burst", (cx, y, z), (cx - 0.02 * math.cos(a * 1.7), y + 0.022 * math.cos(a), z + 0.036 + 0.018 * math.sin(a * 2)), [0.006, 0.0004], fire(), 7) for a in range(6)], loose=True)
    return w


# ---- .44 Magnum: the bore at z 0.055, the grip through the fist. It has a small scope, as in the game

def magnum():
    w = Weapon()
    s = Sheet(0.00043, 896, 96, 0.055, -1)
    bore, look = 0.055, stuff("stainless")
    w.add("gun", lathe("barrel", s.turned([(650, 0.0112), (646, 0.0118), (288, 0.0118), (284, 0.0110), (284, 0.0058), (310, 0.0056)]), look, (0, bore), 56), lathe("bore", s.turned([(284.6, 0.0057), (292, 0.0001)]), hole(), (0, bore), 28))
    w.add("gun", loft("lug", s.profile([(646, 100, 149, 0.0098, 3.4), (400, 100, 149, 0.0098, 3.4), (310, 100, 149, 0.0098, 3.4), (297, 100, 149, 0.0098, 3.4), (290, 100, 149, 0.0097, 3.4), (285, 102, 146, 0.0090, 3.2)]), look, 40, 2), box("barrel rib", (-0.0058, 0.0058), (s.y(288), s.y(646)), (s.z(80), s.z(66)), look, 0.0012), box("matting", (-0.0032, 0.0032), (s.y(300), s.y(646)), (s.z(67), s.z(65.6)), knurled(), 0.0))
    w.add("gun", [box("rod slot", (side * 0.0094, side * 0.0099), (s.y(542), s.y(646)), (s.z(138), s.z(122)), hole(), 0.0) for side in (-1, 1)])
    w.add("gun", plate("front sight", s.yz([(384, 66), (332, 53), (300, 40), (290, 41), (289, 66)]), (-0.0018, 0.0018), black(), 0.0005))
    f = (-0.0105, 0.0105)
    w.add("gun", plate("strap", s.yz([(644, 66), (690, 60), (842, 56), (852, 72), (846, 78), (692, 77), (644, 80)]), f, look, 0.0016), plate("front", s.yz([(644, 63), (693, 61), (693, 188), (656, 190), (656, 176), (645, 172)]), (-0.01042, 0.01042), look, 0.0018), plate("floor", s.yz([(656, 184), (850, 182), (852, 216), (846, 219), (716, 216), (656, 219)]), (-0.01035, 0.01035), look, 0.0018), plate("back", s.yz([(816, 74), (848, 70), (868, 92), (884, 116), (910, 132), (940, 142), (957, 152), (952, 170), (915, 196), (872, 226), (846, 250), (836, 216), (822, 200)]), f, look, 0.0024))
    for px, py in ((845, 253), (752, 200)):
        w.add("gun", [screw((side * 0.0104, s.y(px), s.z(py)), side, 0.0024, look) for side in (-1, 1)])
    w.add("gun", loft("shield", [(s.y(816), s.z(129), 0.0205, 0.0215, 2.2), (s.y(822), s.z(129), 0.0200, 0.0210, 2.2), (s.y(834), s.z(126), 0.0135, 0.0170, 2.2)], look, 40, 4))
    # Walnut with checkered fields and a medal, and the steel of the frame along its back.
    grip = [(152, 924, 953, 0.0100), (170, 912, 962, 0.0118), (195, 894, 974, 0.0132), (225, 872, 987, 0.0142), (248, 858, 997, 0.0146), (268, 868, 1006, 0.0148), (290, 893, 1015, 0.0150), (320, 910, 1026, 0.0154), (360, 918, 1036, 0.0160), (400, 918, 1046, 0.0170), (432, 916, 1056, 0.0174)]
    rows = [(s.z(py), s.y(a), s.y(b) - 0.002, h) for py, a, b, h in grip]
    w.add("gun", upright("grip", rows, walnut(), 48, 2.6), upright("grip strap", [(z, b - 0.012, b + 0.0014, 0.0052) for z, a, b, h in rows], look, 24, 4.0))
    line = spline([list(r) for r in rows], 10)

    def side_of(y, z):
        _, a, b, h = min(line, key=lambda r: abs(r[0] - z))
        t = min(abs((y - (a + b) / 2) / ((b - a) / 2)), 0.98)
        return h * (1 - t ** 2.6) ** (1 / 2.6)

    w.add("gun", s.checks([(922, 268, 292), (930, 256, 372), (945, 244, 394), (968, 238, 396), (988, 248, 397), (1010, 306, 398), (1026, 372, 392)], side_of))
    for side in (-1, 1):
        y, z = s.y(984), s.z(315)
        w.add("gun", across([lathe("medal", [(0, 0.0036), (0.0010, 0.0036), (0.0014, 0.0028), (0.0010, 0.0020), (0.0010, 0.0001)], brass(), (0, 0), 24)], (side * (side_of(y, z) + 0.0003), y, z), side))
    w.add("gun", bar("guard", s.yz([(718, 210), (717, 236), (728, 268), (752, 290), (786, 296), (818, 288), (840, 266), (848, 246)]), 0.0056, 0.0021, look, 7), bar("trigger", s.yz([(786, 212), (795, 232), (788, 256), (768, 276)]), 0.0042, [0.0050, 0.0042, 0.0026, 0.0018], look, 6, 3.0))
    w.add("gun", plate("latch", s.yz([(840, 146), (852, 142), (872, 142), (892, 152), (894, 164), (878, 166), (862, 160), (844, 162)]), (0.0100, 0.0142), look, 0.0014), screw((0.0140, s.y(857), s.z(153)), 1, 0.0034, look))
    top = s.z(58)
    w.add("gun", scope(-0.004, -0.222, 0.1035, 0.0125, 0.0172, 0.0168, (0.40, 0.74), top + 0.0030), box("scope rail", (-0.0070, 0.0070), (-0.182, -0.050), (s.z(68), top + 0.0040), black(), 0.0012))
    w.add("hammer", bar("hammer", s.yz([(862, 118), (872, 104), (884, 96), (896, 96), (908, 90), (921, 88)]), 0.0042, [0.0085, 0.0075, 0.0052, 0.0030, 0.0022, 0.0018], look, 6, 3.0), [box("ridge", (-0.0044, 0.0044), (s.y(902 + 4 * k) - 0.0004, s.y(902 + 4 * k) + 0.0004), (s.z(90 - k * 0.3), s.z(85.5 - k * 0.3)), look, 0.0) for k in range(5)])
    # The cylinder turns about its own axis and swings out to the left with its crane.
    mid = s.z(130)
    back, front, size, out = s.y(814), s.y(697), 0.0226, 0.0146
    v, n = [], 144
    for y, r in ((back, size - 0.0010), (back - 0.0010, size), (back - 0.0165, size), (back - 0.0190, None), (front + 0.0050, None), (front + 0.0012, size - 0.0004), (front, size - 0.0014)):
        ring = []
        for k in range(n):
            a = 2 * math.pi * k / n
            g = max(0.0, math.cos(6 * a) - 0.45) / 0.55 if r is None else 0.0
            q = (r or size) - 0.0036 * g ** 0.8
            ring.append((q * math.sin(a), y, mid + q * math.cos(a)))
        v.append(ring)
    w.add("cylinder", rings("cylinder", v, look))
    for k in range(6):
        a = 2 * math.pi * (k + 0.5) / 6 + math.pi / 6
        c = (out * math.sin(a), mid + out * math.cos(a))
        w.add("cylinder", lathe("chamber", [(back + 0.0003, 0.0060), (back + 0.0001, 0.0001)], hole(), c, 24), lathe("mouth", [(front - 0.0002, 0.0057), (front - 0.0001, 0.0001)], hole(), c, 24))
        w.add(f"round {k + 1}", lathe("head", [(back + 0.0018, 0.0001), (back + 0.0018, 0.0020), (back + 0.0020, 0.0021), (back + 0.0020, 0.0062), (back + 0.0014, 0.0066), (back, 0.0066)], brass(), c, 28))
        b = 2 * math.pi * k / 6
        notch = (size * math.sin(b), mid + size * math.cos(b))
        w.add("cylinder", straight("notch", (notch[0], back - 0.0110, notch[1]), (notch[0], back - 0.0060, notch[1]), 0.0016, hole(), 8))
    w.add("cylinder", straight("ejector", (0, front, mid), (0, s.y(556), mid), 0.0034, look, 16), straight("ejector head", (0, s.y(566), mid), (0, s.y(548), mid), 0.0042, look, 16))
    w.add("crane", plate("crane", [(front - 0.0012, mid + 0.006), (front - 0.0012, mid - 0.030), (front - 0.0110, mid - 0.030), (front - 0.0110, mid + 0.006)], (-0.0075, 0.0075), look, 0.0020))
    w.add("shell", cartridge((0, 0, 0), 0.040, 0.0057), loose=True)
    w.add("flash", flash(s.y(282), bore, 1.1), loose=True)
    return w


WEAPONS = {"rifle3006": rifle3006, "rifle243": rifle243, "pump": pump, "auto": auto, "recurve": recurve, "compound": compound, "crossbow": crossbow, "flintlock": flintlock, "magnum": magnum}

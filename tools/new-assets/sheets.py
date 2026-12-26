"""Cuts leaves, twigs, ferns, bark and stones out of the pictures in `sheets/` and builds from
them, at their real sizes, what the woods of Michigan and Georgia need: cards of twigs, the growth
near the ground, bark that goes around a trunk, and the litter of leaves on the ground.

The pictures were made with Gemini for this game: see docs/RELEASE.md."""

import functools
import math
import pathlib

import numpy as np
from PIL import Image
from scipy import ndimage

HERE = pathlib.Path(__file__).with_name("sheets")
CARD = 1024


@functools.cache
def source(name):
    """Colours with 1 as white, and coverage; without the pale rim that cutting out has left."""
    p = np.asarray(Image.open(HERE / f"{name}.webp").convert("RGBA"), "f4") / 255
    rgb, a = p[..., :3], p[..., 3]
    solid = a > 0.8
    # The colour of the darkest pixel close by, for the last two pixels before an edge.
    light = np.where(solid, rgb.sum(2), 9)
    rim = solid & (ndimage.distance_transform_edt(solid) < 3.2)
    best, own = light.copy(), rgb.copy()
    for dy in range(-2, 3):
        for dx in range(-2, 3):
            l = np.roll(light, (dy, dx), (0, 1))
            better = rim & (l < best)
            best[better] = l[better]
            own[better] = np.roll(rgb, (dy, dx), (0, 1))[better]
    rgb = np.where(rim[..., None], own * 0.75 + rgb * 0.25, rgb)
    near = ndimage.distance_transform_edt(~solid, return_distances=False, return_indices=True)
    rgb = rgb[near[0], near[1]]
    a = np.clip((ndimage.gaussian_filter(a, 0.6) - 0.35) / 0.5, 0, 1)
    return rgb, a


class Piece:
    """Something cut out, with the point it grows from and the direction and length it has."""

    def __init__(self, sheet, box, base, tip, feet, within=None):
        rgb, a = source(sheet)
        x0, y0, x1, y1 = box
        rgb, a = rgb[y0:y1, x0:x1], a[y0:y1, x0:x1].copy()
        if within is not None:
            from PIL import ImageDraw

            m = Image.new("L", (x1 - x0, y1 - y0))
            ImageDraw.Draw(m).polygon([(x - x0, y - y0) for x, y in within], fill=255)
            a *= np.asarray(m, "f4") / 255
        self.p = np.dstack([rgb * a[..., None], a])
        self.base = np.array(base, float) - (x0, y0)
        way = np.array(tip, float) - base
        self.long, self.angle, self.feet = np.hypot(*way), math.atan2(way[1], way[0]), feet
        self.sizes = {}

    def sized(self, scale):
        """Made smaller first, so that thin things stay whole."""
        s = 0.8 ** max(0, math.floor(math.log(max(scale, 1e-3)) / math.log(0.8)))
        if s not in self.sizes:
            h, w = self.p.shape[:2]
            to = max(2, round(w * s)), max(2, round(h * s))
            self.sizes[s] = np.dstack([np.asarray(Image.fromarray(self.p[..., k]).resize(to, Image.BOX if s < 1 else Image.NEAREST)) for k in range(4)])
        return self.sizes[s], s


def stamp(canvas, piece, at, angle, scale, flip=False, tint=(1, 1, 1), squash=1.0, wrap=False, solid=1.0):
    """Lays a piece on the canvas (premultiplied colours and coverage) with its base at `at`."""
    p, s = piece.sized(scale)
    scale = scale / s
    turn = angle - (-piece.angle if flip else piece.angle)
    c, si = math.cos(turn), math.sin(turn)
    # From the piece to the canvas; the mirror goes across the piece's own up and down.
    f = -1 if flip else 1
    m = np.array([[c, -si], [si, c]]) @ np.diag([1, f]) * scale
    if squash != 1.0:
        a = np.array([math.cos(angle), math.sin(angle)])
        b = np.array([-a[1], a[0]])
        m = (np.outer(a, a) + squash * np.outer(b, b)) @ m
    base = piece.base * s
    h, w = p.shape[:2]
    corners = np.array([m @ (np.array(q) - base) + at for q in ((0, 0), (w, 0), (0, h), (w, h))])
    lo, hi = np.floor(corners.min(0)).astype(int) - 1, np.ceil(corners.max(0)).astype(int) + 2
    H, W = canvas.shape[:2]
    if not wrap:
        lo, hi = np.maximum(lo, 0), np.minimum(hi, (W, H))
    if (hi <= lo).any():
        return
    inv = np.linalg.inv(m)
    # Pixel middles of the canvas in the piece.
    off = inv @ (lo + 0.5 - at) + base - 0.5
    n = tuple(hi - lo)
    data = (inv[0, 0], inv[0, 1], off[0] + 0.5 - 0.5 * (inv[0, 0] + inv[0, 1]), inv[1, 0], inv[1, 1], off[1] + 0.5 - 0.5 * (inv[1, 0] + inv[1, 1]))
    q = np.dstack([np.asarray(Image.fromarray(p[..., k]).transform(n, Image.AFFINE, data, Image.BILINEAR)) for k in range(4)])
    q *= solid
    q[..., :3] *= tint
    ys, xs = np.arange(lo[1], hi[1]), np.arange(lo[0], hi[0])
    if wrap:
        ys, xs = ys % H, xs % W
        i = np.ix_(ys, xs)
        canvas[i] = canvas[i] * (1 - q[..., 3:]) + q
    else:
        i = np.s_[lo[1] : hi[1], lo[0] : hi[0]]
        canvas[i] = canvas[i] * (1 - q[..., 3:]) + q


def stick(canvas, points, wide, colour, rng):
    """A round twig through these points, lit from above, thinner toward its end."""
    H, W = canvas.shape[:2]
    points = np.array(points, float)
    far = np.r_[0, np.cumsum(np.hypot(*np.diff(points, axis=0).T))]
    n = max(2, int(far[-1] / max(0.8, wide[1] * 0.35)))
    for t in np.linspace(0, 1, n):
        x, y = (np.interp(t * far[-1], far, points[:, k]) for k in (0, 1))
        r = wide[0] + (wide[1] - wide[0]) * t
        x0, x1, y0, y1 = (int(np.clip(v, 0, W)) for v in (x - r - 1, x + r + 2, y - r - 1, y + r + 2))
        if x0 >= x1 or y0 >= y1:
            continue
        yy, xx = np.mgrid[y0:y1, x0:x1]
        dx, dy = xx + 0.5 - x, yy + 0.5 - y
        a = np.clip(r - np.hypot(dx, dy) + 0.5, 0, 1)[..., None]
        light = (0.8 - 0.35 * (dx * 0.4 + dy * 0.9) / max(r, 0.7))[..., None] * rng.uniform(0.9, 1.1)
        i = np.s_[y0:y1, x0:x1]
        canvas[i] = canvas[i] * (1 - a) + np.dstack([np.array(colour) * np.clip(light, 0.3, 1.3), np.ones(a.shape)]) * a


@functools.cache
def pieces():
    mi = functools.partial(Piece, "michigan")

    def ga(box, base, tip, feet, within=None):
        # Read off a picture 2576 pixels wide; the sheet itself has 2720.
        big = lambda q: tuple(round(v * 2720 / 2576) for v in q)
        return Piece("georgia", big(box), big(base), big(tip), feet, within and [big(q) for q in within])

    def pa(box, base, tip, feet, within=None):
        big = lambda q: tuple(round(v * 1752 / 1659) for v in q)
        return Piece("pennsylvania", big(box), big(base), big(tip), feet, within and [big(q) for q in within])

    def wa(box, base, tip, feet, within=None):
        big = lambda q: tuple(round(v * 1728 / 1659) for v in q)
        q = Piece("washington", big(box), big(base), big(tip), feet, within and [big(q) for q in within])
        # Without bits of its neighbours.
        l, _ = ndimage.label(q.p[..., 3] > 0.05, np.ones((3, 3)))
        q.p = q.p * (l == np.bincount(l.ravel())[1:].argmax() + 1)[..., None]
        return q

    def la(box, base, tip, feet, within=None):
        return Piece("louisiana", box, base, tip, feet, within)

    def tx(box, base, tip, feet, within=None):
        big = lambda q: tuple(round(v * 1728 / 1659) for v in q)
        return Piece("texas", big(box), big(base), big(tip), feet, within and [big(q) for q in within])

    def oreg(box, base, tip, feet, within=None):
        big = lambda q: tuple(round(v * 1728 / 1659) for v in q)
        return Piece("oregon", big(box), big(base), big(tip), feet, within and [big(q) for q in within])

    return {
        # Sitka spruce and western hemlock, with their cones.
        "sitka": [oreg((115, 130, 560, 530), (130, 160), (545, 435), 1.7), *[oreg((115, 130, 560, 530), (130, 160), (545, 435), 1.7, [(115, 130), (560, 130), (560, 530), (330, 530), (318, 340), (262, 322), (236, 345), (230, 410), (115, 410)])] * 4],
        "western": [oreg((605, 138, 1005, 625), (905, 146), (690, 612), 1.9)],
        # Bigleaf maple, green and already yellow, and vine maple.
        "bigleaf": [oreg((1015, 135, 1545, 670), (1278, 545), (1285, 150), 1.9), *[oreg((118, 540, 442, 940), (290, 934), (282, 548), 1.0)] * 3],
        "vine": [oreg((92, 1358, 478, 1758), (276, 1752), (300, 1366), 1.2)],
        "vine_green": [oreg((1015, 135, 1545, 670), (1278, 545), (1285, 150), 1.2)],
        "vine_gold": [oreg((118, 540, 442, 940), (290, 934), (282, 548), 0.55)],
        "beard": [oreg((446, 700, 696, 1260), (598, 716), (546, 1250), 1.7)],
        # Ferns without their roots, and one frond.
        "polystichum": [oreg((690, 712, 1296, 1110), (985, 1068), (985, 740), 2.4, [(690, 712), (1296, 712), (1296, 1110), (1200, 1110), (1040, 1066), (1010, 1072), (950, 1072), (930, 1062), (800, 1062), (700, 1066), (690, 1000)])],
        "frond": [oreg((1318, 716, 1522, 1380), (1428, 1374), (1415, 724), 3.0)],
        "deerfern": [oreg((80, 940, 458, 1238), (268, 1206), (268, 960), 1.3, [(80, 940), (458, 940), (458, 1215), (330, 1206), (290, 1212), (240, 1212), (150, 1238), (130, 1238), (80, 1130)])],
        "salal": [oreg((498, 1284, 816, 1738), (654, 1732), (722, 1292), 1.2)],
        "huckle": [oreg((862, 1258, 1230, 1756), (1031, 1750), (1112, 1268), 1.7)],
        "sorrel": [oreg((1214, 1434, 1552, 1754), (1382, 1604), (1382, 1440), 0.42)],
        # What has fallen: maple leaves, sorrel that grows between them, twigs of hemlock, and red leaves.
        "loose_or": [
            oreg((118, 540, 442, 940), (281, 740), (282, 548), 0.55),
            oreg((1214, 1434, 1552, 1754), (1382, 1604), (1382, 1440), 0.34),
            oreg((605, 420, 830, 625), (720, 520), (690, 612), 0.40, [(620, 480), (760, 425), (832, 560), (780, 580), (680, 625), (650, 600)]),
            oreg((288, 1360, 436, 1520), (362, 1440), (345, 1366), 0.28, [(288, 1420), (342, 1360), (436, 1400), (430, 1465), (380, 1520), (330, 1490)]),
        ],
        # Honey mesquite with its pods, blackbrush without leaves and guajillo with them, live oak and juniper.
        "mesquite": [tx((105, 140, 550, 628), (235, 620), (520, 185), 1.15), tx((575, 138, 1105, 640), (1030, 165), (590, 420), 1.0), *[tx((105, 140, 550, 628), (235, 620), (520, 185), f) for f in (0.95, 1.05, 1.1, 0.9, 1.0, 1.15)]],
        "thorn": [tx((1125, 130, 1535, 652), (1332, 646), (1395, 140), 1.6)],
        "guajillo": [tx((1140, 648, 1530, 1145), (1348, 1140), (1495, 655), 1.3)],
        "live_tx": [tx((110, 675, 500, 1164), (266, 1158), (335, 680), 0.95)],
        "juniper": [tx((1230, 1160, 1568, 1668), (1315, 1655), (1445, 1172), 1.1)],
        # Prickly pear: a plant without its roots, and one pad.
        "pear": [tx((545, 650, 838, 968), (697, 966), (697, 656), 1.7)],
        "pad": [tx((885, 768, 1100, 1054), (976, 1048), (992, 778), 0.9)],
        "yucca": [tx((85, 1225, 496, 1640), (290, 1590), (290, 1235), 2.2, [(85, 1225), (496, 1225), (496, 1480), (440, 1600), (340, 1580), (290, 1600), (240, 1580), (150, 1610), (85, 1500)])],
        "gold": [tx((485, 1145, 835, 1672), (648, 1668), (700, 1150), 2.7), tx((812, 1395, 1050, 1690), (920, 1684), (920, 1420), 1.3)],
        "weed": [tx((975, 1083, 1234, 1712), (1118, 1706), (1096, 1088), 2.4)],
        # What lies on the ground: pale stones, and a pod.
        "loose_tx": [
            tx((126, 1795, 358, 2052), (240, 1925), (350, 1925), 0.30),
            tx((343, 1776, 474, 1898), (408, 1838), (468, 1838), 0.16),
            tx((346, 1902, 520, 2084), (432, 1994), (512, 1994), 0.22),
            tx((800, 325, 925, 638), (815, 340), (918, 632), 0.55, [(800, 328), (830, 326), (850, 430), (880, 520), (925, 625), (912, 638), (890, 600), (845, 510), (812, 420)]),
        ],
        # Bald cypress in autumn and still green, Spanish moss, live oak and tupelo.
        "cypress": [la((134, 138, 628, 554), (164, 492), (612, 226), 1.35), la((160, 138, 628, 520), (300, 370), (612, 226), 0.95)],
        "cypress_green": [la((680, 140, 1152, 534), (688, 480), (1140, 300), 1.35)],
        "spanish": [la((1212, 160, 1582, 815), (1405, 180), (1415, 800), 2.6)],
        "live": [la((134, 570, 590, 1025), (180, 956), (520, 610), 1.15)],
        "tupelo": [la((652, 572, 1150, 1003), (762, 994), (1040, 590), 1.25)],
        # Dwarf palmetto without its roots, one of its leaves, a clump of sedge and a fern.
        "dwarf": [la((1105, 850, 1645, 1316), (1370, 1306), (1370, 880), 3.3)],
        "palm": [la((150, 1058, 546, 1462), (208, 1452), (395, 1120), 2.9)],
        "sedge": [la((604, 1064, 1122, 1462), (868, 1446), (868, 1075), 2.0)],
        "shield": [la((144, 1478, 636, 1880), (210, 1840), (622, 1488), 2.0)],
        "duckweed": [la((1186, 1478, 1570, 1852), (1378, 1665), (1560, 1665), 0.75)],
        # What has fallen: a leaf of a live oak or bay, another below it, a spray of needles, and all of it in a heap.
        "loose_la": [
            la((345, 2000, 470, 2112), (408, 2056), (452, 2016), 0.24, [(352, 2100), (360, 2060), (395, 2025), (440, 2005), (458, 2012), (452, 2050), (425, 2085), (385, 2108)]),
            la((186, 1950, 306, 2022), (246, 1985), (300, 2005), 0.24, [(186, 1956), (230, 1955), (280, 1975), (306, 1996), (290, 2010), (230, 2018), (200, 1998)]),
            la((250, 170, 340, 330), (296, 326), (258, 180), 0.34, [(250, 170), (300, 200), (335, 250), (340, 310), (300, 330), (262, 290)]),
            la((134, 1905, 552, 2206), (343, 2055), (540, 2055), 0.62),
        ],
        # Boughs of hemlock, and of fir and cedar with much snow and beards of lichen on them.
        "hemlock": [pa((92, 80, 762, 518), (100, 133), (752, 322), 1.9)],
        "fir": [wa((72, 85, 885, 635), (100, 100), (868, 478), 3.0), wa((1272, 1215, 1580, 1550), (1570, 1225), (1290, 1535), 1.3)],
        "cedar": [wa((930, 76, 1592, 702), (1530, 86), (955, 598), 2.6), wa((742, 82, 1032, 362), (1022, 92), (760, 236), 1.0)],
        "sword": [wa((70, 660, 512, 1138), (136, 1130), (503, 668), 2.5)],
        "leaves_wa": [wa((822, 1462, 1072, 1716), (1064, 1710), (935, 1475), 1.0), wa((965, 1160, 1226, 1424), (1217, 1420), (1075, 1170), 1.0)],
        "berry": [wa((650, 1640, 868, 1912), (700, 1908), (790, 1650), 1.4)],
        "sapling": [wa((62, 1634, 568, 2128), (305, 2124), (315, 1640), 2.0)],
        "alder": [wa((78, 755, 958, 1845), (84, 1480), (905, 1225), 5.0)],
        # Bare twigs of hardwoods with their buds, and two of them from one stem.
        "bare": [pa((925, 510, 1560, 850), (938, 662), (1530, 600), 2.6), pa((100, 875, 730, 1278), (108, 996), (700, 1120), 2.8)],
        # Leaves of young beeches, which stay on until spring.
        "beech": [
            pa((285, 550, 462, 675), (400, 604), (300, 590), 0.42, [(285, 550), (380, 555), (396, 598), (440, 605), (462, 675), (420, 660), (390, 640), (320, 665), (330, 610)]),
            pa((555, 560, 705, 732), (598, 634), (640, 720), 0.42, [(560, 575), (600, 570), (668, 560), (705, 670), (640, 732), (580, 700), (575, 640), (556, 620)]),
            pa((365, 712, 508, 850), (438, 716), (440, 845), 0.46),
        ],
        "tussock": [pa((775, 1262, 1220, 1728), (1005, 1645), (1005, 1300), 1.5), pa((1205, 1200, 1592, 1702), (1408, 1684), (1408, 1215), 2.0)],
        "bracken": [pa((85, 1286, 530, 1690), (270, 1600), (330, 1295), 1.5), pa((555, 1295, 752, 1665), (660, 1660), (725, 1300), 1.6)],
        "brush_pa": [pa((72, 1732, 500, 2118), (285, 2112), (285, 1740), 2.6), pa((485, 1704, 812, 2120), (627, 2116), (650, 1710), 2.4, [(485, 1704), (812, 1704), (812, 1900), (778, 1960), (770, 2120), (485, 2120)])],
        # Oak leaves that lie on the ground, as long as they are, stems and all.
        "loose_pa": [
            pa((1236, 902, 1372, 1040), (1306, 970), (1366, 1030), 0.24),
            pa((1376, 872, 1568, 1044), (1465, 955), (1560, 1038), 0.33),
            pa((1216, 1040, 1376, 1146), (1290, 1092), (1370, 1138), 0.27),
            pa((1408, 1058, 1538, 1175), (1470, 1118), (1530, 1066), 0.24, [(1408, 1100), (1450, 1090), (1470, 1076), (1538, 1056), (1530, 1140), (1440, 1176), (1410, 1160)]),
            pa((774, 900, 922, 1052), (850, 975), (780, 1048), 0.30, [(774, 1052), (785, 960), (820, 908), (922, 900), (915, 962), (880, 1000), (850, 1035), (800, 1034)]),
            pa((955, 868, 1102, 998), (1030, 935), (1098, 992), 0.30, [(955, 868), (1040, 872), (1088, 930), (1088, 975), (1102, 998), (1040, 985), (985, 950), (955, 925)]),
        ],
        # Longleaf pine: the round tuft at the end of a twig, the smaller one beside it, and the end of a young tree.
        "tuft": [
            ga((36, 50, 460, 520), (229, 430), (250, 60), 1.35, [(180, 50), (320, 50), (460, 190), (445, 320), (330, 330), (290, 430), (240, 445), (215, 440), (80, 540), (36, 440), (36, 280), (90, 140)]),
            ga((225, 300, 495, 620), (240, 522), (440, 400), 1.1, [(232, 530), (240, 505), (290, 430), (330, 335), (430, 300), (495, 460), (480, 545), (405, 620), (270, 530), (245, 540)]),
        ],
        "brush": [ga((578, 70, 962, 656), (770, 650), (772, 80), 2.0)],
        "turkey": [ga((1570, 104, 2042, 632), (1771, 626), (1805, 110), 1.5), ga((2092, 110, 2541, 646), (2262, 640), (2350, 118), 1.5), ga((1570, 104, 2042, 632), (1771, 626), (1805, 110), 1.3)],
        "wire": [ga((40, 792, 516, 1388), (265, 1352), (265, 800), 2.1)],
        "palmetto": [ga((518, 818, 1022, 1354), (772, 1348), (772, 822), 2.5), ga((518, 818, 1022, 1292), (772, 1142), (772, 822), 1.5)],
        "gall": [ga((1059, 846, 1516, 1332), (1294, 1328), (1320, 850), 1.9)],
        # Needles, a cone, and leaves of the turkey oak, red and brown, that lie on the ground.
        "loose_ga": [
            ga((2095, 881, 2517, 1329), (2305, 1105), (2513, 1105), 0.60),
            ga((1631, 849, 1976, 1331), (1803, 1090), (1803, 853), 0.33),
            ga((1784, 104, 1908, 304), (1840, 205), (1868, 108), 0.25, [(1870, 104), (1908, 190), (1850, 265), (1802, 304), (1784, 230), (1790, 140)]),
            ga((2278, 110, 2430, 340), (2350, 225), (2375, 112), 0.27, [(2375, 110), (2430, 180), (2390, 280), (2318, 338), (2300, 330), (2278, 230)]),
        ],
        # The three twigs of the birch branch, without the branch itself.
        "birch": [
            mi((245, 40, 500, 320), (277, 308), (425, 60), 1.0, [(250, 180), (330, 90), (380, 40), (500, 60), (495, 190), (420, 250), (395, 262), (384, 292), (330, 280), (310, 312), (268, 316), (245, 290)]),
            mi((455, 45, 760, 300), (463, 214), (745, 95), 1.1, [(455, 220), (478, 150), (505, 90), (620, 45), (760, 90), (740, 200), (620, 185), (590, 180), (583, 200), (530, 214), (508, 285), (478, 285), (476, 212)]),
            mi((560, 220, 820, 370), (572, 252), (805, 300), 1.0, [(566, 246), (640, 225), (800, 235), (820, 320), (740, 372), (620, 360), (590, 290), (566, 258)]),
            mi((380, 300, 640, 500), (384, 333), (620, 440), 1.0, [(380, 326), (440, 305), (530, 320), (640, 400), (640, 440), (600, 500), (470, 470), (400, 400), (380, 340)]),
        ],
        "maple": [mi((1040, 36, 1700, 490), (1050, 400), (1640, 150), 1.55)],
        "red": [mi((1950, 32, 2610, 514), (1966, 402), (2560, 200), 1.55)],
        "oak": [mi((140, 533, 770, 1014), (166, 892), (730, 700), 1.6)],
        "pine": [
            mi((1010, 530, 1745, 1016), (1016, 692), (1700, 700), 1.7),
            # Only the end of it, without the cone.
            mi((1150, 540, 1745, 1016), (1290, 790), (1720, 690), 1.05, [(1280, 800), (1290, 770), (1330, 640), (1420, 610), (1600, 570), (1745, 680), (1745, 780), (1640, 800), (1560, 790), (1400, 800)]),
            mi((1010, 530, 1450, 1016), (1016, 692), (1400, 590), 1.0, [(1010, 680), (1010, 700), (1150, 770), (1160, 740), (1240, 790), (1300, 760), (1450, 640), (1400, 530), (1150, 540)]),
        ],
        "fern": [mi((1995, 540, 2535, 1015), (2049, 960), (2508, 572), 2.5)],
        "grass": [mi((200, 1020, 735, 1512), (466, 1500), (466, 1040), 1.5)],
        "bush": [mi((990, 1060, 1706, 1495), (1366, 1474), (1366, 1080), 2.1)],
        # Cherry, birch, red maple, maple, oak and another birch, as `ground.py` counts them. Two of them touch.
        "loose": loose("michigan", (1894, 1142, 2570, 1470), 1356),
    }


def loose(sheet, box, split, feet=0.42):
    """Every leaf that lies apart, from the top down. The one that is
    really two is split at this height; its lower part comes last."""
    x0, y0, x1, y1 = box
    l, n = ndimage.label(source(sheet)[1][y0:y1, x0:x1] > 0.3)
    out, last = [], []
    for i, o in enumerate(ndimage.find_objects(l)):
        own = l == i + 1
        if own.sum() < 3000:
            continue
        two = o[0].stop - o[0].start > 210
        for part, keep in ((out, np.s_[: split - y0]), (last, np.s_[split - y0 :])) if two else ((out, np.s_[:]),):
            only = np.zeros_like(own)
            only[keep] = own[keep]
            only = ndimage.binary_dilation(only, iterations=2)
            ys, xs = np.nonzero(only)
            a = (xs.min() + x0, ys.min() + y0, xs.max() + x0 + 1, ys.max() + y0 + 1)
            p = Piece(sheet, a, ((a[0] + a[2]) / 2, (a[1] + a[3]) / 2), (a[2], (a[1] + a[3]) / 2), feet / 2 * max(a[2] - a[0], a[3] - a[1]) / 200)
            p.p *= only[a[1] - y0 : a[3] - y0, a[0] - x0 : a[2] - x0, None]
            part.append(p)
    out += last
    return out


def lay(canvas, piece, at, angle, feet, per_foot, rng, light=1.0, vary=0.07, squash=1.0, wrap=False, tone=(1, 1, 1)):
    tint = np.array(tone) * light * (1 + rng.uniform(-vary, vary, 3) * (1, 1, 0.8)) * rng.uniform(0.92, 1.06)
    stamp(canvas, piece, np.array(at, float), angle, feet * per_foot / piece.long, rng.random() < 0.5, tint, squash, wrap)


def twig(kind, seed, feet=6.2, bark=(0.30, 0.25, 0.21), sides=6, each=3, size=1.0, tone=(1, 1, 1), hang=0.0, vary=0.07):
    """The end of a branch from the side, which grows up from the middle of the lower edge."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    all_ = sum((pieces()[n] for n in kind.split()), [])
    bend = rng.uniform(-0.10, 0.10)
    stem = lambda t: np.array([CARD * (0.5 + bend * math.sin(t * 2.6)), CARD * (1.0 - 0.68 * t)])
    ways = []
    start = rng.random() < 0.5
    for i in range(sides):
        t = 0.16 + 0.76 * (i + rng.uniform(-0.2, 0.2)) / max(sides - 1, 1)
        s = 1 if (i % 2 == 0) == start else -1
        long = CARD * 0.33 * (1.0 - 0.5 * t) * rng.uniform(0.75, 1.1)
        a = -math.pi / 2 + s * rng.uniform(0.75, 1.15)
        p = stem(np.clip(t, 0, 1))
        mid = p + 0.55 * long * np.array([math.cos(a), math.sin(a)])
        a2 = a - s * rng.uniform(0.0, 0.4) + s * hang
        ways.append(([p, mid, mid + 0.45 * long * np.array([math.cos(a2), math.sin(a2)])], a2, s))
    ways.append(([stem(0.72), stem(0.86), stem(1.0)], -math.pi / 2, 1))
    order = []
    for way, a, s in ways:
        for j in range(each):
            u = 1.0 if j == 0 else rng.uniform(0.25, 0.85)
            p = way[0] + (way[1] - way[0]) * min(u * 2, 1) + (way[2] - way[1]) * max(u * 2 - 1, 0)
            order.append((p, a + (rng.uniform(-0.25, 0.25) if j == 0 else (1 if j % 2 else -1) * rng.uniform(0.5, 1.1))))
    rng.shuffle(order)
    half = len(order) // 2
    def sprays(part, dark):
        for i, (p, a) in enumerate(part):
            q = all_[rng.integers(len(all_))]
            # In front a little lighter, and some turned away from the eye.
            lay(c, q, p, a, q.feet * size * rng.uniform(0.8, 1.15), k, rng, dark + (1 - dark) * i / max(len(part), 1), vary, squash=rng.uniform(0.62, 1.0), tone=tone)
    sprays(order[:half], 0.55)
    stick(c, [stem(t) for t in np.linspace(0, 1, 9)], (CARD * 0.0085, CARD * 0.003), bark, rng)
    for way, _, _ in ways[:-1]:
        stick(c, way, (CARD * 0.005, CARD * 0.0018), bark, rng)
    sprays(order[half:], 0.8)
    return c


def feathery(seed, feet=5.6, green=0.0):
    """A flat bough of bald cypress from above, with feathers of soft needles on every twig."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    up = -math.pi / 2
    bend = rng.uniform(-0.06, 0.06)
    stem = lambda t: np.array([CARD * (0.5 + bend * math.sin(t * 3 + seed)), CARD * (1.0 - 0.84 * t)])
    wood = (0.34, 0.26, 0.21)
    stick(c, [stem(t) for t in np.linspace(0, 1, 8)], (CARD * 0.0085, CARD * 0.003), wood, rng)
    todo = [(stem(0.80), up, 1.25), (stem(0.62), up + 0.2, 1.2)]
    for i in range(9):
        t = 0.06 + 0.80 * i / 8
        s = 1 if (i + seed) % 2 else -1
        a = up + s * rng.uniform(0.75, 1.10)
        long = feet * 0.50 * (1.05 - 0.72 * t) * min(1, 0.62 + t * 2.4) * rng.uniform(0.75, 1.12)
        p = stem(t)
        way = np.array([math.cos(a), math.sin(a)])
        stick(c, [p, p + way * long * k * 0.72], (CARD * 0.0042, CARD * 0.0018), wood, rng)
        for u, turn in ((0.78, 0.0), (0.52, 0.75), (0.42, -0.75), (0.14, 0.8)):
            if u > 0.6 or rng.random() < 0.72:
                todo.append((p + way * long * k * u * rng.uniform(0.9, 1.0), a + turn * rng.uniform(0.7, 1.25), min(1.0, long * 0.56) * rng.uniform(0.75, 1.1)))
    rng.shuffle(todo)
    p = pieces()
    for i, (at, a, f) in enumerate(todo):
        kind = "cypress_green" if rng.random() < green else "cypress"
        q = p[kind][rng.integers(len(p[kind]))]
        tone = np.array([(1.0, 0.92, 0.85), (1.0, 1.0, 0.9), (0.88, 0.80, 0.80), (1.02, 1.12, 0.85)][rng.integers(4)])
        lay(c, q, at, a, f, k, rng, 0.62 + 0.42 * i / len(todo), 0.05, rng.uniform(0.55, 0.9), tone=tone)
    return c


def flat_bough(kind, seed, feet=4.6, tone=(1, 1, 1), size=1.0):
    """A bough of spruce or hemlock from above: sprays to both sides of its stem, the longest near its foot."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    up = -math.pi / 2
    stem = lambda t: np.array([CARD * (0.5 + 0.04 * math.sin(t * 3 + seed)), CARD * (1.0 - 0.84 * t)])
    order = []
    for i in range(17):
        t = 0.03 + 0.94 * i / 16
        s = 1 if (i + seed) % 2 else -1
        order.append((stem(t), up + s * rng.uniform(0.60, 1.0) * (1.15 - 0.6 * t), 1.85 * size * (1.12 - 0.52 * t) * rng.uniform(0.82, 1.1)))
    order.append((stem(0.70), up, 1.35 * size))
    rng.shuffle(order)
    stick(c, [stem(t) for t in np.linspace(0, 0.95, 7)], (CARD * 0.010, CARD * 0.003), (0.24, 0.19, 0.15), rng)
    for i, (p, a, f) in enumerate(order):
        all_ = pieces()[kind]
        lay(c, all_[rng.integers(len(all_))], p, a, f, k, rng, 0.58 + 0.45 * i / len(order), 0.05, rng.uniform(0.66, 0.95), tone=tone)
    return c


def curtain(seed, feet=5.0, kind="spanish", tone=(1.10, 1.12, 1.16), thread=(0.60, 0.62, 0.52), many=6, threads=16, full=1.0):
    """Moss that hangs from a limb, which is the lower edge of its card."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    up = -math.pi / 2
    for i in range(many):
        x = CARD * (0.13 + 0.74 * ((i * 0.618 + 0.1 * seed) % 1.0))
        long = feet * rng.uniform(0.26, 0.98) * (1 - 0.35 * abs(x / CARD - 0.5) * 2)
        # Long ones are several strands, one below the other.
        base, left, first = np.array([x, CARD * 0.998]), long, True
        while left > 0.35:
            f = min(left * (1.0 if left < 1.6 else 0.72), rng.uniform(1.5, 2.4))
            for _ in range(2 if first else 1):
                lay(c, pieces()[kind][0], base + (rng.uniform(-24, 24), 0), up + rng.uniform(-0.16, 0.16), f, k, rng, rng.uniform(0.72, 1.05), 0.03, rng.uniform(0.85, 1.35) * full, tone=tone)
            base = base + (rng.uniform(-8, 8), -f * k * 0.62)
            left -= f * 0.72
            first = False
        # Single threads beside them, down to a thin end.
        for _ in range(threads):
            q = np.array([x + rng.normal(0, 22), CARD * 0.99])
            way = [q]
            for _ in range(int(rng.uniform(5, 14) * long / feet) + 2):
                q = q + (rng.normal(0, 7), -k * 0.30)
                way.append(q.copy())
            if way[-1][1] > 8:
                stick(c, way, (1.9, 1.2), np.array(thread) * rng.uniform(0.7, 1.1), rng)
    return c


def scrub(seed, feet=4.0):
    """The end of a branch of thorny brush: grey and bare, or with small feathery leaves."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    up, wood = -math.pi / 2, (0.40, 0.35, 0.32)
    stem = lambda t: np.array([CARD * (0.5 + 0.05 * math.sin(t * 4 + seed)), CARD * (1.0 - 0.66 * t)])
    stick(c, [stem(t) for t in np.linspace(0, 1, 7)], (CARD * 0.008, CARD * 0.003), wood, rng)
    many = 13
    for i in range(many):
        t = 0.06 + 0.9 * i / (many - 1)
        s = 1 if (i + seed) % 2 else -1
        a = up + s * rng.uniform(0.35, 1.15) * (1.1 - 0.7 * t)
        green = rng.random() < (0.12 if seed % 2 else 0.80)
        q = pieces()["guajillo" if green else "thorn"][0]
        f = feet * (0.60 - 0.22 * t) * rng.uniform(0.75, 1.1)
        light = 0.6 + 0.45 * i / many
        lay(c, q, stem(t), a, f, k, rng, light * (1.0 if green else 1.35), 0.05, rng.uniform(0.7, 1.05), tone=(1.55, 1.25, 0.80) if green else (1.05, 0.98, 0.92))
        if green:
            lay(c, q, stem(t) + rng.uniform(-60, 60, 2), a + rng.uniform(-0.5, 0.5), f * 0.8, k, rng, light, 0.05, rng.uniform(0.7, 1.0), tone=(1.6, 1.3, 0.75))
    return c


def tunas(c, at, across, count, k, rng):
    """The dark red fruits on the upper edge of a pad."""
    for i in range(count):
        p = at + across * (i - (count - 1) / 2) * k * 0.13 + (0, abs(i - (count - 1) / 2) * k * 0.022)
        a = -math.pi / 2 + (i - (count - 1) / 2) * 0.28
        way = np.array([math.cos(a), math.sin(a)]) * k
        l = rng.uniform(0.8, 1.15)
        stick(c, [p, p + way * 0.04, p + way * 0.09], (k * 0.022, k * 0.036), (0.40 * l, 0.075 * l, 0.12 * l), rng)


def one_pad(seed):
    """A pad of prickly pear as high as its card, some with fruits."""
    rng = np.random.default_rng(seed)
    c = np.zeros((CARD, CARD, 4), "f4")
    foot = np.array([CARD * 0.5, CARD * 0.995])
    fruit = seed % 4 == 1
    k = CARD * (0.84 if fruit else 0.95)
    if fruit:
        tunas(c, foot - (0, k * 0.95), np.array([1.0, 0.0]), 5, k, rng)
    tone = [(0.92, 0.98, 0.95), (1.0, 0.98, 0.92), (0.82, 0.90, 0.94), (1.30, 1.08, 0.78)][seed % 4]
    stamp(c, pieces()["pad"][0], foot, -math.pi / 2, k / pieces()["pad"][0].long, seed % 2 == 0, tone, rng.uniform(0.94, 1.06))
    return c


def limb_ferns(seed, kind="shield", tone=(0.62, 0.82, 0.55)):
    """Small ferns that grow along the top of a limb, five feet of it."""
    rng = np.random.default_rng(seed)
    c = np.zeros((CARD, CARD, 4), "f4")
    k = CARD / 5.0
    for i in range(70):
        lay(c, pieces()[kind][0], (CARD * rng.uniform(0.02, 0.98), CARD * 0.998), -math.pi / 2 + rng.uniform(-1.1, 1.1), rng.uniform(0.35, 0.85), k, rng, 0.5 + 0.5 * i / 70, squash=rng.uniform(0.5, 0.9), tone=tone)
    return c


def fan(seed, feet=3.0):
    """One leaf of a dwarf palmetto with its stem."""
    rng = np.random.default_rng(seed)
    c = np.zeros((CARD, CARD, 4), "f4")
    k = CARD / feet
    dead = seed % 4 == 3
    foot = np.array([CARD * 0.5, CARD * 0.998])
    stick(c, [foot, foot - (0, CARD * 0.30)], (CARD * 0.007, CARD * 0.006), (0.36, 0.40, 0.20) if not dead else (0.42, 0.33, 0.22), rng)
    lay(c, pieces()["palm"][0], foot - (0, CARD * 0.14), -math.pi / 2 + rng.uniform(-0.05, 0.05), 2.55, k, rng, 1.0, 0.03, rng.uniform(0.86, 1.08), tone=(0.80, 0.92, 0.78) if not dead else (1.25, 0.72, 0.72))
    return c


def floating(seed, kind, count):
    """What floats on still water, from above, repeating: 4 feet of it."""
    rng = np.random.default_rng(seed)
    c = np.zeros((CARD, CARD, 4), "f4")
    k = CARD / 4.0
    for i in range(count):
        at = rng.uniform(0, CARD, 2)
        if kind == "duckweed":
            lay(c, pieces()["duckweed"][0], at, rng.uniform(0, 6.283), 0.40 * rng.uniform(0.5, 0.8), k, rng, 0.70 + 0.35 * i / count, 0.06, rng.uniform(0.85, 1.0), wrap=True, tone=(0.95, 0.95, 0.75))
        elif kind == "leaves":
            q = pieces()["loose_or"][0]
            lay(c, q, at, rng.uniform(0, 6.283), q.feet * rng.uniform(0.7, 1.1), k, rng, 0.75 + 0.3 * i / count, 0.10, rng.uniform(0.7, 1.0), wrap=True, tone=(0.95, 0.92, 0.9))
        else:
            q = pieces()["loose_la"][rng.choice(4, p=[0.10, 0.10, 0.62, 0.18])]
            lay(c, q, at, rng.uniform(0, 6.283), q.feet * rng.uniform(0.7, 1.0), k, rng, 0.7 + 0.35 * i / count, 0.06, rng.uniform(0.7, 1.0), wrap=True)
    return c


def bare_twigs(seed, feet=5.6):
    """The end of a limb without leaves."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    stem = lambda t: np.array([CARD * (0.5 + 0.03 * math.sin(t * 3 + seed)), CARD * (1.0 - 0.62 * t)])
    stick(c, [stem(t) for t in np.linspace(0, 1, 7)], (CARD * 0.010, CARD * 0.004), (0.34, 0.31, 0.27), rng)
    for i in range(7):
        t = min(1.0, 0.10 + 0.15 * i)
        s = 1 if (i + seed) % 2 else -1
        a = -math.pi / 2 + (s * rng.uniform(0.45, 0.95) if i < 6 else 0)
        lay(c, pieces()["bare"][rng.integers(2)], stem(t), a, feet * (0.52 - 0.14 * t) * rng.uniform(0.8, 1.1), k, rng, rng.uniform(1.0, 1.5), squash=rng.uniform(0.7, 1.0), tone=(1.42, 1.38, 1.40))
    return c


def bough(seed, feet=5.2):
    """A bough of white pine: soft brushes along a thin stem, in flat layers."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    whole, end, side = pieces()["pine"]
    stem = lambda t: np.array([CARD * (0.5 + 0.03 * math.sin(t * 3 + seed)), CARD * (1.0 - 0.86 * t)])
    stick(c, [stem(t) for t in np.linspace(0, 1, 7)], (CARD * 0.009, CARD * 0.003), (0.27, 0.22, 0.18), rng)
    todo = []
    for i in range(9):
        t = 0.10 + 0.72 * i / 8
        s = 1 if i % 2 else -1
        a = -math.pi / 2 + s * rng.uniform(0.7, 1.05)
        long = feet * 0.44 * (1.0 - 0.62 * t) * rng.uniform(0.85, 1.1)
        p = stem(t)
        way = np.array([math.cos(a), math.sin(a)])
        tip = p + way * long * k * 0.6
        stick(c, [p, tip], (CARD * 0.005, CARD * 0.002), (0.27, 0.22, 0.18), rng)
        todo += [(tip, a, end, 0.95), (p + way * long * k * 0.35, a + s * 0.5, end, 0.8), (p + way * long * k * 0.42, a - s * 0.55, end, 0.8), (p + way * long * k * 0.1, a + rng.uniform(-0.3, 0.3), end, 0.8)]
    todo += [(stem(0.86), -math.pi / 2, end, 1.0), (stem(0.62), -math.pi / 2 + 0.5, end, 0.9), (stem(0.62), -math.pi / 2 - 0.5, end, 0.9)]
    rng.shuffle(todo)
    for i, (p, a, q, f) in enumerate(todo):
        lay(c, q, p, a, f * rng.uniform(0.85, 1.15), k, rng, 0.62 + 0.45 * i / len(todo), 0.05, rng.uniform(0.6, 0.85))
        # Needles in bundles, each a hand long, around the end of the twig.
        way = np.array([math.cos(a), math.sin(a)])
        for j in range(34):
            root = np.array(p) + way * f * k * rng.uniform(0.0, 0.42)
            b = a + rng.normal(0, 0.55)
            tip = root + np.array([math.cos(b), math.sin(b)]) * k * rng.uniform(0.26, 0.42)
            l = rng.uniform(0.7, 1.25)
            stick(c, [root, tip], (1.7, 1.1), (0.36 * l, 0.44 * l, 0.22 * l), rng)
    return c


def thawed(piece):
    """The same without its snow: needles instead of it, as they are beside it."""
    import copy

    q = copy.copy(piece)
    a = piece.p[..., 3]
    rgb = piece.p[..., :3] / np.maximum(a, 1e-3)[..., None]
    white = (rgb.min(2) > 0.36) & (rgb.max(2) - rgb.min(2) < 0.16) | (rgb.min(2) > 0.55)
    white = ndimage.binary_dilation(white, iterations=3)
    # Taken from a little farther away than the edge, where it is not in the shade of the snow.
    near = ndimage.distance_transform_edt(white | (a < 0.8), return_distances=False, return_indices=True)
    rng = np.random.default_rng(1)
    off = ndimage.gaussian_filter(rng.standard_normal((2, *a.shape)), (0, 2, 2)) * 60
    ys = np.clip(near[0] + off[0], 0, a.shape[0] - 1).astype(int)
    xs = np.clip(near[1] + off[1], 0, a.shape[1] - 1).astype(int)
    green = rgb[near[0][ys, xs], near[1][ys, xs]] * 0.8
    q.p = np.dstack([np.where(white[..., None], green, rgb) * a[..., None], a])
    q.sizes = {}
    return q


def needles(kind, seed, snow, feet=5.0):
    """A flat bough of a conifer from above, the same with snow and without."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    all_ = pieces()[kind]
    if not snow or kind == "hemlock":
        all_ = [thawed(q) for q in all_]
    up = -math.pi / 2
    stem = lambda t: np.array([CARD * (0.5 + 0.03 * math.sin(t * 3 + seed)), CARD * (1.0 - 0.80 * t)])
    if kind == "hemlock":
        order = []
        for i in range(13):
            t = 0.05 + 0.92 * i / 12
            s = 1 if (i + seed) % 2 else -1
            order.append((stem(t), up + s * rng.uniform(0.65, 1.05) * (1.1 - 0.6 * t), 2.2 * (1.12 - 0.55 * t) * rng.uniform(0.85, 1.1)))
        order.append((stem(0.72), up, 1.5))
        rng.shuffle(order)
        for i, (p, a, f) in enumerate(order):
            lay(c, all_[0], p, a, f, k, rng, 0.62 + 0.45 * i / len(order), 0.03, rng.uniform(0.7, 0.95))
        if snow:
            # A dusting on what lies highest.
            a = np.maximum(c[..., 3], 1e-3)
            light = c[..., :3].sum(2) / a
            much = ndimage.gaussian_filter(rng.standard_normal((CARD, CARD)), 26) * 60 + ndimage.gaussian_filter(rng.standard_normal((CARD, CARD)), 5) * 5
            m = np.clip((much - 0.25) * 1.2, 0, 1) * np.clip((light - 0.45) / 0.35, 0.15, 1)
            m = m[..., None] * 0.9
            c[..., :3] = c[..., :3] * (1 - m) + np.array([0.80, 0.84, 0.90]) * a[..., None] * m
        return c
    big, small = all_
    s = 1 if seed % 2 else -1
    parts = [(small, 0.30, -s * 0.8, 1.5), (small, 0.45, s * 0.7, 1.5), (big, 0.10, s * rng.uniform(0.35, 0.55), 3.2), (big, 0.16, -s * rng.uniform(0.35, 0.55), 3.0), (small, 0.62, -s * 0.5, 1.4), (small, 0.72, s * 0.45, 1.3), (big, 0.0, s * rng.uniform(-0.05, 0.05), 4.3)]
    for i, (q, t, a, f) in enumerate(parts):
        lay(c, q, stem(t), up + a, f * feet / 5, k, rng, 0.72 + 0.28 * i / 6, 0.03, rng.uniform(0.85, 1.0))
    return c


def scattered(seed, kinds="loose"):
    """Leaves that lie on the ground, from above: a foot and a half of it."""
    rng = np.random.default_rng(seed)
    c = np.zeros((CARD, CARD, 4), "f4")
    p = pieces()[kinds]
    for i in range(7):
        q = p[rng.choice(len(p), p=[0.08, 0.2, 0.16, 0.16, 0.24, 0.16] if kinds == "loose" else [0.2, 0.35, 0.35, 0.1] if kinds == "loose_tx" else [0.55, 0.0, 0.25, 0.2] if kinds == "loose_or" else [0.3, 0.3, 0.4, 0.0])]
        a = i * 2.4 + rng.uniform(-0.4, 0.4)
        at = CARD / 2 + np.array([math.cos(a), math.sin(a)]) * CARD * 0.36 * math.sqrt((i + 0.3) / 7)
        s = 0.34 * CARD / 1.5 / (2 * q.long) * rng.uniform(0.75, 1.15)
        tone = np.array([(1, 1, 1), (0.85, 0.8, 0.75), (0.75, 0.66, 0.55), (1, 0.95, 0.8)][rng.integers(4)]) * rng.uniform(0.8, 1.1)
        stamp(c, q, at + 5, rng.uniform(0, 6.283), s, rng.random() < 0.5, tone, rng.uniform(0.65, 1.0), False)
    return c


def longleaf(seed, feet=5.6):
    """The end of a limb of longleaf pine: crooked bare twigs, each with a round tuft of long needles."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    wood = (0.30, 0.22, 0.17)
    bend = rng.uniform(-0.12, 0.12)
    stem = lambda t: np.array([CARD * (0.5 + bend * math.sin(t * 3.0)), CARD * (1.0 - 0.72 * t)])
    stick(c, [stem(t) for t in np.linspace(0, 1, 8)], (CARD * 0.010, CARD * 0.005), wood, rng)
    # Many small bunches: a few large ones look like leaves from far.
    ends = [(stem(1.0), -math.pi / 2, 1.0)]
    for i in range(8):
        t = 0.14 + 0.78 * i / 7
        s = 1 if (i + seed) % 2 else -1
        a = -math.pi / 2 + s * rng.uniform(0.75, 1.2)
        p = stem(t)
        long = feet * (0.46 - 0.18 * t) * rng.uniform(0.8, 1.1) * k
        mid = p + 0.5 * long * np.array([math.cos(a), math.sin(a)])
        a -= s * rng.uniform(0.2, 0.7)
        tip = mid + 0.5 * long * np.array([math.cos(a), math.sin(a)])
        stick(c, [p, mid, tip], (CARD * 0.007, CARD * 0.005), wood, rng)
        ends.append((tip, a, rng.uniform(0.85, 1.1)))
        for q, turn in ((mid, 0.8), (0.4 * mid + 0.6 * tip, -0.9)):
            if rng.random() < 0.8:
                b = a + s * turn * rng.uniform(0.7, 1.3)
                end = q + long * rng.uniform(0.18, 0.34) * np.array([math.cos(b), math.sin(b)])
                stick(c, [q, end], (CARD * 0.004, CARD * 0.003), wood, rng)
                ends.append((end, b, rng.uniform(0.75, 1.0)))
    rng.shuffle(ends)
    for i, (p, a, f) in enumerate(ends):
        light = 0.62 + 0.42 * i / len(ends)
        way = np.array([math.cos(a), math.sin(a)])
        # A burst of single needles all around the end of the twig, with the sky between them.
        for j in range(62):
            root = np.array(p) + way * f * k * rng.uniform(-0.10, 0.20)
            b = a + rng.uniform(-2.3, 2.3) * rng.uniform(0.35, 1.0)
            long = k * rng.uniform(0.48, 0.92) * f
            sag = np.array([0, 1]) * long * rng.uniform(0.0, 0.22)
            l = rng.uniform(0.50, 1.15) * light
            stick(c, [root, root + 0.55 * long * np.array([math.cos(b), math.sin(b)]), root + long * np.array([math.cos(b), math.sin(b)]) + sag], (2.0, 1.1), (0.46 * l, 0.53 * l, 0.28 * l), rng)
        lay(c, pieces()["tuft"][0 if rng.random() < 0.7 else 1], p, a, 0.52 * f, k, rng, light, 0.05, rng.uniform(0.6, 0.85), tone=(1.40, 1.12, 1.35))
    return c


def bottle(seed, feet=3.0):
    """A shoot of a young longleaf pine, with needles all along it."""
    rng = np.random.default_rng(seed)
    k = CARD / feet
    c = np.zeros((CARD, CARD, 4), "f4")
    up = -math.pi / 2
    base = np.array([CARD * 0.5, CARD * 0.995])
    stick(c, [base, base + (rng.uniform(-20, 20), -CARD * 0.75)], (CARD * 0.010, CARD * 0.006), (0.36, 0.25, 0.17), rng)
    for i, (t, f) in enumerate(((0.0, 1.7), (0.10, 1.8), (0.24, 1.8), (0.38, 1.75))):
        for j in range(80):
            root = base - (0, CARD * (t + rng.uniform(0, 0.4)))
            b = up + rng.choice((-1, 1)) * rng.uniform(0.35, 1.5)
            # Some much shorter than others, or the edge looks cut.
            long = k * rng.uniform(0.45, 1.25)
            l = rng.uniform(0.6, 1.1)
            stick(c, [root, root + 0.6 * long * np.array([math.cos(b), math.sin(b)]), root + long * np.array([math.cos(b), math.sin(b) + 0.42])], (2.1, 1.0), (0.42 * l, 0.52 * l, 0.21 * l), rng)
        lay(c, pieces()["brush"][0], base - (0, CARD * t), up + rng.uniform(-0.08, 0.08), f, k, rng, 0.8 + 0.09 * i, 0.04, rng.uniform(0.9, 1.15), tone=(1.10, 0.94, 0.86))
    return c


def fallen(seed):
    """Needles, cones and a leaf or two that lie on the ground, from above: a foot and a half of it."""
    rng = np.random.default_rng(seed)
    c = np.zeros((CARD, CARD, 4), "f4")
    p = pieces()["loose_ga"]
    k = CARD / 1.6
    middle = lambda far: CARD / 2 + rng.normal(0, far * CARD, 2)
    for _ in range(26 if seed % 2 else 6):
        a, b = rng.uniform(0, 6.283), middle(0.20)
        way = np.array([math.cos(a), math.sin(a)]) * k * rng.uniform(0.25, 0.45)
        l = rng.uniform(0.6, 1.1)
        stick(c, [np.clip(b - way, 20, CARD - 20), np.clip(b + way[::-1] * 0.1, 20, CARD - 20), np.clip(b + way, 20, CARD - 20)], (5, 3), (0.50 * l, 0.36 * l, 0.23 * l), rng)
    if seed % 2:
        for q in rng.integers(2, 4, 2):
            lay(c, p[q], middle(0.16), rng.uniform(0, 6.283), 0.24, k, rng, rng.uniform(0.7, 1.0), squash=rng.uniform(0.6, 1.0))
    else:
        lay(c, p[1], middle(0.08) + 6, rng.uniform(0, 6.283), 0.36, k, rng, 0.25)
        lay(c, p[1], middle(0.08), rng.uniform(0, 6.283), 0.34, k, rng, 0.9)
    return c


def low(kind, seed):
    """What grows near the ground, on the lower edge of its card."""
    rng = np.random.default_rng(seed)
    c = np.zeros((CARD, CARD, 4), "f4")
    p = pieces()
    ground = CARD * 0.995
    up = -math.pi / 2
    if kind == "gold":
        # Dry bunches of bluestem and lovegrass, like straw where the sun is on them.
        k = CARD / 3.0
        for i in range(9):
            q = p["gold"][0 if i % 3 else 1]
            lay(c, q, (CARD * rng.uniform(0.30, 0.70), ground), up + rng.uniform(-0.25, 0.25), q.feet * rng.uniform(0.75, 1.08), k, rng, 0.66 + 0.4 * i / 8, 0.03, squash=rng.uniform(0.8, 1.35), tone=[(1.12, 1.02, 0.86), (1.0, 0.95, 0.85), (1.15, 1.10, 0.80)][rng.integers(3)])
        for i in range(90):
            foot = np.array([CARD * (0.5 + rng.normal(0, 0.10)), ground])
            tall, lean = rng.uniform(0.5, 1.8) * k, rng.normal(0, 0.30)
            l = rng.uniform(0.65, 1.15)
            stick(c, [foot, foot + (lean * tall * 0.35, -tall * 0.55), foot + (lean * tall, -tall * 0.92)], (2.2, 1.0), np.array([(1.15, 0.95, 0.60), (1.0, 0.82, 0.50), (0.90, 0.84, 0.48)][rng.integers(3)]) * l, rng)
    elif kind == "bunch":
        k = CARD / 1.9
        for i in range(8):
            lay(c, p["gold"][1], (CARD * rng.uniform(0.34, 0.66), ground), up + rng.uniform(-0.3, 0.3), rng.uniform(0.8, 1.35), k, rng, 0.65 + 0.4 * i / 7, 0.03, squash=rng.uniform(0.9, 1.4), tone=(1.05, 1.0, 0.86))
    elif kind == "yucca":
        k = CARD / 2.6
        lay(c, p["yucca"][0], (CARD * 0.5, ground), up, 1.9, k, rng, 0.75, squash=1.15, tone=(0.95, 1.0, 0.95))
        lay(c, p["yucca"][0], (CARD * 0.5, ground), up + 0.12, 2.15, k, rng, 1.0, tone=(0.95, 1.0, 0.95))
    elif kind == "pear":
        k = CARD / 2.4
        for i in range(7):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["pear"][0], (CARD * (0.5 + a * 0.22), ground + 10), up + a * 0.5, rng.uniform(1.1, 1.75), k, rng, 0.62 + 0.4 * i / 6, tone=(0.95, 0.98, 0.92))
    elif kind == "scrub":
        k = CARD / 2.8
        for i in range(8):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            q = "guajillo" if i % 2 else "thorn"
            lay(c, p[q][0], (CARD * (0.5 + a * 0.10), ground), up + a * 0.75, rng.uniform(1.4, 2.4), k, rng, 0.7 + 0.45 * i / 7, squash=rng.uniform(0.7, 1.0), tone=(1.55, 1.25, 0.82) if i % 2 else (1.25, 1.18, 1.10))
    elif kind == "weeds":
        k = CARD / 2.6
        for i in range(6):
            lay(c, p["weed"][0], (CARD * rng.uniform(0.32, 0.68), ground), up + rng.uniform(-0.25, 0.25), rng.uniform(1.4, 2.4), k, rng, 0.75 + 0.3 * i / 5, squash=rng.uniform(0.7, 1.05))
        for i in range(3):
            lay(c, p["gold"][1], (CARD * rng.uniform(0.35, 0.65), ground), up + rng.uniform(-0.3, 0.3), rng.uniform(0.9, 1.3), k, rng, 0.95)
    elif kind == "sedge":
        k = CARD / 2.4
        for i in range(6):
            lay(c, p["sedge"][0], (CARD * rng.uniform(0.28, 0.72), ground), up + rng.uniform(-0.2, 0.2), rng.uniform(1.1, 2.1), k, rng, 0.6 + 0.4 * i / 5, squash=rng.uniform(0.7, 1.1), tone=(1.0, 0.92, 0.80) if seed % 2 else (1.35, 0.98, 0.85))
    elif kind == "reeds":
        # Tall grass at the edge of the water, green below and like straw above.
        k = CARD / 4.2
        for i in range(120):
            foot = np.array([CARD * (0.5 + rng.normal(0, 0.12)), ground])
            tall, lean = rng.uniform(1.4, 3.9) * k, rng.normal(0, 0.16)
            tip = foot + (lean * tall * 1.6, -tall * 0.96)
            l = rng.uniform(0.6, 1.1)
            col = np.array([(0.44, 0.46, 0.18), (0.56, 0.48, 0.26), (0.34, 0.40, 0.15), (0.62, 0.52, 0.32)][rng.integers(4)]) * l
            stick(c, [foot, foot + (tip - foot) * 0.5 - (lean * tall * 0.3, 0), tip], (4.2, 1.2), col, rng)
        lay(c, p["sedge"][0], (CARD * 0.5, ground), up, 1.8, k, rng, 0.9)
    elif kind == "dwarf":
        k = CARD / 4.0
        for i in range(3):
            lay(c, p["dwarf"][0], (CARD * (0.5 + (i - 1) * 0.10 * (i < 2)), ground), up + rng.uniform(-0.22, 0.22), rng.uniform(2.3, 3.4), k, rng, 0.62 + 0.19 * i, squash=rng.uniform(0.85, 1.1), tone=(0.84, 0.92, 0.78))
    elif kind == "shield":
        k = CARD / 2.6
        for i in range(9):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["shield"][0], (CARD * (0.5 + a * 0.10), ground), up + a * 1.12, rng.uniform(1.2, 2.0) * (1 - 0.2 * abs(a)), k, rng, 0.55 + 0.45 * i / 9, squash=rng.uniform(0.45, 0.95), tone=(0.95, 0.92, 0.78))
    elif kind in ("bay", "yellow"):
        # Loose young growth below the trees, green or already turning.
        k = CARD / 2.8
        for i in range(13):
            x, tall = CARD * rng.uniform(0.2, 0.8), rng.uniform(0.1, 1.5)
            a, foot = up + rng.uniform(-0.5, 0.5), np.array([x, ground])
            top = foot + tall * k * np.array([math.cos(a), math.sin(a)])
            stick(c, [foot, top], (3.5, 2.0), (0.34, 0.27, 0.21), rng)
            for _ in range(2):
                q = p["tupelo" if kind == "yellow" else "live"][0]
                t = rng.uniform(0.5, 1.0)
                lay(c, q, foot + (top - foot) * t, a + rng.uniform(-1.0, 1.0), q.feet * rng.uniform(0.45, 0.75), k, rng, 0.55 + 0.45 * i / 12, squash=rng.uniform(0.5, 1.0), tone=[(1.5, 0.98, 0.8), (1.25, 0.95, 0.8), (1.7, 0.88, 0.75)][rng.integers(3)] if kind == "yellow" else (1.05, 1.0, 0.9))
    elif kind == "grass":
        k = CARD / 2.0
        for i in range(7):
            lay(c, p["grass"][0], (CARD * rng.uniform(0.24, 0.76), ground), up + rng.uniform(-0.3, 0.3), rng.uniform(0.8, 1.55), k, rng, 0.6 + 0.4 * i / 6, squash=rng.uniform(0.7, 1.1))
    elif kind == "fern":
        k = CARD / 3.0
        n = 9
        for i in range(n):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["fern"][0], (CARD * (0.5 + a * 0.10), ground), up + a * 1.12, rng.uniform(1.4, 2.3) * (1 - 0.2 * abs(a)), k, rng, 0.55 + 0.45 * i / n, squash=rng.uniform(0.45, 0.95), tone=(1.0, 0.94, 0.84))
    elif kind == "sword":
        # Evergreen ferns of the wet woods, whose old fronds lie flat.
        k = CARD / 3.0
        n = 12
        for i in range(n):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["sword"][0], (CARD * (0.5 + a * 0.08), ground), up + a * 1.22, rng.uniform(1.5, 2.4) * (1 - 0.2 * abs(a)), k, rng, 0.5 + 0.5 * i / n, squash=rng.uniform(0.45, 0.85))
    elif kind == "polystichum":
        # A great clump of fronds from one crown, dark and shiny, with last year's brown ones below them.
        k = CARD / 3.6
        for i in range(7):
            s = 1 if i % 2 else -1
            lay(c, p["frond"][0], (CARD * 0.5, ground - 6), up + s * rng.uniform(1.15, 1.52), rng.uniform(1.0, 1.55), k, rng, 0.75, squash=rng.uniform(0.35, 0.6), tone=(1.05, 0.52, 0.55))
        n = 17
        for i in range(n):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["frond"][0], (CARD * (0.5 + a * 0.05), ground), up + a * 1.28, rng.uniform(1.9, 2.75) * (1 - 0.22 * abs(a)), k, rng, 0.48 + 0.5 * i / n, squash=rng.uniform(0.5, 0.95), tone=(0.80, 0.92, 0.72))
        lay(c, p["polystichum"][0], (CARD * 0.5, ground), up, 1.7, k, rng, 0.9, tone=(0.85, 0.95, 0.75))
    elif kind == "deerfern":
        k = CARD / 2.0
        for i in range(8):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["deerfern" if i % 3 else "polystichum"][0], (CARD * (0.5 + a * 0.26), ground), up + a * 0.5, rng.uniform(0.8, 1.35), k, rng, 0.62 + 0.4 * i / 7, squash=rng.uniform(0.8, 1.2), tone=(0.74, 0.86, 0.72))
    elif kind in ("berries", "huckle"):
        # Salal with leaves like leather, or thin huckleberry with some salal below it.
        k = CARD / 2.7
        q = "salal" if kind == "berries" else "huckle"
        for i in range(16):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            foot = np.array([CARD * (0.5 + a * 0.30), ground - k * rng.uniform(0, 0.95) * (i % 3 != 0)])
            if i % 3:
                stick(c, [(CARD * (0.5 + a * 0.15), ground), foot], (3.5, 2.5), (0.30, 0.22, 0.16), rng)
            f = "salal" if i % 5 == 0 else q
            lay(c, p[f][0], foot, up + a * 0.6 + rng.uniform(-0.3, 0.3), p[f][0].feet * rng.uniform(0.7, 1.05), k, rng, 0.58 + 0.45 * i / 15, squash=rng.uniform(0.6, 1.0), tone=(0.86, 0.95, 0.80))
    elif kind == "sorrel":
        # A low carpet of wood sorrel with deer ferns in it.
        k = CARD / 1.7
        for i in range(3):
            lay(c, p["deerfern"][0], (CARD * rng.uniform(0.3, 0.7), ground), up + rng.uniform(-0.3, 0.3), rng.uniform(0.7, 1.1), k, rng, 0.8, tone=(0.74, 0.86, 0.72))
        for i in range(34):
            x = rng.uniform(0.12, 0.88)
            lay(c, p["sorrel"][0], (CARD * x, ground - k * rng.uniform(0.02, 0.42) * (1 - abs(x - 0.5) * 1.6)), up + rng.uniform(-0.5, 0.5), rng.uniform(0.16, 0.24), k, rng, 0.6 + 0.45 * i / 33, squash=rng.uniform(0.9, 1.3), tone=(0.95, 1.0, 0.7))
    elif kind == "vine":
        # Young vine maples, from green over yellow to red.
        k = CARD / 2.9
        for i in range(13):
            x, tall = CARD * rng.uniform(0.25, 0.75), rng.uniform(0.3, 1.7)
            a, foot = up + rng.uniform(-0.5, 0.5), np.array([x, ground])
            top = foot + tall * k * np.array([math.cos(a), math.sin(a)])
            stick(c, [foot, top], (4.0, 2.0), (0.30, 0.27, 0.18), rng)
            for _ in range(2):
                t = rng.uniform(0.45, 1.0)
                q = p[("vine", "vine_green", "vine_green", "vine_gold", "vine_gold")[rng.integers(5)]][0]
                lay(c, q, foot + (top - foot) * t, a + rng.uniform(-1.0, 1.0), q.feet * rng.uniform(0.55, 0.85), k, rng, 0.6 + 0.4 * i / 12, squash=rng.uniform(0.5, 1.0), tone=(0.98, 1.02, 0.75))
    elif kind == "salal":
        # Leathery leaves of salal, and huckleberry between them.
        k = CARD / 2.5
        for i in range(15):
            q = p["berry"][0] if i % 4 == 0 else p["leaves_wa"][i % 2]
            lay(c, q, (CARD * rng.uniform(0.22, 0.78), ground - k * rng.uniform(0, 0.75) * (i % 4 != 0)), up + rng.uniform(-0.8, 0.8), q.feet * rng.uniform(0.7, 1.05), k, rng, 0.5 + 0.5 * i / 14, squash=rng.uniform(0.6, 1.0))
    elif kind == "laurel":
        # Stiff evergreen leaves in whorls at the ends of crooked twigs.
        k = CARD / 2.5
        for i in range(17):
            x, tall = CARD * rng.uniform(0.2, 0.8), rng.uniform(0.15, 1.35 if kind == "laurel" else 0.9)
            a, foot = up + rng.uniform(-0.5, 0.5), np.array([x, ground])
            top = foot + tall * k * np.array([math.cos(a), math.sin(a)])
            stick(c, [foot, foot + (top - foot) * 0.5 + rng.uniform(-12, 12, 2), top], (5, 3), (0.30, 0.25, 0.21), rng)
            for j in range(9):
                b, long = a + rng.uniform(-1.9, 1.9), k * rng.uniform(0.20, 0.36)
                way = np.array([math.cos(b), math.sin(b)])
                l = (0.55 + 0.45 * i / 16) * rng.uniform(0.7, 1.15)
                green = np.array((0.20, 0.31, 0.12) if rng.random() < 0.8 else (0.34, 0.36, 0.14)) * l
                stick(c, [top, top + way * long * 0.5], (long * 0.05, long * 0.17), green, rng)
                stick(c, [top + way * long * 0.5, top + way * long], (long * 0.17, 1.0), green * 1.12, rng)
                stick(c, [top, top + way * long * 0.9], (1.6, 0.8), green * 1.7, rng)
    elif kind == "tussock":
        k = CARD / 2.3
        q = p["tussock"][seed % 2]
        for i in range(3):
            lay(c, q, (CARD * (0.5 + (i - 1) * rng.uniform(0.10, 0.2)), ground - 20), up + rng.uniform(-0.12, 0.12), q.feet * rng.uniform(0.7, 1.05), k, rng, 0.75 + 0.12 * i)
    elif kind == "bracken":
        k = CARD / 2.6
        for i in range(7):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["bracken"][1], (CARD * (0.5 + a * 0.08), ground), up + a * 1.05, rng.uniform(1.0, 1.9) * (1 - 0.2 * abs(a)), k, rng, 0.55 + 0.45 * i / 7, squash=rng.uniform(0.5, 1.0))
        lay(c, p["bracken"][0], (CARD * 0.5, ground - 60), up + rng.uniform(-0.2, 0.2), 1.35, k, rng, 1.0)
    elif kind == "brush":
        # Twigs of blueberry and spicebush in a thick round bush.
        k = CARD / 3.4
        for i in range(13):
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            q = p["brush_pa"][rng.integers(2)]
            lay(c, q, (CARD * (0.5 + a * 0.16), ground), up + a * 0.55, rng.uniform(1.7, 3.0) * (1 - 0.22 * abs(a)), k, rng, 0.75 + 0.55 * i / 13, squash=rng.uniform(0.6, 1.0), tone=(1.40, 1.32, 1.10))
    elif kind == "bush":
        k = CARD / 2.7
        for i in range(4):
            lay(c, p["bush"][0], (CARD * rng.uniform(0.32, 0.68), ground), up + rng.uniform(-0.25, 0.25), rng.uniform(1.1, 2.0), k, rng, 0.6 + 0.4 * i / 3, tone=(1.0, 1.0, 0.8) if i % 2 else (0.85, 1.0, 0.65))
    elif kind == "seedling":
        k = CARD / 2.4
        for i in range(5):
            x = CARD * rng.uniform(0.2, 0.8)
            tall, lean = rng.uniform(0.5, 1.6), rng.uniform(-0.25, 0.25)
            top = np.array([x + lean * tall * k, ground - tall * k])
            stick(c, [(x, ground), (x + lean * tall * k * 0.3, ground - tall * k * 0.5), top], (5, 2.5), (0.33, 0.27, 0.22), rng)
            for j in range(4):
                t = rng.uniform(0.45, 1)
                q = p[("birch", "birch", "maple")[rng.integers(3)]]
                q = q[rng.integers(len(q))]
                green = (0.72, 1.0, 0.7) if rng.random() < 0.45 else (1, 1, 1)
                lay(c, q, np.array([x, ground]) * (1 - t) + top * t, up + rng.uniform(-1.4, 1.4), rng.uniform(0.6, 0.95), k, rng, 0.7 + 0.3 * j / 3, squash=rng.uniform(0.5, 0.9), tone=green)
    elif kind in ("wire", "straw", "stalks"):
        k = CARD / 2.4
        for i in range(6):
            tone = {"wire": [(1.0, 0.98, 0.72), (0.74, 0.88, 0.60), (0.85, 0.92, 0.66)], "straw": [(1.05, 1.0, 0.85), (0.95, 0.92, 0.75), (1.0, 0.90, 0.72)], "stalks": [(1.05, 0.84, 0.66)]}[kind]
            tone = tone[rng.integers(len(tone))]
            lay(c, p["wire"][0], (CARD * rng.uniform(0.26, 0.74), ground), up + rng.uniform(-0.22, 0.22), rng.uniform(1.2, 1.9) if kind != "stalks" else rng.uniform(1.7, 2.3), k, rng, 0.6 + 0.4 * i / 5, squash=rng.uniform(0.75, 1.15) if kind != "stalks" else rng.uniform(0.4, 0.7), tone=tone)
    elif kind == "palmetto":
        k = CARD / 3.6
        n = 11
        for i in range(n):
            # Fans on stems of their own, the outer ones lower and seen more from the side.
            a = (i * 0.618 + rng.uniform(-0.1, 0.1)) % 1.0 * 2 - 1
            lay(c, p["palmetto"][0], (CARD * (0.5 + a * 0.12), ground), up + a * 1.0, rng.uniform(1.5, 2.6) * (1 - 0.18 * abs(a)), k, rng, 0.45 + 0.55 * i / n, squash=rng.uniform(0.45, 1.0), tone=(1.25, 1.0, 0.72))
        lay(c, p["palmetto"][0], (CARD * 0.42, ground), up - 1.25, 1.5, k, rng, 0.8, squash=0.4, tone=(2.3, 1.05, 1.5))
        lay(c, p["palmetto"][0], (CARD * 0.58, ground), up + 1.35, 1.4, k, rng, 0.7, squash=0.4, tone=(2.3, 1.05, 1.5))
    elif kind == "gall":
        k = CARD / 2.5
        # Loose twigs with small dull leaves, one above the other.
        for i in range(13):
            x, tall = CARD * rng.uniform(0.18, 0.82), rng.uniform(0.0, 0.9)
            a, foot = up + rng.uniform(-0.6, 0.6), np.array([x, ground])
            top = foot + tall * k * np.array([math.cos(a), math.sin(a)])
            stick(c, [foot, top], (3.5, 2.5), (0.30, 0.23, 0.18), rng)
            lay(c, p["gall"][0], top, a, rng.uniform(0.7, 1.1), k, rng, 0.5 + 0.45 * i / 12, squash=rng.uniform(0.6, 1.0), tone=[(1.35, 0.95, 0.85), (1.05, 0.88, 0.8), (1.7, 0.97, 0.9)][rng.integers(3)])
    elif kind == "piney":
        k = CARD / 2.4
        for i in range(3):
            lay(c, p["gall"][0], (CARD * rng.uniform(0.25, 0.75), ground), up + rng.uniform(-0.4, 0.4), rng.uniform(0.8, 1.4), k, rng, 0.75, tone=(1.15, 0.95, 0.7))
        for i in range(4):
            lay(c, p["wire"][0], (CARD * rng.uniform(0.2, 0.8), ground), up + rng.uniform(-0.25, 0.25), rng.uniform(1.0, 1.8), k, rng, 0.85, tone=(0.95, 1.0, 0.65))
        lay(c, p["palmetto"][0], (CARD * rng.uniform(0.35, 0.65), ground), up + rng.uniform(-0.3, 0.3), 1.5, k, rng, 0.95, squash=0.7, tone=(1.05, 1.0, 0.72))
    elif kind == "mixed":
        k = CARD / 2.4
        for i in range(3):
            lay(c, p["fern"][0], (CARD * rng.uniform(0.35, 0.65), ground), up + rng.uniform(-1, 1), rng.uniform(1.0, 1.6), k, rng, 0.65, squash=rng.uniform(0.5, 0.9), tone=(1.0, 0.94, 0.84))
        for i in range(4):
            lay(c, p["grass"][0], (CARD * rng.uniform(0.25, 0.75), ground), up + rng.uniform(-0.3, 0.3), rng.uniform(0.7, 1.3), k, rng, 0.8)
        lay(c, p["bush"][0], (CARD * 0.5, ground), up, 1.3, k, rng, 1.0, tone=(0.9, 1.0, 0.7))
    return c


def tiled(p, seed=1, soft=0.12):
    """Repeats without a seam, in both directions: its own middle covers the edges, along a ragged line."""
    h, w = p.shape[:2]
    rng = np.random.default_rng(seed)
    for axis, n in ((1, w), (0, h)):
        q = np.roll(p, n // 2, axis)
        at = np.abs((np.arange(n) + 0.5) / n * 2 - 1)
        at = at[None, :] if axis == 1 else at[:, None]
        wild = ndimage.gaussian_filter(rng.standard_normal((h, w)), max(3, n / 60), mode="wrap")
        line = at + wild / wild.std() * 0.05
        m = np.clip((line - (0.80 - soft)) / soft, 0, 1)[..., None]
        p = p * (1 - m) + q * m
    return p


def patch(box, size, seed=1, even=0.75):
    """A part of the picture of bark and stones, evenly lit, that repeats."""
    rgb = np.asarray(Image.open(HERE / "bark.webp").convert("RGB").crop(box).resize((size, size), Image.LANCZOS), "f4") / 255
    # Smooth light and shade go: the trunk's own roundness is drawn by the game.
    soft = np.stack([ndimage.gaussian_filter(rgb.mean(2), size / 7, mode="nearest")] * 3, 2)
    rgb = rgb * (soft.mean() / soft) ** even
    return np.clip(tiled(rgb, seed), 0, 1)


def round_bark(size, seed=1):
    """The piece of a pine's trunk, rolled out flat: a third of the way around it, and twice as high as other
    bark (see `trunk` in grown.rs), so that one does not see it repeat."""
    s = 2720 / 2576
    rgb = source("georgia")[0]
    turn = np.radians(np.linspace(-60, 60, 1024))
    xs, ys = (1291 + 181 * np.sin(turn)) * s, np.linspace(118, 610, 1500) * s
    p = np.stack([ndimage.map_coordinates(rgb[..., k], np.meshgrid(ys, xs, indexing="ij"), order=1) for k in range(3)], 2)
    p = np.dstack([np.asarray(Image.fromarray(p[..., k].astype("f4")).resize((size, size), Image.LANCZOS)) for k in range(3)])
    soft = ndimage.gaussian_filter(p.mean(2), (size / 5, size / 7), mode="nearest")[..., None]
    return np.clip(tiled(p * (soft.mean() / soft) ** 0.75, seed), 0, 1)


def dead_bark(size):
    """Of a pine that has lain for years: grey, with a little lichen on it."""
    p = patch(BARK["oak"], size, 3)
    p = 0.35 * p + 0.65 * p.mean(2, keepdims=True) * (1.12, 1.06, 0.98)
    m = ndimage.gaussian_filter(np.random.default_rng(4).standard_normal((size, size)), size / 26, mode="wrap")
    m = np.clip(m / m.std() - 0.9, 0, 1)[..., None]
    return np.clip(p * (1 - m) + patch(BARK["lichen"], size) * m, 0, 1)


def finish(c):
    """Straight colours that go on under what is see-through."""
    a = c[..., 3]
    rgb = c[..., :3] / np.maximum(a, 1e-4)[..., None]
    near = ndimage.distance_transform_edt(a < 0.4, return_distances=False, return_indices=True)
    rgb = rgb[near[0], near[1]]
    far = ndimage.distance_transform_edt(a < 0.02) > 40
    rgb[far] = rgb[a > 0.5].mean(0)
    return np.dstack([rgb, a])


def sheet(four, out):
    """Four square cards to a sheet of twice their size."""
    half = CARD // 2
    small = [np.dstack([np.asarray(Image.fromarray(q[..., k].astype("f4")).resize((half, half), Image.BOX)) for k in range(4)]) if q.shape[0] != half else q for q in four]
    p = np.vstack([np.hstack(small[:2]), np.hstack(small[2:])])
    Image.fromarray((p.clip(0, 1) * 255).round().astype("u1")).save(out, optimize=True)


solid = lambda rgb: np.dstack([rgb, np.ones(rgb.shape[:2])])
BARK = {
    # Around 2 feet wide and a foot and a half high, in the picture's own pixels.
    "birch": (205, 215, 775, 362),
    "maple": (1085, 100, 1600, 455),
    "oak": (1935, 100, 2450, 455),
    "pine": (240, 580, 745, 935),
    "moss": (1130, 610, 1560, 850),
    "stone": (1180, 1130, 1480, 1370),
    "lichen": (2010, 640, 2310, 800),
}


def cypress_bark(size, seed=1):
    """Bald cypress: long grey-brown strips. In its picture the trunk lies on its side."""
    rgb = source("louisiana")[0][1950:2150, 1208:1556]
    p = np.rot90(rgb).copy()
    p = np.dstack([np.asarray(Image.fromarray(p[..., k].astype("f4")).resize((size, size), Image.LANCZOS)) for k in range(3)])
    soft = np.stack([ndimage.gaussian_filter(p.mean(2), size / 7, mode="nearest")] * 3, 2)
    p = p * (soft.mean() / soft) ** 0.75
    return np.clip(tiled(p, seed), 0, 1)


def brush_bark(size, seed=1):
    """Mesquite: dark, in long rough plates. In its picture the trunk lies on its side."""
    s = 1728 / 1659
    rgb = source("texas")[0][round(1885 * s) : round(2035 * s), round(690 * s) : round(930 * s)]
    p = np.rot90(rgb).copy()
    p = np.dstack([np.asarray(Image.fromarray(p[..., k].astype("f4")).resize((size, size), Image.LANCZOS)) for k in range(3)])
    soft = np.stack([ndimage.gaussian_filter(p.mean(2), size / 7, mode="nearest")] * 3, 2)
    return np.clip(tiled(p * (soft.mean() / soft) ** 0.75, seed), 0, 1)


def spruce_bark(size, seed=1):
    """Sitka spruce: thin grey scales over red-brown. In its picture the trunk lies on its side."""
    s = 1728 / 1659
    rgb = source("oregon")[0][round(1875 * s) : round(2055 * s), round(1110 * s) : round(1480 * s)]
    p = np.rot90(rgb).copy()
    p = np.dstack([np.asarray(Image.fromarray(p[..., k].astype("f4")).resize((size, size), Image.LANCZOS)) for k in range(3)])
    soft = np.stack([ndimage.gaussian_filter(p.mean(2), size / 7, mode="nearest")] * 3, 2)
    return np.clip(tiled(p * (soft.mean() / soft) ** 0.75, seed), 0, 1)


def moss_pile(size, seed=1):
    """The square of moss, evenly lit: it covers logs, stumps and the trunks of maples."""
    s = 1728 / 1659
    rgb = source("oregon")[0][round(1835 * s) : round(2055 * s), round(718 * s) : round(944 * s)]
    p = np.dstack([np.asarray(Image.fromarray(rgb[..., k].astype("f4")).resize((size, size), Image.LANCZOS)) for k in range(3)])
    soft = np.stack([ndimage.gaussian_filter(p.mean(2), size / 6, mode="nearest")] * 3, 2)
    return np.clip(tiled(p * (soft.mean() / soft) ** 0.7, seed), 0, 1)


def make_cards(folder):
    out = folder / "cards"
    four = lambda f, **k: [finish(f(seed=s, **k)) for s in range(4)]
    names = {
        "maple_gold": lambda: four(lambda seed: twig("maple", 10 + seed, tone=(0.98, 0.94, 0.8))),
        "maple_red": lambda: four(lambda seed: twig("red", 20 + seed, tone=(0.95, 0.9, 0.85))),
        "birch_gold": lambda: four(lambda seed: twig("birch", 30 + seed, sides=7, each=5, size=1.05, bark=(0.34, 0.27, 0.22), hang=0.3)),
        "oak_rust": lambda: four(lambda seed: twig("oak", 40 + seed)),
        "pine_white": lambda: four(lambda seed: bough(50 + seed)),
        "beech_tan": lambda: four(lambda seed: twig("beech", 120 + seed, feet=4.6, sides=8, each=4, size=0.92, bark=(0.40, 0.37, 0.34), hang=0.15, vary=0.02, tone=(0.98, 0.88, 0.94))),
        "hemlock": lambda: four(lambda seed: needles("hemlock", 140 + seed, False)),
        "hemlock_snow": lambda: four(lambda seed: needles("hemlock", 140 + seed, True)),
        "fir": lambda: four(lambda seed: needles("fir", 150 + seed, False)),
        "fir_snow": lambda: four(lambda seed: needles("fir", 150 + seed, True)),
        "cedar": lambda: four(lambda seed: needles("cedar", 160 + seed, False)),
        "cedar_snow": lambda: four(lambda seed: needles("cedar", 160 + seed, True)),
        "twigs_pa": lambda: four(lambda seed: bare_twigs(130 + seed)),
        "low_pa": lambda: [finish(low(*a)) for a in (("tussock", 1), ("tussock", 2), ("bracken", 3), ("bracken", 4))],
        "low_pa_more": lambda: [finish(low(*a)) for a in (("brush", 5), ("brush", 6), ("brush", 7), ("brush", 8))],
        "low_wa": lambda: [finish(low(*a)) for a in (("sword", 1), ("sword", 2), ("sword", 3), ("salal", 4))],
        "twigs_alder": lambda: four(lambda seed: twig("alder", 170 + seed, feet=8.0, sides=3, each=1, size=0.85, bark=(0.36, 0.34, 0.32))),
        "low_mi": lambda: [finish(low(*a)) for a in (("grass", 1), ("grass", 2), ("fern", 3), ("fern", 4))],
        "low_mi_more": lambda: [finish(low(*a)) for a in (("bush", 5), ("bush", 6), ("seedling", 7), ("mixed", 8))],
        "leaves_mi": lambda: four(lambda seed: scattered(70 + seed)),
        "bark_mi": lambda: [solid(patch(BARK[n], CARD // 2)) for n in ("birch", "maple", "oak", "pine")],
        "pine_long": lambda: four(lambda seed: longleaf(80 + seed)),
        "pine_bottle": lambda: four(lambda seed: bottle(90 + seed)),
        "oak_turkey": lambda: four(lambda seed: twig("turkey", 100 + seed, sides=8, each=5, size=0.66, tone=(0.92, 1.05, 0.75))),
        "low_ga": lambda: [finish(low(*a)) for a in (("wire", 1), ("straw", 2), ("palmetto", 3), ("palmetto", 4))],
        "low_ga_more": lambda: [finish(low(*a)) for a in (("gall", 5), ("gall", 6), ("stalks", 7), ("piney", 8))],
        "leaves_ga": lambda: four(lambda seed: fallen(110 + seed)),
        "cypress_rust": lambda: four(lambda seed: feathery(180 + seed, green=0.10 if seed < 3 else 0.4)),
        "oak_live": lambda: four(lambda seed: twig("live", 190 + seed, feet=5.0, sides=7, each=4, size=0.72, bark=(0.33, 0.29, 0.25), tone=(0.95, 1.0, 0.82))),
        "tupelo_gold": lambda: four(lambda seed: twig("tupelo", 200 + seed, feet=5.4, sides=8, each=3, size=0.8, tone=[(1.75, 1.02, 0.85), (1.45, 1.0, 0.85), (1.2, 0.98, 0.85), (1.95, 0.92, 0.8)][seed % 4], hang=0.2)),
        "moss_hanging": lambda: [finish(q) for q in (curtain(1), curtain(2), curtain(3), limb_ferns(4))],
        "palm_leaf": lambda: four(lambda seed: fan(208 + seed)),
        "low_la": lambda: [finish(low(*a)) for a in (("sedge", 1), ("sedge", 2), ("dwarf", 3), ("dwarf", 4))],
        "low_la_more": lambda: [finish(low(*a)) for a in (("bay", 5), ("yellow", 6), ("reeds", 7), ("shield", 8))],
        "leaves_la": lambda: four(lambda seed: scattered(220 + seed, "loose_la")),
        "bark_la": lambda: [solid(q) for q in (cypress_bark(CARD // 2), cypress_bark(CARD // 2, 2)[::-1, ::-1], patch(BARK["oak"], CARD // 2), dead_bark(CARD // 2))],
        "mesquite": lambda: four(lambda seed: twig("mesquite", 230 + seed, feet=4.8, sides=16, each=6, size=0.50, bark=(0.30, 0.25, 0.22), tone=[(0.98, 0.98, 0.72), (1.10, 1.00, 0.68), (0.90, 0.96, 0.72), (1.04, 1.00, 0.70)][seed % 4], hang=0.55)),
        "scrub": lambda: four(lambda seed: scrub(240 + seed)),
        "oak_tx": lambda: four(lambda seed: twig("live_tx", 250 + seed, feet=4.4, sides=12, each=6, size=0.66, bark=(0.36, 0.32, 0.28), tone=(0.86, 0.98, 0.78))),
        "juniper": lambda: four(lambda seed: twig("juniper", 260 + seed, feet=4.0, sides=9, each=4, size=1.05, bark=(0.36, 0.27, 0.22), tone=(1.12, 1.02, 0.80))),
        "pear_pads": lambda: four(one_pad),
        "low_tx": lambda: [finish(low(*a)) for a in (("gold", 1), ("gold", 2), ("bunch", 3), ("bunch", 4))],
        "low_tx_more": lambda: [finish(low(*a)) for a in (("scrub", 5), ("weeds", 6), ("pear", 7), ("yucca", 8))],
        "leaves_tx": lambda: four(lambda seed: scattered(270 + seed, "loose_tx")),
        "bark_tx": lambda: [solid(q) for q in (brush_bark(CARD // 2), brush_bark(CARD // 2, 2)[::-1, ::-1], patch(BARK["oak"], CARD // 2), dead_bark(CARD // 2))],
        "sitka": lambda: four(lambda seed: flat_bough("sitka", 300 + seed, tone=(0.86, 0.92, 0.78))),
        "western": lambda: four(lambda seed: flat_bough("western", 310 + seed, tone=(0.86, 0.94, 0.74), size=1.05)),
        "maple_or": lambda: four(lambda seed: twig("bigleaf", 320 + seed, feet=6.0, sides=7, each=4, size=0.92, bark=(0.26, 0.24, 0.14), hang=0.25, tone=[(1.0, 0.98, 0.72), (0.92, 1.0, 0.70), (0.98, 0.90, 0.70), (0.85, 1.0, 0.72)][seed % 4])),
        "vine_or": lambda: four(lambda seed: twig(["vine_gold vine_gold vine_green", "vine_green", "vine vine_gold", "vine_green vine_green vine_gold"][seed % 4], 330 + seed, feet=4.6, sides=8, each=[6, 4, 5, 5][seed % 4], size=0.75, bark=(0.30, 0.29, 0.16), hang=0.1, tone=[(0.98, 0.98, 0.75), (1.05, 1.08, 0.70), (0.95, 1.0, 0.85), (1.1, 1.08, 0.75)][seed % 4])),
        "moss_or": lambda: [finish(q) for q in (curtain(11, 4.0, "beard", (0.90, 0.92, 0.80), (0.40, 0.42, 0.16), 9, 0, 1.5), curtain(12, 4.0, "beard", (0.95, 0.96, 0.85), (0.40, 0.42, 0.16), 10, 0, 1.5), curtain(13, 4.0, "beard", (0.85, 0.90, 0.80), (0.36, 0.39, 0.15), 8, 0, 1.7), limb_ferns(14, "deerfern", (0.80, 0.90, 0.65)))],
        "low_or": lambda: [finish(low(*a)) for a in (("deerfern", 1), ("sorrel", 2), ("polystichum", 3), ("polystichum", 4))],
        "low_or_more": lambda: [finish(low(*a)) for a in (("berries", 5), ("huckle", 6), ("vine", 7), ("sorrel", 8))],
        "leaves_or": lambda: four(lambda seed: scattered(340 + seed, "loose_or")),
        "bark_or": lambda: [solid(q) for q in (spruce_bark(CARD // 2), spruce_bark(CARD // 2, 2)[::-1, ::-1], patch(BARK["maple"], CARD // 2), moss_pile(CARD // 2))],
        "water_or": lambda: [finish(q) for q in (floating(5, "leaves", 3), floating(6, "leaves", 2), floating(7, "leaves", 2), floating(8, "leaves", 5))],
        "water_la": lambda: [finish(q) for q in (floating(1, "duckweed", 420), floating(2, "needles", 170), floating(3, "duckweed", 150), floating(4, "needles", 420))],
        "bark_ga": lambda: [solid(q) for q in (round_bark(CARD // 2), round_bark(CARD // 2, 2)[::-1, ::-1], patch(BARK["oak"], CARD // 2), dead_bark(CARD // 2))],
        "wood": lambda: [solid(np.asarray(Image.open(HERE / "bark.webp").convert("RGB").crop((300, 1065, 675, 1435)).resize((512, 512), Image.LANCZOS), "f4") / 255)] + [solid(patch(BARK[n], CARD // 2)) for n in ("moss", "stone", "lichen")],
    }
    return {n: (lambda f=f, n=n: sheet(f(), out / f"{n}.png")) for n, f in names.items()}


def litter(seed, mix, count, soil, needles=0, grass=0, twigs=26, dark=0.6, dull=0.3, feet=10.0, bright=1.35, kinds="loose", long=(0.25, 0.42), heights=False, below=None):
    """The ground from above: `feet` of it in a picture, with leaves of their real size.
    `mix`: how many of each kind lie there, as (piece, colour, share)."""
    from ground import fractal

    N = 1024
    rng = np.random.default_rng(seed)
    k = N / feet
    base = np.array(soil)[None, None] * (0.6 + 0.8 * fractal(rng, 200, N)[..., None])
    if below is not None:
        base = below * (0.75 + 0.5 * fractal(rng, 200, N)[..., None])
    c = np.dstack([base, np.ones((N, N))]).astype("f4")
    p = pieces()
    shares = np.array([m[2] for m in mix], float)
    # How high each leaf lies, for snow that covers the lowest first.
    high = np.zeros((N, N, 4), "f4")
    
    def fine(n, long, colours):
        for _ in range(n):
            a, x, y = rng.uniform(0, 6.283), *rng.uniform(0, N, 2)
            l = rng.uniform(*long) * k
            t = np.linspace(0, 1, max(3, int(l * 1.5)))
            bend = rng.uniform(-0.5, 0.5)
            xs = (x + np.cos(a + bend * t) * l * t).astype(int) % N
            ys = (y + np.sin(a + bend * t) * l * t).astype(int) % N
            col = np.array(colours[rng.integers(len(colours))]) * rng.uniform(0.6, 1.2)
            c[(ys + 1) % N, xs, :3] *= 0.8
            c[ys, xs, :3] = c[ys, xs, :3] * 0.25 + col * 0.75

    pine, straw = [(0.42, 0.25, 0.13), (0.50, 0.32, 0.18), (0.33, 0.20, 0.12)], [(0.55, 0.46, 0.29), (0.45, 0.38, 0.24), (0.62, 0.53, 0.35), (0.36, 0.34, 0.2)]
    fine(needles, long, pine)
    fine(grass, (0.4, 1.0), straw)
    for i in range(count):
        q, tone, _ = mix[rng.choice(len(mix), p=shares / shares.sum())]
        q = p[kinds][q]
        t = i / count
        light = (dark + (1 - dark) * t) * rng.uniform(0.72, 1.1) * bright
        at, a, f, sq = rng.uniform(0, N, 2), rng.uniform(0, 6.283), q.feet * rng.uniform(0.8, 1.25), rng.uniform(0.6, 1.0)
        s = f * k / q.long
        grey = np.array(tone) * (1 + rng.uniform(-0.12, 0.12, 3))
        mirror = rng.random() < 0.5
        stamp(c, q, at + (1.2, 2.0), a, s * 1.02, mirror, (0, 0, 0), sq, True, 0.42)
        stamp(c, q, at, a, s, mirror, grey * light, sq, True)
        if heights:
            flat = Piece.__new__(Piece)
            flat.p, flat.base, flat.long, flat.angle, flat.feet, flat.sizes = np.dstack([q.p[..., 3]] * 4), q.base, q.long, q.angle, q.feet, {}
            stamp(high, flat, at, a, s, mirror, (0.15 + 0.6 * t + rng.uniform(0, 0.25),) * 3, sq, True)
        if i == count * 2 // 3:
            fine(needles // 2, long, pine)
            fine(grass // 2, (0.4, 1.0), straw)
            for _ in range(twigs):
                a, l = rng.uniform(0, 6.283), rng.uniform(0.4, 1.8) * k
                b = rng.uniform(0, N, 2)
                stick(c, [b, b + l * 0.5 * np.array([math.cos(a), math.sin(a)]), b + l * np.array([math.cos(a + 0.2), math.sin(a + 0.2)])], (rng.uniform(1.5, 4.5), 1.2), (0.30, 0.24, 0.19), rng)
    rgb = c[..., :3]
    # Old leaves have lost some of their colour.
    grey = rgb @ np.array([0.3, 0.59, 0.11])
    rgb = rgb * (1 - dull) + (grey[..., None] * np.array([1.12, 0.98, 0.82])) * dull
    rgb = rgb.reshape(N // 2, 2, N // 2, 2, 3).mean((1, 3))
    if heights:
        return np.clip(rgb, 0, 1) * 255, 128 + 127 * high[..., 0].reshape(N // 2, 2, N // 2, 2).mean((1, 3)).clip(0, 1)
    return np.clip(rgb, 0, 1) * 255

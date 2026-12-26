"""Bucks whose antlers have as many points as the game counts, 4 to 18 (run inside Blender).

The model's own rack has five points on one side and four on the other. Points too many are drawn
back into the beam, and points that lack are copies of the model's own ones."""
import bmesh, bpy, math
import numpy as np
from mathutils import Matrix, Vector

# size: of the whole animal, as KINDS in deer.rs has it; rack: size of the model's own antlers;
# neck, trunk, head: how thick or large. The rare one is the 18-pointer with drop tines.
KINDS = dict(
    doe=dict(size=.87, rack=0, neck=.80, trunk=.96, head=.95),
    p4=dict(size=.90, rack=0, neck=.84, trunk=.94, head=.96, own=True),
    p6=dict(size=.92, rack=.60, neck=.87, trunk=.96, head=.97),
    p8=dict(size=.95, rack=.74, neck=.92, trunk=.98, head=.98),
    p10=dict(size=.97, rack=.86, neck=.96, trunk=.99, head=.99),
    p12=dict(size=.99, rack=.97, neck=1.0, trunk=1.0, head=1.0),
    p14=dict(size=1.0, rack=1.05, neck=1.03, trunk=1.0, head=1.0),
    p16=dict(size=1.02, rack=1.14, neck=1.07, trunk=1.02, head=1.0),
    p18=dict(size=1.03, rack=1.24, neck=1.10, trunk=1.03, head=1.0),
    rare=dict(size=1.04, rack=1.28, neck=1.12, trunk=1.04, head=1.0),
)
# The tips of the model's rack, in its own rest pose: brow tine, then along the beam to its end.
TIPS = [
    [(-.031, -.260, .678), (-.061, -.205, .767), (-.101, -.267, .762), (-.109, -.343, .728), (-.123, -.363, .660)],
    [(.018, -.299, .650), (.054, -.342, .739), (.021, -.403, .723), (-.048, -.412, .656)],
]
BROW, G2, G3, G4 = range(4)
unit = lambda v: v / np.linalg.norm(v)


class Side:
    """One antler: its points on the skin, and the way each has to go to the skull."""

    def __init__(self, co, near, on, base, tips):
        self.co, self.base = co, base
        at = np.where(on)[0]
        root = at[np.argmin(np.linalg.norm(co[at] - base, axis=1))]
        self.far, self.back = walk(co, near, root, set(at.tolist()))
        self.tips = [min((i for i in at if i in self.far), key=lambda i: np.linalg.norm(co[i] - t)) for t in tips]
        self.beam = self.way(self.tips[-1])
        line = np.array([self.middle(i) for i in self.beam[::-1]] + [co[self.tips[-1]]])
        # Where each tine leaves the beam: the first place on the way down from its tip that is
        # within the beam, and the middle of the beam there.
        self.feet, self.tines = [], []
        for t in self.tips[:-1]:
            w = self.way(t)
            low = next((n for n, i in enumerate(w) if to_line(co[i], line)[0] < .0125), len(w) - 1)
            foot = to_line(co[w[low]], line)[2]
            m = [foot] + [self.middle(i) for i in w[:low][::-1] if np.linalg.norm(co[i] - foot) > .02] + [co[t]]
            self.feet.append(foot)
            self.tines.append(np.array(m))
        self.tines.append(line)

    def way(self, i):
        w = [i]
        while self.back.get(w[-1]) is not None:
            w.append(self.back[w[-1]])
        return w

    def middle(self, i, reach=.024):
        """The middle of the horn around a point of the skin: the mean of the ring there."""
        ring = [j for j, d in self.far.items() if abs(d - self.far[i]) < .010 and np.linalg.norm(self.co[j] - self.co[i]) < reach]
        return self.co[ring].mean(0)

    def along(self, t):
        """The middle of the beam, from the skull (0) to its end (1), and which way it goes."""
        w = self.beam[::-1]
        d = np.array([self.far[i] for i in w]) / self.far[w[-1]]
        m = np.array([self.middle(i) for i in w])
        at = lambda t: np.array([np.interp(t, d, m[:, k]) for k in range(3)])
        return at(t), unit(at(min(t + .06, 1)) - at(max(t - .06, 0)))

    def tine(self, k):
        """The points of the skin of a tine, beyond the beam."""
        lines = self.tines
        out = []
        for i in self.far:
            to = [to_line(self.co[i], l) for l in lines]
            best = min(range(len(lines)), key=lambda n: to[n][0])
            if best == k and to[k][1] > .005:
                out.append(i)
        return out


def to_line(p, line):
    """How far a point is from a line of several pieces, how far along the line that is, and where."""
    best, gone = (9, 0, p), 0
    for a, b in zip(line, line[1:]):
        long = np.linalg.norm(b - a)
        if long < 1e-6:
            continue
        t = np.clip((p - a) @ (b - a) / long ** 2, 0, 1)
        d = np.linalg.norm(p - a - (b - a) * t)
        if d < best[0]:
            best = (d, gone + t * long, a + (b - a) * t)
        gone += long
    return best


def walk(co, near, root, on):
    """The shortest ways over the skin from one point."""
    import heapq
    far, back, heap = {}, {root: None}, [(0, root, None)]
    while heap:
        d, i, b = heapq.heappop(heap)
        if i in far:
            continue
        far[i], back[i] = d, b
        for j in near[i]:
            if j in on and j not in far:
                heapq.heappush(heap, (d + np.linalg.norm(co[i] - co[j]), j, i))
    return far, back


def shape(mesh, arm, kind, work, kinds):
    """Like `kinds.shape`, with the antlers of this kind; returns the objects added."""
    K = KINDS[kind]
    points = 0 if kind == "doe" else 18 if kind == "rare" else int(kind[1:])
    plain = dict(size=K["size"], ant=0 if K["rack"] == 0 else 1, neck=K["neck"], trunk=K["trunk"], head=K["head"], own=K.get("own"))
    kinds.KINDS["this"] = plain
    added = kinds.shape(mesh, arm, "this", work)
    if K["rack"] == 0:
        return added
    me = mesh.data
    z = np.load(work + "antlers.npz")
    n = len(me.vertices)
    co = np.array([v.co for v in me.vertices])
    on, side, base, axis = z["w"] > .5, z["s"], z["base"], z["axis"]
    # The corners along the seams of the picture are doubled: treat them as one.
    _, first, same = np.unique(np.round(co, 5), axis=0, return_index=True, return_inverse=True)
    same = first[same.ravel()]
    near = [set() for _ in range(n)]
    for e in me.edges:
        a, b = (int(same[i]) for i in e.vertices)
        if a != b:
            near[a].add(b)
            near[b].add(a)
    head = np.array(arm.data.bones["head"].head_local)
    shrink = lambda p: head + (np.array(p) - head) * K["head"]
    alone = same == np.arange(n)
    sides = [Side(co, near, on & (side == s) & alone, shrink(base[s]), [shrink(p) for p in TIPS[s]]) for s in range(2)]
    front = unit(np.array((-.054, -.328, .437)) - head)
    up = unit(axis.sum(0))
    new = []
    for s, a in enumerate(sides):
        want = points // 2
        out = unit(axis[s] - up * (axis[s] @ up))
        # What is too much goes back into the beam.
        gone = ([G4] if s == 0 and want < 5 else []) + ([G3] if want < 4 else [])
        for k in gone:
            foot = a.feet[k]
            for i in a.tine(k):
                for j in np.where(same == i)[0]:
                    co[j] = foot + (co[j] - foot) * .06
        mine = len(TIPS[s]) - len(gone)
        copy = lambda k, foot, way, long, wide=1: new.append((s, a, k, np.array(foot) - unit(way) * .006, unit(way), long, wide))
        length = lambda k: np.linalg.norm(a.co[a.tips[k]] - a.feet[k])
        lean = lambda k: unit(a.co[a.tips[k]] - a.feet[k])
        fork = lambda k, t: a.feet[k] * (1 - t) + a.co[a.tips[k]] * t
        extra = want - mine
        if s == 1 and want >= 5:
            p, d = a.along(.74)
            copy(G3, p, lean(G3) + d * .25, .062)
            extra -= 1
        rare = kind == "rare"
        some = []
        # A second brow tine, forks at the back of the long tines, a last tine on the beam.
        some.append(lambda: copy(G3, fork(G2, .42), lean(G2) - front * .75 + out * .15, length(G2) * .50, .85))
        some.append(lambda: copy(BROW, a.along(.17)[0], lean(BROW) + front * .8 - out * .25, length(BROW) * .8, .9))
        some.append(lambda: copy(G3, fork(G3, .45), lean(G3) + front * .55 + out * .45, length(G3) * .48, .85))
        some.append(lambda: copy(G3, a.along(.40)[0], out * .8 + up * .6 - front * .2, .048, .95))
        if rare:
            p, d = a.along(.60 if s else .66)
            some[0] = lambda: copy(G3, p, -up + d * .25 + out * .25, .078 if s else .060, 1.25)
            q = a.along(.46 if s else .38)[0]
            some[2] = lambda: copy(G3, q, -up * .8 - front * .45 + out * .5, .046 if s else .058, 1.15)
        for f in some[:extra]:
            f()
    grown(mesh, sides, same, co, new)
    # The size of the whole rack, from the skull out.
    me = mesh.data
    every = np.array([v.co for v in me.vertices])
    who = np.concatenate([np.where(z["w"] > 0, side, -1), [s for s, m in zip([t[0] for t in new], grown.counts) for _ in range(m)]]).astype(int)
    how = np.concatenate([np.clip(z["w"] * 1.6, 0, 1), np.ones(len(every) - n)])
    for s in range(2):
        m = who == s
        foot = sides[s].base - axis[s] * .008
        every[m] = foot + (every[m] - foot) * (1 + (K["rack"] - 1) * how[m])[:, None]
    me.vertices.foreach_set("co", every.ravel())
    me.update()
    return added


def grown(mesh, sides, same, co, new):
    """Moves the skin, and joins copies of tines to it."""
    me = mesh.data
    old = np.array([v.co for v in me.vertices])
    me.vertices.foreach_set("co", co.ravel())
    grown.counts = []
    bm = bmesh.new()
    bm.from_mesh(me)
    uv = bm.loops.layers.uv.active
    weights = bm.verts.layers.deform.active
    bm.faces.ensure_lookup_table()
    faces = list(bm.faces)
    group = mesh.vertex_groups["head"].index
    for s, a, k, foot, way, long, wide in new:
        # Of the side where the tine is whole.
        skin = set(a.tine(k))
        start, tip = a.feet[k], a.co[a.tips[k]]
        axis = tip - start
        turn = np.array(Vector(unit(axis)).rotation_difference(Vector(way)).to_matrix())
        f, w = long / np.linalg.norm(axis), wide * max(long / np.linalg.norm(axis), .62)
        made, n = {}, 0
        for face in faces:
            if not all(int(same[v.index]) in skin for v in face.verts):
                continue
            corners = []
            for v in face.verts:
                if v.index not in made:
                    p = old[v.index] - start
                    t = p @ unit(axis)
                    p = unit(axis) * t * f + (p - unit(axis) * t) * w
                    x = bm.verts.new(foot + turn @ p)
                    x[weights][group] = 1
                    made[v.index] = x
                    n += 1
                corners.append(made[v.index])
            g = bm.faces.new(corners)
            g.material_index, g.smooth = face.material_index, True
            for l, m in zip(g.loops, face.loops):
                l[uv].uv = m[uv].uv
        assert n > 8, f"tine {k} of side {s} has {n} corners"
        grown.counts.append(n)
    bm.to_mesh(me)
    bm.free()
    me.update()

"""Makes the skin of a deer.bin follow its bones without folds and webs: python skin.py IN OUT

A corner moves with up to four bones, and the model came with weights that tear at its skin when
the legs spread: a step across the rump, a web between chest and forelegs. This plays all clips,
smooths the bent skin while keeping its details ("delta mush", Mancewicz and others, 2014), and
looks for the weights that come nearest to that. It also closes the gap between the last and the
first picture of the run."""
import struct
import sys

import numpy as np

CORNER = np.dtype([("p", "<f4", 3), ("n", "<f4", 3), ("uv", "<f4", 2), ("b", "u1", 4), ("w", "u1", 4)])
ROOT, SPINE2, LEGS = 0, 1, range(22, 30)
RUN = 3


def read(d):
    bones, kinds, clips = struct.unpack("<3I", d[8:20])
    at, parents, inverse, meshes, moves = 20, [], [], [], []
    for _ in range(bones):
        parents.append(struct.unpack_from("<i", d, at)[0])
        inverse.append(np.frombuffer(d, "<f4", 16, at + 4).reshape(4, 4).T.astype(float))
        at += 68
    for _ in range(kinds):
        n = struct.unpack_from("<I", d, at)[0]
        meshes.append((at + 4, np.frombuffer(d, CORNER, n, at + 4).copy()))
        at += 4 + n * CORNER.itemsize
    for _ in range(clips):
        n = struct.unpack_from("<I", d, at)[0]
        moves.append((at + 4, np.frombuffer(d, "<f4", n * bones * 10, at + 4).reshape(n, bones, 10).copy()))
        at += 4 + n * bones * 40
    return parents, np.array(inverse), meshes, moves


def bend(parents, inverse, pose):
    all_ = []
    for (x, y, z, i, j, k, w, *size), p in zip(pose.astype(float), parents):
        m = np.eye(4)
        m[:3, :3] = np.array([[1 - 2 * (j * j + k * k), 2 * (i * j - k * w), 2 * (i * k + j * w)], [2 * (i * j + k * w), 1 - 2 * (i * i + k * k), 2 * (j * k - i * w)], [2 * (i * k - j * w), 2 * (j * k + i * w), 1 - 2 * (i * i + j * j)]]) * size
        m[:3, 3] = x, y, z
        all_.append(m if p < 0 else all_[p] @ m)
    return (np.array(all_) @ inverse)[:, :3]


def ramp(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


class Net:
    """Which corners are neighbours."""

    def __init__(self, tri, n):
        e = np.unique(np.sort(np.concatenate([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), 1), axis=0)
        e = np.concatenate([e, e[:, ::-1]])
        self.tri, self.n, self.e = tri, n, e
        self.count = np.maximum(np.bincount(e[:, 0], minlength=n), 1)[:, None]
        self.one = np.zeros(n, int)
        self.one[e[:, 0]] = e[:, 1]

    def smooth(self, v, times, much=0.5):
        for _ in range(times):
            near = np.stack([np.bincount(self.e[:, 0], c[self.e[:, 1]], self.n) for c in v.T], 1) / self.count
            v = v + (near - v) * much
        return v

    def frame(self, p):
        """How the skin is turned at each corner."""
        a, b, c = (p[self.tri[:, k]] for k in range(3))
        out = np.zeros_like(p)
        for k in range(3):
            np.add.at(out, self.tri[:, k], np.cross(b - a, c - a))
        length = lambda v: np.maximum(np.linalg.norm(v, axis=1), 1e-12)[:, None]
        out /= length(out)
        side = p[self.one] - p
        side -= out * (side * out).sum(1)[:, None]
        side /= length(side)
        return np.stack([out, side, np.cross(out, side)], 2)


def wanted(net, co, W, poses, times=40):
    """For each corner the quadratic form that tells how far weights take it from where it should be."""
    rest = net.smooth(co, times)
    detail = np.einsum("nji,nj->ni", net.frame(rest), co - rest)
    ends = np.c_[co, np.ones(len(co))]
    form = np.zeros((len(co), W.shape[1], W.shape[1]))
    for m in poses:
        alone = np.einsum("bij,nj->nbi", m, ends)
        soft = net.smooth(np.einsum("nb,nbi->ni", W, alone), times)
        off = alone - (soft + np.einsum("nij,nj->ni", net.frame(soft), detail))[:, None]
        form += np.einsum("nbi,nci->nbc", off, off)
    return form / len(poses)


def nearest(form, W, may, keep=1e-6, steps=400):
    """Weights from 0 to 1 that add up to 1 and make the form smallest, among the bones that may."""
    n, bones = W.shape
    size = np.trace(form, axis1=1, axis2=2) + keep
    w, y, t = W, W, 1.0
    for _ in range(steps):
        v = np.where(may, y - (np.einsum("nbc,nc->nb", form, y) + keep * (y - W)) / size[:, None], -1e9)
        high = -np.sort(-v, 1)
        over = (np.cumsum(high, 1) - 1) / np.arange(1, bones + 1)
        z = np.maximum(v - over[np.arange(n), (high > over).sum(1) - 1][:, None], 0)
        t, last = (1 + (1 + 4 * t * t) ** 0.5) / 2, t
        w, y = z, z + (last - 1) / t * (z - w)
    return w


def torn(net, co, W, poses):
    """The most triangles with an edge that is stretched to 1.8 times its length."""
    edges = lambda p: np.linalg.norm(p[net.tri] - p[np.roll(net.tri, 1, 1)], axis=2)
    rest, ends = edges(co), np.c_[co, np.ones(len(co))]
    return max(((edges(np.einsum("nb,bij,nj->ni", W, m, ends)) / np.maximum(rest, 0.004)).max(1)[rest.max(1) > 0.004] > 1.8).sum() for m in poses)


def main(source, out):
    d = bytearray(open(source, "rb").read())
    parents, inverse, meshes, moves = read(d)
    poses = [[bend(parents, inverse, m) for m in clip[::6]] for _, clip in moves]
    for at, corners in meshes:
        # Not the drawn antlers.
        skin = corners["uv"][:, 0] <= 1.5
        co, first, same = np.unique(np.round(corners["p"][skin].astype(float), 5), axis=0, return_index=True, return_inverse=True)
        same = same.ravel()
        tri = same.reshape(-1, 3)
        tri = tri[(tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 2] != tri[:, 0])]
        W = np.zeros((len(co), len(parents)))
        for k in range(4):
            np.add.at(W, (np.arange(len(co)), corners["b"][skin][first, k]), corners["w"][skin][first, k] / 255)
        net = Net(tri, len(co))
        before = [torn(net, co, W, p) for p in poses]
        # The top of the rump hangs on the thighs, and goes down when they swing back.
        x, _, z = co.T
        W2 = W.copy()
        moved = W2[:, LEGS] * (ramp(z, 0.38, 0.50) * (1 - ramp(x, -0.12, -0.05)))[:, None]
        W2[:, LEGS] -= moved
        fore = ramp(x, -0.27, -0.20)
        W2[:, ROOT] += moved.sum(1) * (1 - fore)
        W2[:, SPINE2] += moved.sum(1) * fore
        may = net.smooth((W2 > 0).astype(float), 6, 1.0) > 0
        w = nearest(wanted(net, co, W2, [m for p in poses for m in p]), W2, may)
        bones = np.argsort(-w, 1)[:, :4]
        w = np.take_along_axis(w, bones, 1)
        w = np.round(w / w.sum(1)[:, None] * 255).astype(int)
        w[:, 0] += 255 - w.sum(1)
        corners["b"][skin], corners["w"][skin] = bones[same], w[same]
        d[at : at + corners.nbytes] = corners.tobytes()
        W = np.zeros_like(W)
        np.add.at(W, (np.arange(len(co))[:, None], bones), w / 255)
        print("torn", *before, "now", *[torn(net, co, W, p) for p in poses], flush=True)
    at, run = moves[RUN]
    gap, many = run[0] - run[-1], 7
    turn = slice(3, 7)
    near = np.sign((run[0, :, turn] * run[-1, :, turn]).sum(-1, keepdims=True))
    gap[:, turn] = run[0, :, turn] * near - run[-1, :, turn]
    for f in range(many):
        run[len(run) - many + f] += gap * ramp((f + 1) / many, 0, 1)
    run[:, :, turn] /= np.linalg.norm(run[:, :, turn], axis=-1, keepdims=True)
    print("the run's ends were", np.abs(gap).max().round(3), "apart")
    d[at : at + run.nbytes] = run.astype("<f4").tobytes()
    open(out, "wb").write(d)


if __name__ == "__main__":
    main(*sys.argv[1:])

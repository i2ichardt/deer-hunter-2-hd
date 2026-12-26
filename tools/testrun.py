"""Run the game for a test on a desktop of its own: nothing shows on the screen and the real
mouse is left alone. Usage: testrun.py <seconds> [commands.txt] [shots folder]
Commands are those of dh2_input.req (see input.rs) plus
`shot NAME`, `windows`, `map FILE`, which saves the loaded map from the game's memory, and
`deer MS FILE`, which saves every animal and the player 20 times a second for so long while the
commands after it go on: see tools/deer.py. `bring N AHEAD` puts animal N (deer first) so far ahead of the player,
`strike N` hits animal N, a fox or crow, and `peek ADDRESS`
prints a float."""
import ctypes as C, ctypes.wintypes as W, os, struct, subprocess, sys, threading, time
from pathlib import Path

root = Path(__file__).resolve().parent.parent
game = Path(os.environ.get("DH2_GAME", root / "orig" / "game"))
lock = root.parent / "game-test.lock"      # shared with the Deer Hunter 1 tests: one at a time

class SI(C.Structure):
    _fields_ = [("cb", W.DWORD), ("r", W.LPWSTR), ("desk", W.LPWSTR), ("title", W.LPWSTR)] + \
        [(n, W.DWORD) for n in "x y xs ys xc yc fill flags".split()] + \
        [("show", W.WORD), ("cb2", W.WORD), ("r2", C.c_void_p), ("i", W.HANDLE), ("o", W.HANDLE), ("e", W.HANDLE)]
class PI(C.Structure):
    _fields_ = [("p", W.HANDLE), ("t", W.HANDLE), ("pid", W.DWORD), ("tid", W.DWORD)]

def windows(u, d):
    """Every window on the test desktop with its text: shows message boxes nobody can see."""
    out = []
    def text(h):
        b = C.create_unicode_buffer(400); u.InternalGetWindowText(W.HWND(h), b, 400); c = C.create_unicode_buffer(80)
        u.GetClassNameW(W.HWND(h), c, 80); r = W.RECT(); u.GetWindowRect(W.HWND(h), C.byref(r))
        return f"{c.value!r} {b.value!r} {r.left},{r.top} {r.right-r.left}x{r.bottom-r.top} visible={u.IsWindowVisible(W.HWND(h))}"
    F = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
    def child(h, _): out.append("      " + text(h)); return True
    def top(h, _): out.append("    " + text(h)); u.EnumChildWindows(W.HWND(h), F(child), 0); return True
    u.EnumDesktopWindows(W.HANDLE(d), F(top), 0)
    return "\n".join(out)

def map_memory(k, process, out):
    """Saves the loaded map (SMap, found by its vtable): the plant settings and all 65536 cells."""
    class MBI(C.Structure):
        _fields_ = [("base", C.c_void_p), ("abase", C.c_void_p), ("ap", W.DWORD), ("pid", W.WORD), ("size", C.c_size_t),
                    ("state", W.DWORD), ("protect", W.DWORD), ("type", W.DWORD)]
    def read(a, n):
        b = C.create_string_buffer(n); got = C.c_size_t()
        k.ReadProcessMemory(W.HANDLE(process), C.c_void_p(a), b, C.c_size_t(n), C.byref(got)); return b.raw[:got.value]
    def num(a): b = read(a, 4); return int.from_bytes(b, "little") if len(b) == 4 else 0
    a, m = 0x10000, MBI()
    while a < 0x80000000 and k.VirtualQueryEx(W.HANDLE(process), C.c_void_p(a), C.byref(m), C.c_size_t(C.sizeof(m))):
        if m.state == 0x1000 and m.protect == 4:
            data = read(a, m.size); i = -1
            while (i := data.find(bytes.fromhex("54474a00"), i + 1)) >= 0:
                cells = num(a + i + 0x20160)
                if i % 4 == 0 and cells and len(cells_data := read(cells, 0x400000)) == 0x400000:
                    heights = read(num(a + i + 0x20150), 0x40000)
                    Path(out).write_bytes(read(a + i + 0x100, 4) + heights + cells_data)
                    return print(f"map at {a+i:#x}, plant setting {num(a+i+0x100)}, saved to {out}")
        a = (m.base or 0) + m.size
    print("no map is loaded")

# Vtables of SDeer, SFox, SCrow, SBigFoot, SPlayer. The player stays last.
KINDS = [bytes.fromhex(v) for v in ("3c2a4a00", "0c2f4a00", "a4244a00", "ac0f4a00", "cc494a00")]

def animals(k, process):
    """A function that reads memory, and the addresses of all animals (deer first), then the player."""
    class MBI(C.Structure):
        _fields_ = [("base", C.c_void_p), ("abase", C.c_void_p), ("ap", W.DWORD), ("pid", W.WORD), ("size", C.c_size_t),
                    ("state", W.DWORD), ("protect", W.DWORD), ("type", W.DWORD)]
    def read(a, n):
        b = C.create_string_buffer(n); got = C.c_size_t()
        k.ReadProcessMemory(W.HANDLE(process), C.c_void_p(a), b, C.c_size_t(n), C.byref(got)); return b.raw[:got.value]
    a, m, deer = 0x10000, MBI(), []
    while a < 0x80000000 and k.VirtualQueryEx(W.HANDLE(process), C.c_void_p(a), C.byref(m), C.c_size_t(C.sizeof(m))):
        if m.state == 0x1000 and m.protect == 4:
            data = read(a, m.size)
            for kind in KINDS:
                i = -1
                while (i := data.find(kind, i + 1)) >= 0:
                    if i % 4 == 0 and data[i + 8:i + 12] == bytes.fromhex("b40a4a00"): deer.append((KINDS.index(kind), a + i))
        a = (m.base or 0) + m.size
    return read, [d for _, d in sorted(deer)]

def peek(k, process, at):
    b = C.c_float()
    k.ReadProcessMemory(W.HANDLE(process), C.c_void_p(at), C.byref(b), C.c_size_t(4), None); return b.value

def bring(k, process, n, ahead):
    read, all = animals(k, process)
    x, h, z = struct.unpack("<3d", read(all[-1] + 0x10, 24)); fx, _, fz = struct.unpack("<3d", read(all[-1] + 0x70, 24))
    there = struct.pack("<3d", x + fx * ahead, h, z + fz * ahead)
    k.WriteProcessMemory(W.HANDLE(process), C.c_void_p(all[n] + 0x10), there, C.c_size_t(24), None)

def strike(k, process, n):
    """What the original does to a fox or crow that is hit (0x4224c0, 0x416080)."""
    _, all = animals(k, process)
    for at, data in ((0x938, struct.pack("<i", 2)), (0x2e0, struct.pack("<d", 0.0))):
        k.WriteProcessMemory(W.HANDLE(process), C.c_void_p(all[n] + at), data, C.c_size_t(len(data)), None)

def deer_memory(k, process, ms, out):
    """Every record: seconds, address, then the 0x9e0 bytes of an SDeer or SPlayer."""
    read, deer = animals(k, process)
    print(len(deer) - 1, "animals")
    start = time.time()
    with open(out, "wb") as f:
        while (now := time.time() - start) < ms / 1000:
            for d in deer:
                data = read(d, 0x9e0)
                if data[:4] in KINDS:
                    clip = read(int.from_bytes(data[0x8e4:0x8e8], "little") + 0x58, 12).ljust(12, b"\0")
                    f.write(struct.pack("<fI", now, d) + clip + data)
            time.sleep(0.05)

def main():
    secs = int(sys.argv[1]); cmds = Path(sys.argv[2]).read_text().splitlines() if len(sys.argv) > 2 else ["wait 6000", "shot start"]
    shots = Path(sys.argv[3] if len(sys.argv) > 3 else root / "orig" / "shots"); shots.mkdir(parents=True, exist_ok=True)
    fd = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY); os.write(fd, b"deer hunter 2 test"); os.close(fd)
    u, k = C.WinDLL("user32", use_last_error=True), C.WinDLL("kernel32", use_last_error=True)
    try:
        u.CreateDesktopW.restype = W.HANDLE
        d = u.CreateDesktopW("dh2test", None, None, 0, 0x10000000, None)
        if not d: raise C.WinError(C.get_last_error())
        os.environ.update(DH2_FAKE_CURSOR="1", DH2_AUTOQUIT=str(secs), DH2_SCALE=os.environ.get("DH2_SCALE", ""))
        for n in ("dh2_input.req", "dh2_frame.req", "dh2_frame.bmp"): (game / n).unlink(missing_ok=True)
        si = SI(); si.cb = C.sizeof(si); si.desk = "dh2test"; pi = PI()
        if not k.CreateProcessW(str(game / "Deer Hunter 2.exe"), None, None, None, False, 0, None, str(game), C.byref(si), C.byref(pi)):
            raise C.WinError(C.get_last_error())
        def alive(): return k.WaitForSingleObject(W.HANDLE(pi.p), 0) == 0x102
        t0 = time.time(); threads = []
        for c in cmds:
            if not alive(): break
            c = c.strip()
            if not c or c.startswith("#"): continue
            if c.startswith("wait"): time.sleep(int(c.split()[1]) / 1000)
            elif c.startswith("map "): map_memory(k, pi.p, c.split()[1])
            elif c.startswith("deer "): threads.append(threading.Thread(target=deer_memory, args=(k, pi.p, int(c.split()[1]), c.split()[2]))); threads[-1].start()
            elif c.startswith("peek "): print(c, peek(k, pi.p, int(c.split()[1], 16)))
            elif c.startswith("bring "): bring(k, pi.p, int(c.split()[1]), float(c.split()[2]))
            elif c.startswith("strike "): strike(k, pi.p, int(c.split()[1]))
            elif c == "windows": print(f"{time.time()-t0:5.1f}s windows:\n" + windows(u, d))
            elif c.startswith("shot"):
                (game / "dh2_frame.req").touch()
                for _ in range(60):
                    if (game / "dh2_frame.bmp").exists(): break
                    time.sleep(.05)
                if (game / "dh2_frame.bmp").exists():
                    from PIL import Image
                    Image.open(game / "dh2_frame.bmp").convert("RGB").save(shots / (c.split()[1] + ".png"))
                    (game / "dh2_frame.bmp").unlink(); print(f"{time.time()-t0:5.1f}s shot", c.split()[1])
                else: print(f"{time.time()-t0:5.1f}s NO PICTURE for", c)
            else:
                (game / "dh2_input.tmp").write_text(c); os.replace(game / "dh2_input.tmp", game / "dh2_input.req"); time.sleep(.5)
        for t in threads: t.join()
        code = W.DWORD(259)
        if alive(): print("still running at the end: good"); k.TerminateProcess(W.HANDLE(pi.p), 0)
        else: k.GetExitCodeProcess(W.HANDLE(pi.p), C.byref(code)); print("EXITED by itself, code", hex(code.value))
    finally:
        lock.unlink(missing_ok=True)
main()

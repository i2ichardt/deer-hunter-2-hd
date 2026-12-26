"""Join test pictures into one: sheet.py OUT NAME NAME ..."""
import sys
from pathlib import Path
from PIL import Image
shots = Path(__file__).resolve().parent.parent / "orig" / "shots"
names = [n for n in sys.argv[2:] if (shots / f"{n}.png").exists()]
o = Image.new("RGB", (1280, 480 * ((len(names) + 1) // 2)))
for i, n in enumerate(names):
    o.paste(Image.open(shots / f"{n}.png").resize((640, 480)), (i % 2 * 640, i // 2 * 480))
o.save(shots / sys.argv[1])

"""Makes the icon of the program: python icon.py ART, after menus.py (ART is the same)."""

import pathlib
import sys

from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

ART = pathlib.Path(sys.argv[1])
OUT = pathlib.Path(__file__).resolve().parents[2] / "crates" / "dh2-hunt" / "icon.ico"
N = 1024

sheet = Image.open(next((ART / "pics").glob("mounts_big.*"))).convert("RGBA")
w, h = sheet.width // 3, sheet.height // 2
buck = sheet.crop((2 * w, h, 3 * w, 2 * h))
buck = buck.crop(buck.getchannel("A").point(lambda v: 255 if v > 24 else 0).getbbox())
buck = buck.crop((0, 0, buck.width, round(buck.height * 0.63)))
buck = buck.resize((round(buck.width * 0.95 * N / buck.height), round(0.95 * N)), Image.LANCZOS)
buck = ImageEnhance.Brightness(ImageEnhance.Color(buck).enhance(1.15)).enhance(1.25)

back = Image.new("RGBA", (N, N))
glow = Image.new("RGB", (N, N), (40, 60, 34))
ImageDraw.Draw(glow).ellipse((N * 0.12, N * 0.02, N * 0.88, N * 0.8), fill=(232, 158, 62))
glow = glow.filter(ImageFilter.GaussianBlur(N * 0.13))
mask = Image.new("L", (N, N))
ImageDraw.Draw(mask).rounded_rectangle((8, 8, N - 9, N - 9), N * 0.19, fill=255)
back.paste(glow, (0, 0), mask)
over = Image.new("RGBA", (N, N))
over.paste(buck, ((N - buck.width) // 2, round(N * 0.05)))
im = Image.alpha_composite(back, over)
im.putalpha(Image.composite(im.getchannel("A"), Image.new("L", (N, N)), mask))
ImageDraw.Draw(im).rounded_rectangle((8, 8, N - 9, N - 9), N * 0.19, outline=(196, 142, 66, 255), width=26)
sizes = (256, 128, 64, 48, 32, 24, 16)
pictures = [im.resize((s, s), Image.LANCZOS) for s in sizes]
pictures[0].save(OUT, sizes=[(s, s) for s in sizes], append_images=pictures[1:])

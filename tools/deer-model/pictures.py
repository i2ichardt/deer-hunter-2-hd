"""The coats and bumps of the preview's deer, as 1024 x 1024 pictures. See README.md."""
import io, json, os, struct, sys
from PIL import Image

glb, work, out = sys.argv[1:]
os.makedirs(out, exist_ok=True)
data = open(glb, "rb").read()
size = struct.unpack("<I", data[12:16])[0]
j = json.loads(data[20:20 + size])


def inside(texture):
    v = j["bufferViews"][j["images"][j["textures"][texture["index"]]["source"]]["bufferView"]]
    at = 28 + size + v.get("byteOffset", 0)
    return io.BytesIO(data[at:at + v["byteLength"]])


m = j["materials"][0]
pictures = {"brown": inside(m["pbrMetallicRoughness"]["baseColorTexture"]), "normal": inside(m["normalTexture"])}
pictures["normal_doe"] = os.path.join(work, "normal_doe.png")
for f in os.listdir(os.path.join(work, "skins")):
    pictures[f[:-4]] = os.path.join(work, "skins", f)
for name, f in pictures.items():
    Image.open(f).convert("RGB").resize((1024, 1024), Image.LANCZOS).save(os.path.join(out, name + ".png"))
with open(os.path.join(out, "LICENSE.txt"), "w") as f:
    f.write("Deer model: 3D whitetail buck created with Meshy (https://www.meshy.ai), licensed under\n"
            "CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/).\n"
            "Changed: other coats, antlers and movements.\n")
print(sorted(pictures))

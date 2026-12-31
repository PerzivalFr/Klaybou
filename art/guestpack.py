import glob
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
COMPILER = os.path.expandvars(r"%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe")


# Les 256 couleurs de Pillow salissent les corps à moitié transparents.
def reduce(sheet, tools, name):
    raw, done = os.path.join(tools, name + ".raw"), os.path.join(tools, name + ".idx")
    with open(raw, "wb") as f:
        f.write(sheet.tobytes())
    subprocess.check_call([os.path.join(tools, "palette.exe"), raw, done])
    with open(done, "rb") as f:
        data = f.read()
    os.remove(raw)
    os.remove(done)
    small = Image.frombytes("P", sheet.size, data[1024:])
    small.putpalette(data[:1024], "RGBA")
    return small


def pack(job):
    folder, layer, name, out, tools = job
    images = [Image.open(p).convert("RGBA") for p in sorted(glob.glob(os.path.join(folder, name + "_*.png")))]
    w, h = images[0].size
    sheet = Image.new("RGBA", (w * len(images), h))
    for k, image in enumerate(images):
        sheet.paste(image, (k * w, 0))
    sheet = sheet.getchannel("A") if layer.startswith("tint") else reduce(sheet, tools, layer + name)
    sheet.save(os.path.join(out, f"{layer}{name}.png"), optimize=True)


def main():
    frames, out, *trophies = sys.argv[1:]
    os.makedirs(out, exist_ok=True)
    for old in glob.glob(os.path.join(out, "*.png")):
        os.remove(old)
    folders = [(frames, "")] + [(d, os.path.basename(d) + ".") for d in sorted(glob.glob(os.path.join(frames, "*"))) if os.path.isdir(d)]
    for folder in trophies:
        folders += [(os.path.join(folder, inner), layer) for inner, layer in (("", ""), ("tint", "tint."), ("big", "big."), ("tint/big", "tint-big."))]
    with tempfile.TemporaryDirectory() as tools:
        subprocess.check_call([COMPILER, "/nologo", "/optimize", "/out:" + os.path.join(tools, "palette.exe"), os.path.join(HERE, "palette.cs")])
        jobs = [(d, layer, name, out, tools) for d, layer in folders for name in sorted({os.path.basename(p).rsplit("_", 1)[0] for p in glob.glob(os.path.join(d, "*.png"))})]
        with ThreadPoolExecutor(4) as pool:
            list(pool.map(pack, jobs))
    made = glob.glob(os.path.join(out, "*.png"))
    print(len(made), "images", sum(os.path.getsize(p) for p in made) // 1024, "Ko")


main()

import glob
import os
import shutil
import subprocess
import sys

from PIL import Image, ImageChops

frames, layers, out, first, *others = sys.argv[1:]


# Le roux du poil se reconnaît à sa teinte : le blanc, les yeux, le nez et le coussin gardent leur couleur.
def fur(image):
    ramp = lambda x, low, high: max(0, min(255, round(255 * (x - low) / (high - low))))
    hue, full, _ = image.convert("RGB").convert("HSV").split()
    warm = hue.point([min(ramp(h, 5, 10), 255 - ramp(h, 26, 31)) for h in range(256)])
    return ImageChops.multiply(image.getchannel("A"), ImageChops.multiply(warm, full.point([ramp(v, 56, 115) for v in range(256)])))


work = sys.argv[2] + "-pack"
shutil.rmtree(work, ignore_errors=True)
shutil.copytree(layers, work)
os.makedirs(os.path.join(work, "tint"))
for path in glob.glob(os.path.join(frames, first, "*.png")):
    name = os.path.basename(path)
    shutil.copy(path, os.path.join(work, name))
    image = Image.open(path).convert("RGBA")
    mask = image.copy()
    mask.putalpha(fur(image))
    mask.save(os.path.join(work, "tint", name))
for coat in others:
    shutil.copytree(os.path.join(frames, coat), os.path.join(work, coat))
subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "guestpack.py"), work, out], check=True)

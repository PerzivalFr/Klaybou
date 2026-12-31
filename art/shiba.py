import math
import os
import sys
from types import SimpleNamespace

import bpy
from mathutils import Euler, Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest
from claude3d import FLOOR, TAU, arc, ball, blink, box, empty, glow, material, mix, ring, smooth
from blob import merge
from realcat import RealCat, blend, step

COAT = os.environ.get("BREED", "red")
HAIRS = int(os.environ.get("HAIRS", 8))
COATS = {
    "red": dict(back=(0.90, 0.37, 0.10), dark=(0.58, 0.19, 0.045), pale=(1.0, 0.94, 0.83)),
    "black": dict(back=(0.036, 0.032, 0.036), dark=(0.020, 0.018, 0.022), pale=(1.0, 0.92, 0.80), tan=(0.72, 0.30, 0.09)),
    "cream": dict(back=(0.98, 0.79, 0.54), dark=(0.90, 0.62, 0.34), pale=(1.0, 0.95, 0.87)),
    "sesame": dict(back=(0.66, 0.27, 0.085), dark=(0.060, 0.040, 0.034), pale=(1.0, 0.92, 0.80), grizzle=1.7),
}


def paws(side, out, front, wide=0.145):
    return ((wide, 0.205, 0.105), (side * out, front, 0.050))


class Body:
    # Chaque boule suit un os ; la peau entre deux boules suit un peu des deux.
    def __init__(self, name, parts, paint, skin, parent, long, count, comb):
        mesh = merge([b for _, b in parts], 0.011, 7)
        self.rest = [v.co.copy() for v in mesh.vertices]
        frames = []
        for bone, b in parts:
            turn = Euler([math.radians(a) for a in b[2]]) if len(b) > 2 else Euler()
            frames.append((bone, Matrix.LocRotScale(Vector(b[1]), turn, Vector(b[0]) / 2).inverted()))
        self.pull = []
        for spot in self.rest:
            shares = {}
            for bone, inside in frames:
                shares[bone] = shares.get(bone, 0) + max((inside @ spot).length, 0.2) ** -9
            total = sum(shares.values())
            kept = [(bone, w / total) for bone, w in shares.items() if w > 0.004 * total]
            whole = sum(w for _, w in kept)
            self.pull.append([(bone, w / whole) for bone, w in kept])
        self.object = dress(name, mesh, paint, skin, parent)
        self.fur = (long, count, comb)

    def bend(self, moves):
        still = Matrix.Identity(4)
        flat = []
        for spot, pull in zip(self.rest, self.pull):
            moved = Vector((0, 0, 0))
            for bone, w in pull:
                moved += w * (moves.get(bone, still) @ spot)
            flat.extend(moved)
        self.object.data.vertices.foreach_set("co", flat)
        self.object.data.update()


def dress(name, mesh, paint, skin, parent):
    tones = [paint(*v.co) for v in mesh.vertices]
    layer = mesh.color_attributes.new("coat", "BYTE_COLOR", "CORNER")
    for loop, spot in zip(mesh.loops, layer.data):
        spot.color = (*tones[loop.vertex_index], 1)
    mesh.materials.clear()
    mesh.materials.append(skin)
    for p in mesh.polygons:
        p.use_smooth = True
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    o.parent = parent
    return o


def about(pivot, *turns):
    m = Matrix.Identity(4)
    for axis, angle in turns:
        m = m @ Matrix.Rotation(math.radians(angle), 4, axis)
    return Matrix.Translation(pivot) @ m @ Matrix.Translation(-Vector(pivot))


class Shiba:
    neck = ("bell", "bow", "bandana")

    def __init__(self):
        self.tones = COATS[COAT]
        self.skin = RealCat.hairy(None)
        ink = material("ink", (0.010, 0.008, 0.010), 0.10, 0, 1)
        iris = material("iris", (0.13, 0.045, 0.014), 0.08, 0, 1)
        pink = material("pink", (0.92, 0.38, 0.37), 0.5, 0.25)
        inner = material("inner", (0.86, 0.55, 0.44), 0.7, 0.2)
        line = material("line", (0.020, 0.014, 0.014) if COAT != "black" else (0.012, 0.010, 0.012), 0.5)
        shine = glow("shine", (1, 1, 1), 1.5)
        self.root = empty("root", (0, 0, FLOOR))
        self.bodies = {"sit": self.sitting(), "stand": self.standing(), "lie": self.lying()}
        self.rump = empty("rump", (0, 0, 0), self.root)
        self.tail = self.brush()

        self.head = empty("head", (0, 0, 0), self.root)
        skull = [((0.52, 0.48, 0.44), (0, 0.02, 0.035)), ((0.25, 0.30, 0.25), (-0.142, -0.040, -0.070)), ((0.25, 0.30, 0.25), (0.142, -0.040, -0.070)),
                 ((0.240, 0.30, 0.180), (0, -0.215, -0.078)), ((0.178, 0.24, 0.145), (0, -0.300, -0.082)), ((0.130, 0.30, 0.110), (0, -0.215, -0.020)), ((0.170, 0.20, 0.080), (0, -0.215, -0.146))]
        self.skull = dress("skull", merge(skull, 0.0085, 9), self.face, self.skin, self.head)
        self.ears = []
        for side in (-1, 1):
            ear = empty("ear", (side * 0.158, 0.030, 0.190), self.head)
            flap = [((0.180 * max(1 - k / 9, 0) ** 0.75 + 0.022, 0.085 * (1 - k / 12), 0.055), (0, 0.0008 * k, 0.019 * k - 0.02)) for k in [q / 3 for q in range(28)]]
            shell = dress("flap", merge(flap, 0.0075, 5), lambda x, y, z: blend(self.tones["back"], self.tones["dark"], 0.35 * step(0.05, 0.16, z)), self.skin, ear)
            lining = [((0.112 * max(1 - k / 8, 0) ** 0.8 + 0.010, 0.040, 0.040), (0, -0.050 + 0.0018 * k, 0.016 * k + 0.008)) for k in [q / 3 for q in range(22)]]
            mesh = merge(lining, 0.006, 4)
            mesh.materials.clear()
            mesh.materials.append(inner)
            soft = bpy.data.objects.new("lining", mesh)
            bpy.context.collection.objects.link(soft)
            soft.parent = ear
            for p in mesh.polygons:
                p.use_smooth = True
            self.ears.append((ear, side, shell))
        ball((0.082, 0.056, 0.058), (0, -0.426, -0.038), ink, self.head)
        ball((0.024, 0.010, 0.011), (-0.013, -0.451, -0.022), shine, self.head)
        self.lips = [arc([(0, -0.436, -0.066), (side * 0.003, -0.438, -0.100), (side * 0.040, -0.422, -0.120), (side * 0.086, -0.350, -0.104)], 0.0052, line, self.head) for side in (-1, 1)]
        self.mouth = ball((0.10, 0.09, 0.05), (0, -0.375, -0.140), material("mouth", (0.30, 0.035, 0.045), 0.5), self.head)
        self.tongue = ball((0.066, 0.085, 0.018), (0.004, -0.402, -0.140), pink, self.head)
        self.eyes, self.shut, self.smiles = [], [], []
        for side in (-1, 1):
            eye = empty("eye", (side * 0.112, -0.207, 0.040), self.head)
            eye.rotation_euler = (math.radians(-4), math.radians(side * -14), math.radians(side * 24))
            ball((0.086, 0.050, 0.080), (0, 0.004, 0), ink, eye)
            ball((0.068, 0.046, 0.066), (0, -0.004, 0), iris, eye)
            ball((0.042, 0.044, 0.044), (0, -0.009, 0), ink, eye)
            ball((0.022, 0.010, 0.022), (-0.012, -0.030, 0.016), shine, eye)
            ball((0.010, 0.007, 0.010), (0.013, -0.029, -0.012), shine, eye)
            self.eyes.append(eye)
            self.shut.append(arc([(side * 0.070, -0.250, 0.046), (side * 0.095, -0.254, 0.022), (side * 0.130, -0.240, 0.022), (side * 0.158, -0.212, 0.050)], 0.0068, line, self.head))
            self.smiles.append(arc([(side * 0.068, -0.250, 0.024), (side * 0.092, -0.256, 0.068), (side * 0.134, -0.240, 0.068), (side * 0.160, -0.210, 0.026)], 0.0075, line, self.head))

        steel = material("steel", (0.62, 0.65, 0.70), 0.3, 0, 0.5)
        lamp = glow("lamp", (0.65, 0.82, 1.0), 1.4)
        laptop = empty("laptop", (0, -0.50, 0), self.root)
        lid = box((0.52, 0.025, 0.29), (0, -0.13, 0.155), 0.012, steel, laptop)
        logo = ball((0.07, 0.02, 0.07), (0, -0.150, 0.165), lamp, laptop)
        for o in (lid, logo):
            o.rotation_euler = (math.radians(14), 0, 0)
        self.laptop = [lid, logo, box((0.52, 0.27, 0.025), (0, 0.02, 0.020), 0.012, steel, laptop)]
        navy = material("navy", (0.05, 0.10, 0.36), 0.8, 0.05)
        self.cushion = [ball((1.42, 1.14, 0.15), (0, 0, 0.01), navy, self.root), ring(0.62, 0.050, (1.12, 0.90, 1), (0, 0, 0.040), material("trim", (0.09, 0.18, 0.55), 0.8), self.root)]
        self.wide = {o: tuple(o.scale) for o in self.cushion}
        self.toy = ball((0.17, 0.17, 0.17), (0, 0, 0), material("toy", (0.62, 0.85, 0.08), 0.7, 0.1), self.root)
        self.seam = ring(0.079, 0.0055, (1, 1, 1), (0, 0, 0), material("seam", (0.95, 0.96, 0.90), 0.7), self.root)
        self.marks = guest.letters(self.root)
        self.throat = empty("throat", (0, 0, 0), self.root)
        fit = empty("fit", (0, 0.030, 0.004), self.head)
        fit.scale = (1.11, 1.19, 1.19)
        self.worn = RealCat.wardrobe(SimpleNamespace(head=fit, throat=self.throat), line)
        brow = next(o for o in fit.children if o.name.startswith("brow"))
        brow.location = (0, 0.0, 0.196)
        brow.scale = (1.22, 1.14, 1.14)

    def mark(self, x, y, z, pale, dark, tan=0.0):
        c = blend(self.tones["back"], self.tones["dark"], min(dark * self.tones.get("grizzle", 1), 1))
        if "tan" in self.tones:
            c = blend(c, self.tones["tan"], min(max(tan, 4 * pale * (1 - pale)), 1))
        return blend(c, self.tones["pale"], min(pale, 1))

    def face(self, x, y, z):
        a = abs(x)
        muzzle = step(-0.150, -0.210, y) * step(0.0, -0.050, z - 0.03 * step(0.03, 0.08, a))
        cheek = step(0.070, 0.135, a) * step(-0.005, -0.065, z) * step(0.10, 0.0, y)
        chin = step(-0.105, -0.150, z) * step(0.12, 0.02, y)
        brow = math.exp(-(((a - 0.082) / 0.030) ** 2 + ((z - 0.128) / 0.021) ** 2)) * step(-0.05, -0.12, y) * 1.5
        return self.mark(x, y, z, max(muzzle, cheek, chin, min(brow, 1)), 0.45 * step(0.10, 0.22, z) * step(0.16, 0.04, a) + 0.25 * step(-0.10, 0.10, y))

    def sitting(self):
        parts = [("hip", ((0.46, 0.50, 0.44), (0, 0.20, 0.25))), ("chest", ((0.42, 0.44, 0.60), (0, 0.06, 0.40), (-16, 0, 0))), ("chest", ((0.40, 0.36, 0.40), (0, -0.05, 0.50))), ("neck", ((0.30, 0.30, 0.36), (0, -0.03, 0.68)))]
        for side, k in ((-1, "0"), (1, "1")):
            parts += [("hip", ((0.25, 0.40, 0.36), (side * 0.20, 0.14, 0.19))), ("hip", ((0.13, 0.30, 0.095), (side * 0.255, -0.05, 0.048))),
                      ("chest", ((0.170, 0.20, 0.26), (side * 0.128, -0.085, 0.46))), ("arm" + k, ((0.140, 0.155, 0.24), (side * 0.122, -0.125, 0.34))), ("fore" + k, ((0.112, 0.120, 0.27), (side * 0.120, -0.150, 0.185))), ("fore" + k, ((0.130, 0.190, 0.095), (side * 0.121, -0.190, 0.047)))]

        def coat(x, y, z):
            chest = step(0.150, 0.095, abs(x) + 0.10 * max(0, 0.45 - z)) * step(-0.02, -0.12, y) * step(0.16, 0.26, z)
            under = step(0.50, 0.62, z) * step(0.03, -0.06, y)
            feet = step(0.150, 0.085, z) * step(0.20, 0.02, y)
            return self.mark(x, y, z, max(chest, under, feet), 0.5 * step(0.10, 0.28, y) * step(0.25, 0.55, z), step(0.26, 0.16, z) * step(0.18, 0.0, y))
        return Body("sit", parts, coat, self.skin, self.root, 0.022, 15000, -0.55)

    def standing(self):
        parts = [("trunk", ((0.35, 0.66, 0.33), (0, 0.10, 0.54))), ("trunk", ((0.37, 0.42, 0.41), (0, -0.16, 0.53))), ("trunk", ((0.35, 0.36, 0.35), (0, 0.34, 0.54))), ("neck", ((0.29, 0.30, 0.36), (0, -0.28, 0.70), (28, 0, 0)))]
        for side, k in ((-1, "0"), (1, "1")):
            parts += [("trunk", ((0.150, 0.22, 0.28), (side * 0.115, -0.20, 0.44))), ("arm" + k, ((0.118, 0.135, 0.24), (side * 0.118, -0.20, 0.32))), ("fore" + k, ((0.100, 0.105, 0.26), (side * 0.118, -0.20, 0.17))), ("fore" + k, ((0.120, 0.170, 0.090), (side * 0.118, -0.235, 0.045))),
                      ("trunk", ((0.170, 0.28, 0.32), (side * 0.115, 0.33, 0.44))), ("leg" + k, ((0.120, 0.170, 0.26), (side * 0.120, 0.33, 0.32))), ("shin" + k, ((0.092, 0.105, 0.26), (side * 0.120, 0.375, 0.17))), ("shin" + k, ((0.115, 0.165, 0.090), (side * 0.120, 0.340, 0.045)))]

        def coat(x, y, z):
            under = step(0.42, 0.33, z) * step(0.16, 0.08, abs(x)) * step(0.28, 0.32, z)
            bib = step(-0.26, -0.36, y) * step(0.36, 0.46, z)
            feet = step(0.155, 0.090, z)
            return self.mark(x, y, z, max(under, bib, feet), 0.5 * step(0.56, 0.72, z) * step(-0.36, -0.1, y), step(0.26, 0.17, z))
        return Body("stand", parts, coat, self.skin, self.root, 0.022, 15000, -0.35)

    def lying(self):
        parts = [("trunk", ((0.50, 0.66, 0.36), (0, 0.22, 0.22))), ("trunk", ((0.44, 0.42, 0.34), (0, -0.02, 0.22))), ("trunk", ((0.30, 0.30, 0.26), (0, -0.12, 0.24)))]
        for side in (-1, 1):
            parts += [("trunk", ((0.26, 0.42, 0.30), (side * 0.22, 0.32, 0.17))), ("trunk", ((0.13, 0.34, 0.10), (side * 0.29, 0.13, 0.055))), ("trunk", ((0.17, 0.24, 0.20), (side * 0.17, -0.08, 0.14))), ("trunk", ((0.120, 0.36, 0.105), (side * 0.150, -0.26, 0.060))), ("trunk", ((0.135, 0.17, 0.100), (side * 0.150, -0.40, 0.052)))]

        def coat(x, y, z):
            feet = max(step(-0.24, -0.34, y), step(0.10, 0.07, z) * step(0.22, 0.28, abs(x)) * step(0.10, 0.0, y))
            bib = step(-0.12, -0.20, y) * step(0.12, 0.17, z)
            return self.mark(x, y, z, max(feet, bib), 0.5 * step(0.26, 0.40, z), step(-0.10, -0.22, y))
        return Body("lie", parts, coat, self.skin, self.root, 0.022, 15000, -0.10)

    def brush(self):
        spine = [(0.0, 0.0, 0.0), (0.03, 0.14, 0.07), (0.05, 0.20, 0.21), (0.07, 0.15, 0.35), (0.09, 0.03, 0.40), (0.11, -0.07, 0.34), (0.12, -0.08, 0.24), (0.12, -0.02, 0.20)]
        wides = (0.110, 0.140, 0.165, 0.172, 0.160, 0.138, 0.105, 0.060)
        knots, balls = [Vector((*p, w)) for p, w in zip(spine, wides)], []
        for i in range(len(knots) - 1):
            a, b, c, d = knots[max(i - 1, 0)], knots[i], knots[i + 1], knots[min(i + 2, len(knots) - 1)]
            for k in range(8):
                f = k / 8
                p = 0.5 * ((2 * b) + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3)
                balls.append(((p[3],) * 3, tuple(p[:3])))
        middle = Vector((0.0, 0.05, 0.25))

        def coat(x, y, z):
            far = math.hypot(y - middle.y, z - middle.z)
            return self.mark(x, y, z, step(0.150, 0.095, far) * step(0.02, 0.10, z), 0.35 * step(0.19, 0.24, far))
        return dress("tail", merge(balls, 0.010, 6), coat, self.skin, self.rump)

    def grow(self):
        def sparse(co):
            sight = math.hypot(abs(co.x) - 0.112, co.z - 0.040) / 0.060 if co.y < -0.10 else 1
            nose = math.hypot(co.x, co.z + 0.050) / 0.066 if co.y < -0.34 else 1
            return max(0.03, (0.42 + 0.58 * step(-0.22, 0.02, co.y)) * step(0.70, 1.0, min(sight, 1)) * step(0.55, 1.0, min(nose, 1)))
        def low(co):
            return 0.38 + 0.62 * step(0.10, 0.32, co.z)
        for body in self.bodies.values():
            long, count, down = body.fur
            self.hair(body.object, long, count, (0, 0.10, down), low)
        self.hair(self.tail, 0.040, 7000, (0.05, 0.25, 0.10))
        self.hair(self.skull, 0.019, 15000, (0, 0.55, -0.12), sparse)
        for ear, side, shell in self.ears:
            self.hair(shell, 0.0085, 2600, (0, 0.10, 0.35))

    def hair(self, o, long, count, comb, shorter=None):
        mod = RealCat.grow(None, o, long, count, tuple(c * 0.012 for c in comb), shorter)
        s = mod.particle_system.settings
        s.normal_factor = 0.0075
        s.brownian_factor = 0.003
        s.rendered_child_count = HAIRS
        s.radius_scale = 0.0032 * math.sqrt(20 / HAIRS)
        s.clump_factor = 0.18

    def pose_for(self, name, i):
        n = guest.LENGTHS[name]
        t = i / n
        wave = lambda k, late=0.0: math.sin(TAU * k * t + late)
        pose = dict(wag=6 * wave(1), eyes=max(blink(i, n // 2), 0.05), tilt=(1.5 * wave(1), 3, 0))
        if name == "work":
            pose.update(front=[(30 + 9 * max(b, 0), 0, 26 - 16 * max(b, 0)) for b in (wave(4), wave(4, math.pi))], tilt=(13 + 1.5 * wave(2), 0, 3 * wave(1)), laptop=True, wag=11 * wave(2))
        elif name in ("wave", "raise"):
            high = 1 if name == "wave" else guest.spring(t, 5, 7)
            beat = wave(2) if name == "wave" else 0
            pose.update(front=[(152 * high, 60 * high + 18 * beat, 8 * high + 20 * beat), (0, 0, 0)], tilt=(-1, (9 + 2 * wave(1)) * high, 0), wag=20 * wave(4) * high, tongue=0.8 * high, lean=2.5 * high)
        elif name == "talk":
            pose.update(tilt=(-4 + 3 * wave(2), 7 * wave(1), 8 * wave(1, 1)), bark=max(0, wave(5)) ** 0.7, twitch=wave(2), wag=14 * wave(2))
        elif name == "happy":
            k = min(max((i - 5) / 15, 0), 1)
            up = math.sin(math.pi * k)
            crouch = math.sin(math.pi * min(i / 6, 1)) + 0.7 * math.sin(math.pi * min(max((i - 20) / 9, 0), 1))
            pose.update(front=[(70 * up, 18 * up, 40 * up)] * 2, lift=0.13 * up, squash=1 - 0.10 * crouch + 0.05 * up, tilt=(-8 * up, 5 * wave(2), 0), smile=2 < i < 27, tongue=1, wag=26 * wave(5))
        elif name == "dance":
            beat = [max(wave(4), 0), max(wave(4, math.pi), 0)]
            pose.update(front=[(34 * b, 6 * b, 30 * b) for b in beat], tilt=(5 * abs(wave(2)), 13 * wave(2), 9 * wave(2)), sway=0.040 * wave(2), squash=0.97 + 0.03 * abs(wave(2)), smile=True, tongue=1, wag=24 * wave(6))
        elif name == "sleep":
            pose = dict(stance="lie", eyes=0, breath=0.5 - 0.5 * math.cos(TAU * t), snore=2 * t % 1)
        elif name == "wake":
            if i < 11:
                yawn = math.sin(math.pi * min(max((i - 3) / 7, 0), 1))
                pose = dict(stance="lie", eyes=0, awake=smooth(i / 6), bark=yawn, wag=6 * smooth((i - 7) / 4) * wave(6), tongue=0.9 * yawn)
            else:
                k = (i - 10) / 13
                up = smooth(k / 0.62)
                pose.update(risen=up, squash=1 - 0.05 * math.sin(math.pi * min(max((k - 0.58) / 0.42, 0), 1)), eyes=smooth((k - 0.15) / 0.3), wag=16 * wave(6) * (1 - smooth(k)) + 6 * wave(1), tilt=(1.5 * wave(1) - 6 * (1 - up), 3 * up, 0))
        elif name == "walk":
            def leg(late):
                p = (t + late) % 1
                along, up = (1 - 4 * p, 0) if p < 0.5 else (-1 + 2 * smooth(2 * p - 1), math.sin(math.pi * (2 * p - 1)))
                return (24 * along + 10 * up, 34 * up)
            pose = dict(stance="stand", front=[leg(0.0), leg(0.5)], hind=[leg(0.5), leg(0.0)], lift=0.014 * abs(wave(1)), tilt=(2 * wave(2), 0, 0), wag=9 * wave(2), eyes=max(blink(i, 16), 0.05), tongue=0.8, twitch=0.3 * wave(2))
        elif name == "play":
            hop = 3 * t
            fall, away = min(hop / 0.5, 1), max((hop - 2.5) / 0.5, 0)
            within = (hop - 0.5) % 1
            z = 1.62 * (1 - fall * fall) if fall < 1 else 1.62 * (1 - (1 - away) ** 2) if away else 0.55 * 4 * within * (1 - within)
            hit = math.exp(-(min(abs(hop - k) for k in (0.5, 1.5, 2.5)) / 0.11) ** 2)
            sight = min(z, 1.0)
            pose.update(toy=0.085 + z, front=[(0, 0, 0), (58 * hit, 26 * hit, 14 * hit)], tilt=(10 - 26 * sight, 3 + 4 * sight, 13), wag=22 * wave(9), tongue=0.8, eyes=1, twitch=wave(3))
        return pose

    HEADS = {"sit": ((0, -0.085, 0.900), (0, -0.045, 0.705), 14), "stand": ((0, -0.42, 0.930), (0, -0.315, 0.735), 34), "lie": ((0, -0.30, 0.270), (0, -0.165, 0.250), 62)}
    TAILS = {"sit": ((0.06, 0.40, 0.20), (0, 0, -34), 1.0), "stand": ((0, 0.44, 0.60), (26, 0, 0), 0.95), "lie": ((0.10, 0.48, 0.17), (0, 0, -40), 0.95)}
    YAWS = {"sit": -14, "stand": 62, "lie": -30}

    def pose(self, stance="sit", tilt=(0, 0, 0), front=((0, 0, 0), (0, 0, 0)), hind=((0, 0), (0, 0)), wag=0.0, eyes=1.0, smile=False, bark=0.0, tongue=0.0, breath=0.0, awake=0.0, snore=None, laptop=False, lift=0.0, squash=1.0, sway=0.0, lean=0.0, twitch=0.0, toy=None, risen=1.0):
        size, bed = 1.0, stance == "lie"
        wide = 1 / math.sqrt(squash)
        self.root.scale = (size * wide, size * wide, size * squash)
        self.root.rotation_euler = (0, math.radians(lean), math.radians(mix(self.YAWS["lie"], self.YAWS[stance], risen)))
        self.root.location = (sway * 0.5 - (0.05 if stance == "stand" else 0) + 0.02 * bed, 0.15 * bed + 0.15 * (1 - risen), FLOOR + lift + 0.045 * max(bed, 1 - risen))
        for name, body in self.bodies.items():
            body.object.hide_render = name != stance
        moves = {}
        if stance == "sit":
            shift = Matrix.Translation((sway * 0.8, 0, 0))
            moves = {"chest": shift, "neck": Matrix.Translation((sway * 1.3, 0, 0))}
            for k, side in ((0, -1), (1, 1)):
                up, out, bent = front[k]
                shoulder, elbow = (side * 0.125, -0.085, 0.47), (side * 0.121, -0.125, 0.285)
                arm = shift @ about(shoulder, ("Y", side * out), ("X", -up))
                moves["arm" + str(k)] = arm
                moves["fore" + str(k)] = arm @ about(elbow, ("X", -bent))
        elif stance == "stand":
            for k, side in ((0, -1), (1, 1)):
                swing, bent = front[k][:2]
                arm = about((side * 0.118, -0.20, 0.44), ("X", -swing))
                moves["arm" + str(k)], moves["fore" + str(k)] = arm, arm @ about((side * 0.118, -0.20, 0.26), ("X", bent))
                swing, bent = hind[k][:2]
                leg = about((side * 0.120, 0.33, 0.44), ("X", -swing))
                moves["leg" + str(k)], moves["shin" + str(k)] = leg, leg @ about((side * 0.120, 0.33, 0.25), ("X", bent * 0.9))
        else:
            swell = 1 + 0.05 * breath
            moves["trunk"] = Matrix.Diagonal((1 + 0.03 * breath, 1, swell, 1))
        self.bodies[stance].bend(moves)
        # En se relevant, le corps assis sort tassé de la position couchée.
        self.bodies[stance].object.scale = (mix(1.12, 1, risen), mix(1.18, 1, risen), mix(0.50, 1, risen))

        spot, collar, slope = self.HEADS[stance]
        if risen < 1:
            low = self.HEADS["lie"]
            spot, collar, slope = tuple(mix(a, b, risen) for a, b in zip((low[0][0], low[0][1] + 0.05, low[0][2] + 0.17), spot)), tuple(mix(a, b, risen) for a, b in zip(low[1], collar)), mix(low[2], slope, risen)
        rise = 0.012 * breath + 0.17 * awake * bed
        self.head.location = (spot[0] + sway * 1.7, spot[1] + 0.05 * awake * bed, spot[2] + rise)
        self.head.rotation_euler = Euler([math.radians(a) for a in ((9 - 13 * awake if bed else 0) + tilt[0], tilt[1] + (5 * (1 - awake) if bed else 0), tilt[2] - (42 if stance == "stand" else 0))])
        self.head.scale = (1.16,) * 3
        self.throat.location = (collar[0] + sway * 1.3, collar[1], collar[2] + 0.4 * rise)
        self.throat.rotation_euler = (math.radians(slope), 0, 0)
        self.throat.scale = (0.90,) * 3
        base, turned, long = self.TAILS[stance]
        if risen < 1:
            base = tuple(mix(a, b, risen) for a, b in zip(self.TAILS["lie"][0], base))
        self.rump.location = base
        self.rump.rotation_euler = (math.radians(turned[0]), math.radians(wag * 0.5), math.radians(turned[2] + wag))
        self.rump.scale = (long,) * 3
        for ear, side, shell in self.ears:
            back = 18 * bed * (1 - awake) + 16 * smile
            ear.rotation_euler = (math.radians(10 - back + 5 * twitch), math.radians(side * (13 + 0.35 * back)), math.radians(side * 16))
        closed = eyes <= 0.03 or smile
        for eye in self.eyes:
            eye.scale = (1, 1, 0.001 if closed else max(eyes, 0.15))
            for o in eye.children:
                o.hide_render = closed
        for o in self.shut:
            o.hide_render = not closed or smile
        for o in self.smiles:
            o.hide_render = not smile
        self.mouth.hide_render = bark < 0.08 and tongue < 0.1
        self.mouth.scale = (0.095, 0.10, 0.030 + 0.085 * bark)
        self.mouth.location.z = -0.136 - 0.020 * bark
        self.tongue.hide_render = tongue < 0.1
        self.tongue.location = (0.004, -0.372 - 0.032 * tongue, -0.138 - 0.028 * bark)
        self.tongue.rotation_euler = (math.radians(38), 0, 0)
        for o in self.laptop:
            o.hide_render = not laptop
        for o in self.cushion:
            o.hide_render = not bed and risen > 0.55
            o.scale = tuple(a * (1 if bed else max(1 - 1.8 * risen, 0.01)) for a in self.wide[o])
            o.location.y = -0.05
        for o in (self.toy, self.seam):
            o.hide_render = toy is None
            o.location = (0.44, -0.34, toy or 0)
            o.rotation_euler = (math.radians(70), math.radians(40 + 300 * (toy or 0)), 0)
        guest.drift(self.marks, snore, (-0.06, -0.30, 0.58))
        if not getattr(self, "grown", False):
            self.grown = True
            self.grow()


if __name__ == "__main__":
    guest.main(Shiba, ())

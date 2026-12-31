import math

import bpy

from claude3d import TAU, arc, ball, box, cone, empty, finish, glow, material, ring

HELD = ("wand", "sword", "fish", "spoon", "mug", "wrench")


def tapered(points, sizes, mat, parent):
    o = arc(points, 1.0, mat, parent)
    for p, size in zip(o.data.splines[0].points, sizes):
        p.radius = size
    return o


def bent(o, by):
    for v in o.data.vertices:
        v.co.z += by * v.co.x * v.co.x
    return o


# Chaque pièce se dessine à taille 1, posée sur un repère que la mascotte place et met à son échelle.
class Wardrobe:
    def __init__(self, top, neck, hand, back, face):
        self.top, self.neck, self.hand, self.back, self.face = top, neck, hand, back, face
        self.red = material("w-red", (0.72, 0.03, 0.05), 0.5, 0, 0.2)
        self.white = material("w-white", (0.92, 0.91, 0.88), 0.7, 0.1)
        self.black = material("w-black", (0.025, 0.022, 0.03), 0.4, 0, 0.3)
        self.glass = material("w-glass", (0.012, 0.012, 0.020), 0.08, 0, 1.0)
        self.gold = material("w-gold", (1.0, 0.60, 0.10), 0.22, 0, 0.6)
        self.brown = material("w-brown", (0.34, 0.15, 0.055), 0.65, 0.05)
        self.wood = material("w-wood", (0.50, 0.27, 0.11), 0.6)
        self.steel = material("w-steel", (0.66, 0.70, 0.76), 0.22, 0, 0.6)
        self.blue = material("w-blue", (0.05, 0.20, 0.72), 0.5, 0, 0.2)
        self.plum = material("w-plum", (0.17, 0.05, 0.42), 0.55, 0.05, 0.1)
        self.star = glow("w-star", (1.0, 0.80, 0.25), 1.1)
        self.fire = glow("w-fire", (1.0, 0.42, 0.06), 1.8)

    def make(self, *names):
        return {name: getattr(self, name)() for name in names}

    def wizard(self):
        t = self.top
        tip = cone(0.33, 0.03, 0.62, (0.20, 0, 1.52), self.plum, t)
        tip.rotation_euler = (0, math.radians(20), 0)
        return [ball((3.3, 2.9, 0.30), (0, 0, 0.02), self.plum, t), cone(0.94, 0.63, 0.70, (0, 0, 0.36), self.plum, t), cone(0.63, 0.32, 0.66, (0.05, 0, 1.00), self.plum, t), tip, ring(0.93, 0.11, (1, 1, 1), (0, 0, 0.14), self.gold, t), ball((0.32, 0.14, 0.32), (-0.24, -0.80, 0.62), self.star, t)]

    def crown(self):
        made = [ring(0.80, 0.13, (1, 1, 1), (0, 0, 0.14), self.gold, self.top)]
        for k in range(7):
            a = TAU * k / 7 - math.pi / 2
            x, y = 0.80 * math.cos(a), 0.80 * math.sin(a)
            made += [cone(0.25, 0.03, 0.60, (x, y, 0.44), self.gold, self.top), ball((0.18, 0.18, 0.18), (x, y, 0.76), self.red, self.top)]
        return made

    def chef(self):
        t = self.top
        made = [cone(0.80, 0.84, 0.72, (0, 0, 0.34), self.white, t), ball((1.7, 1.7, 1.1), (0, 0, 0.98), self.white, t)]
        for k in range(8):
            a = TAU * k / 8
            made.append(ball((0.86, 0.86, 0.80), (0.66 * math.cos(a), 0.66 * math.sin(a), 0.88), self.white, t))
        return made

    def pirate(self):
        t = self.top
        front = ball((2.9, 0.30, 1.50), (0, -0.62, 0.48), self.black, t)
        front.rotation_euler = (math.radians(-10), 0, 0)
        made = [bent(ball((3.0, 2.2, 0.28), (0, 0, 0.02), self.black, t), 0.5), ball((1.9, 1.7, 1.5), (0, 0.05, 0.25), self.black, t), front]
        made.append(arc([(-1.42, -0.70, 0.42), (-0.95, -0.76, 1.10), (0, -0.78, 1.38), (0.95, -0.76, 1.10), (1.42, -0.70, 0.42)], 0.055, self.gold, t))
        made += [ball((0.52, 0.18, 0.48), (0, -0.84, 0.62), self.white, t), ball((0.30, 0.16, 0.24), (0, -0.85, 0.40), self.white, t)]
        made += [ball((0.13, 0.08, 0.15), (x, -0.945, 0.62), self.black, t) for x in (-0.11, 0.11)]
        return made

    def santa(self):
        t = self.top
        made = [ring(0.92, 0.22, (1, 1, 1), (0, 0, 0.12), self.white, t)]
        made.append(tapered([(0, 0, 0.0), (0, 0, 0.45), (0.08, 0, 0.95), (0.55, 0, 1.25), (1.05, -0.05, 0.95), (1.25, -0.08, 0.55)], (0.92, 0.88, 0.66, 0.42, 0.22, 0.10), self.red, t))
        made.append(ball((0.50, 0.50, 0.50), (1.27, -0.10, 0.42), self.white, t))
        return made

    def cowboy(self):
        t = self.top
        return [bent(ball((3.7, 2.7, 0.22), (0, 0, 0.02), self.brown, t), 0.75), ball((1.75, 1.6, 1.9), (0, 0, 0.32), self.brown, t), ring(0.86, 0.09, (1.0, 0.93, 1), (0, 0, 0.26), self.black, t), ball((0.26, 0.12, 0.26), (0, -0.86, 0.28), self.gold, t)]

    def cap(self):
        t = self.top
        peak = ball((1.75, 1.7, 0.16), (0, -0.98, 0.14), self.red, t)
        peak.rotation_euler = (math.radians(8), 0, 0)
        return [ball((2.15, 2.15, 1.60), (0, 0, 0.10), self.blue, t), peak, ball((0.22, 0.22, 0.14), (0, 0, 0.90), self.red, t), ball((0.62, 0.16, 0.50), (0, -0.98, 0.50), self.white, t)]

    def temples(self, mat, thick):
        f = self.face
        made = []
        for side in (-1, 1):
            x = f["x"] + f["r"] * 0.9
            made.append(arc([(side * x, f["y"] + 0.03, f["z"] + 0.04), (side * (x + (f["w"] - x) * 0.7), f["y"] + 0.13, f["z"] + 0.05), (side * f["w"], f["y"] * 0.45, f["z"] + 0.05), (side * f["w"], 0, f["z"] + 0.05)], thick, mat, f["head"]))
        return made

    def shades(self):
        f = self.face
        made = self.temples(self.black, 0.016)
        for side in (-1, 1):
            lens = ball((f["r"] * 2.35, 0.055, f["r"] * 1.75), (side * f["x"], f["y"] - 0.030, f["z"]), self.glass, f["head"])
            lens.rotation_euler = (0, 0, math.radians(side * 12))
            made.append(lens)
            gleam = ball((f["r"] * 0.55, 0.02, f["r"] * 0.26), (side * f["x"] - f["r"] * 0.45, f["y"] - 0.062, f["z"] + f["r"] * 0.35), self.white, f["head"])
            gleam.rotation_euler = (0, math.radians(-24), 0)
            made.append(gleam)
        made.append(arc([(-0.08, f["y"] - 0.045, f["z"] + 0.045), (-0.03, f["y"] - 0.055, f["z"] + 0.06), (0.03, f["y"] - 0.055, f["z"] + 0.06), (0.08, f["y"] - 0.045, f["z"] + 0.045)], 0.018, self.black, f["head"]))
        return made

    def patch(self):
        f = self.face
        cover = ball((f["r"] * 1.95, 0.06, f["r"] * 1.95), (f["x"], f["y"] - 0.018, f["z"]), self.black, f["head"])
        cover.rotation_euler = (0, 0, math.radians(14))
        strap = ring(1, 0.028, (f["w"] * 1.005, abs(f["y"]) * 0.985, 0.8), (0, 0, f["z"] + 0.105), self.black, f["head"])
        strap.rotation_euler = (0, math.radians(22), 0)
        return [cover, strap]

    def moustache(self):
        f = self.face
        y, z = f["mouth"]
        return [tapered([(side * 0.006, y, z + 0.012), (side * 0.075, y - 0.012, z - 0.022), (side * 0.155, y + 0.012, z - 0.012), (side * 0.215, y + 0.045, z + 0.060)], (0.026, 0.044, 0.030, 0.004), self.brown, f["head"]) for side in (-1, 1)]

    def chain(self):
        made = []
        for k in range(26):
            a = TAU * k / 26
            made.append(ball((0.20, 0.20, 0.20), (1.12 * math.sin(a), -1.10 * math.cos(a), -0.62 * max(math.cos(a), -0.2) ** 1 if math.cos(a) > 0 else 0), self.gold, self.neck))
        medal = cone(0.36, 0.36, 0.14, (0, -1.22, -1.0), self.gold, self.neck)
        medal.rotation_euler = (math.radians(90), 0, 0)
        return [*made, medal, ball((0.36, 0.12, 0.36), (0, -1.31, -1.0), self.star, self.neck)]

    def scarf(self):
        n = self.neck
        made = [ring(1.02, 0.30, (1.05, 1.02, 0.9), (0, 0, 0), self.red, n), ball((0.62, 0.52, 0.56), (0.52, -1.02, -0.08), self.red, n)]
        for x, long, tilt in ((0.42, 1.15, 6), (0.78, 0.90, -10)):
            tail = box((0.46, 0.18, long), (x, -1.22, -0.35 - long / 2), 0.08, self.red, n)
            tail.rotation_euler = (math.radians(-6), math.radians(tilt), 0)
            hem = box((0.47, 0.19, 0.14), (0, 0, -long / 2 + 0.16), 0.05, self.white, tail)
            made += [tail, hem]
        return made

    def cape(self):
        n = self.neck
        rows, across = 16, 40
        verts, faces = [], []
        for r in range(rows):
            v = r / (rows - 1)
            for c in range(across):
                a = math.radians(-128 + 256 * c / (across - 1))
                far = 1.12 + 1.15 * v ** 0.8 + 0.10 * v * math.sin(a * 9)
                verts.append((far * math.sin(a), far * math.cos(a) * 0.82 + 0.12, 0.10 - 2.15 * v))
        for r in range(rows - 1):
            for c in range(across - 1):
                i = r * across + c
                faces.append((i, i + 1, i + across + 1, i + across))
        mesh = bpy.data.meshes.new("cape")
        mesh.from_pydata(verts, [], faces)
        o = bpy.data.objects.new("cape", mesh)
        bpy.context.collection.objects.link(o)
        o.modifiers.new("thick", "SOLIDIFY").thickness = 0.08
        return [finish(o, self.red, n), ring(1.05, 0.15, (1.03, 1.0, 1), (0, 0, 0.02), self.red, n), ball((0.34, 0.24, 0.34), (0, -1.12, -0.03), self.gold, n)]

    def wings(self):
        made = []
        for side in (-1, 1):
            for k, (angle, long) in enumerate(((72, 1.9), (50, 1.85), (28, 1.55), (6, 1.15))):
                a = math.radians(angle)
                feather = ball((long, 0.24, 0.52), (side * (0.35 + long * 0.42 * math.cos(a)), 0.05 * k, 0.15 + long * 0.42 * math.sin(a) - 0.12 * k), self.white, self.back)
                feather.rotation_euler = (0, -side * a, 0)
                made.append(feather)
        return made

    def jetpack(self):
        made = []
        for side in (-1, 1):
            x = side * 1.0
            made += [cone(0.42, 0.42, 1.10, (x, 0, 0.1), self.steel, self.back), ball((0.84, 0.84, 0.80), (x, 0, 0.65), self.red, self.back), cone(0.44, 0.28, 0.30, (x, 0, -0.58), self.black, self.back), ball((0.44, 0.44, 0.95), (x, 0, -1.00), self.fire, self.back)]
        return made

    def wand(self):
        h = self.hand
        made = [arc([(0, -0.2, -0.5), (0, -0.2, 0.3), (0, -0.2, 1.0), (0, -0.2, 1.7)], 0.075, self.wood, h), ball((0.34, 0.34, 0.34), (0, -0.2, 1.80), self.star, h)]
        for k in range(5):
            a = TAU * k / 5 + math.pi / 2
            spike = cone(0.16, 0.01, 0.40, (0.27 * math.cos(a), -0.2, 1.80 + 0.27 * math.sin(a)), self.star, h)
            spike.rotation_euler = (0, math.pi / 2 - a, 0)
            made.append(spike)
        return made

    def sword(self):
        h = self.hand
        blade = box((0.34, 0.09, 1.75), (0, -0.2, 1.25), 0.03, self.steel, h)
        tip = cone(0.17, 0.005, 0.30, (0, -0.2, 2.27), self.steel, h)
        tip.scale = (1, 0.27, 1)
        return [blade, tip, box((0.98, 0.20, 0.17), (0, -0.2, 0.33), 0.06, self.gold, h), arc([(0, -0.2, -0.5), (0, -0.2, -0.2), (0, -0.2, 0.1), (0, -0.2, 0.3)], 0.10, self.brown, h), ball((0.28, 0.28, 0.28), (0, -0.2, -0.55), self.gold, h)]

    def fish(self):
        h = self.hand
        tail = cone(0.38, 0.05, 0.48, (0, -0.25, -0.30), self.blue, h)
        tail.scale = (1, 0.28, 1)
        fin = cone(0.24, 0.03, 0.40, (0.36, -0.25, 0.85), self.blue, h)
        fin.scale = (1, 0.3, 1)
        fin.rotation_euler = (0, math.radians(60), 0)
        return [ball((0.76, 0.40, 1.55), (0, -0.25, 0.75), self.steel, h), tail, fin, ball((0.17, 0.10, 0.17), (-0.10, -0.43, 1.18), self.white, h), ball((0.09, 0.06, 0.09), (-0.10, -0.485, 1.18), self.black, h)]

    def spoon(self):
        h = self.hand
        return [arc([(0, -0.2, -0.5), (0, -0.2, 0.2), (0, -0.2, 0.9), (0, -0.2, 1.4)], 0.085, self.wood, h), ball((0.62, 0.24, 0.80), (0, -0.2, 1.70), self.wood, h), ball((0.44, 0.10, 0.58), (0, -0.30, 1.70), self.brown, h)]

    def mug(self):
        h = self.hand
        handle = ring(0.25, 0.07, (1, 1, 1), (0.46, -0.45, 0.35), self.white, h)
        handle.rotation_euler = (math.radians(90), 0, 0)
        return [cone(0.42, 0.45, 0.85, (0, -0.45, 0.35), self.white, h), ball((0.80, 0.80, 0.10), (0, -0.45, 0.77), self.brown, h), handle, ball((0.34, 0.10, 0.32), (0, -0.87, 0.35), self.red, h)]

    def wrench(self):
        h = self.hand
        made = [box((0.26, 0.13, 1.55), (0, -0.2, 0.60), 0.05, self.steel, h), ball((0.76, 0.18, 0.60), (0, -0.2, 1.42), self.steel, h)]
        for side in (-1, 1):
            jaw = box((0.20, 0.17, 0.52), (side * 0.24, -0.2, 1.78), 0.05, self.steel, h)
            jaw.rotation_euler = (0, math.radians(side * -8), 0)
            made.append(jaw)
        return made

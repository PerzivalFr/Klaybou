import math
import os
import random
import sys
from types import SimpleNamespace

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from claude3d import FLOOR, TAU, arc, ball, box, cone, empty, glow, light, material, ring, setup
from guest import flatten

LENS = 85 * 0.60
F = FLOOR


def turned(o, x=0, y=0, z=0):
    o.rotation_euler = [math.radians(a) for a in (x, y, z)]
    return o


def metal(name, color, rough=0.25):
    m = material(name, color, rough, 0, 1)
    m.node_tree.nodes["Principled BSDF"].inputs["Metallic"].default_value = 0.6
    return m


def star(x, y, z, size, mat):
    for turn in (0, 90):
        turned(ball((0.030 * size, 0.030 * size, 0.24 * size), (x, y, z), mat, None), 0, turn, -16)


def room():
    slab, wall, trim = material("slab", (0.16, 0.10, 0.28), 0.6), material("wall", (0.085, 0.070, 0.19), 0.8), material("trim", (0.30, 0.20, 0.52), 0.6)
    dark, black, pale = material("dark", (0.030, 0.030, 0.045), 0.35, 0, 0.5), material("black", (0.010, 0.010, 0.014), 0.2, 0, 0.8), material("pale", (0.86, 0.85, 0.82), 0.5)
    wood = material("wood", (0.42, 0.20, 0.09), 0.5, 0, 0.3)
    pink, cyan = glow("pink", (1.0, 0.08, 0.55), 2.2), glow("cyan", (0.05, 0.62, 1.0), 2.0)
    red, leaf, gold, blue = material("red", (0.80, 0.05, 0.08), 0.5), material("leaf", (0.07, 0.40, 0.10), 0.5, 0.1), metal("gold", (1.0, 0.56, 0.06)), material("blue", (0.05, 0.25, 0.85), 0.5)
    box((2.36, 1.86, 0.14), (0, 0.10, F - 0.07), 0.05, slab, None)
    box((2.36, 0.09, 1.62), (0, 1.00, F + 0.78), 0.03, wall, None)
    box((0.09, 1.86, 1.62), (1.16, 0.10, F + 0.78), 0.03, wall, None)
    box((2.36, 0.05, 0.07), (0, 0.945, F + 0.035), 0.01, trim, None)
    box((0.05, 1.80, 0.07), (1.105, 0.10, F + 0.035), 0.01, trim, None)
    box((2.20, 0.03, 0.035), (-0.02, 0.945, F + 1.53), 0.01, pink, None)
    box((0.03, 1.70, 0.035), (1.105, 0.12, F + 1.53), 0.01, cyan, None)
    rug = cone(0.66, 0.66, 0.024, (0, -0.10, F + 0.012), material("rug", (0.36, 0.10, 0.52), 0.95), None)
    ring(0.60, 0.016, (1, 1, 0.8), (0, -0.10, F + 0.026), material("rug2", (0.95, 0.45, 0.80), 0.9), None)
    box((1.02, 0.42, 0.05), (-0.60, 0.70, F + 0.52), 0.015, wood, None)
    for x in (-1.06, -0.14):
        box((0.05, 0.36, 0.50), (x, 0.70, F + 0.25), 0.012, dark, None)
    for x, turn, tone in ((-0.84, 12, cyan), (-0.38, -8, pink)):
        screen = turned(empty("screen", (x, 0.76, F + 0.80)), 0, 0, turn)
        box((0.43, 0.035, 0.27), (0, 0, 0), 0.014, black, screen)
        box((0.40, 0.012, 0.24), (0, -0.018, 0), 0.006, tone, screen)
        box((0.05, 0.03, 0.14), (0, 0.015, -0.19), 0.008, dark, screen)
        box((0.18, 0.11, 0.018), (0, 0, -0.245), 0.006, dark, screen)
        for k in range(3):
            box((0.10 + 0.05 * k, 0.006, 0.022), (-0.10 + 0.025 * k, -0.026, 0.06 - 0.055 * k), 0.003, pale, screen)
    box((0.34, 0.12, 0.022), (-0.62, 0.56, F + 0.556), 0.008, dark, None)
    for k in range(14):
        box((0.018, 0.018, 0.012), (-0.755 + 0.045 * (k % 7), 0.585 - 0.045 * (k // 7), F + 0.572), 0.003, (cyan, pink, pale)[k % 3], None)
    tower = empty("tower", (0.06, 0.74, F + 0.24))
    box((0.20, 0.38, 0.46), (0, 0, 0), 0.02, black, tower)
    for z, tone in ((0.11, pink), (-0.06, cyan)):
        turned(ring(0.062, 0.012, (1, 1, 1), (0, -0.195, z), tone, tower), 90)
    for z in (0.98, 1.26):
        box((0.66, 0.16, 0.035), (0.68, 0.88, F + z), 0.008, wood, None)
    for k, (w, h, tone) in enumerate(((0.05, 0.19, red), (0.04, 0.16, blue), (0.055, 0.20, pale), (0.04, 0.17, gold), (0.05, 0.18, leaf))):
        box((w, 0.12, h), (0.42 + 0.056 * k, 0.87, F + 1.00 + h / 2), 0.006, tone, None)
    cone(0.022, 0.060, 0.10, (0.88, 0.87, F + 1.12), gold, None)
    cone(0.050, 0.030, 0.045, (0.88, 0.87, F + 1.02), gold, None)
    for side in (-1, 1):
        turned(ring(0.030, 0.008, (1, 1, 1), (0.88 + side * 0.062, 0.87, F + 1.13), gold, None), 90)
    cone(0.055, 0.070, 0.10, (0.50, 0.87, F + 1.33), pale, None)
    for k in range(7):
        a = TAU * k / 7
        turned(ball((0.05, 0.022, 0.19), (0.50 + 0.045 * math.cos(a), 0.87 + 0.03 * math.sin(a), F + 1.44), leaf, None), 0, 28 * math.cos(a))
    box((0.10, 0.10, 0.10), (0.74, 0.87, F + 1.33), 0.008, cyan, None)
    box((0.10, 0.10, 0.10), (0.90, 0.87, F + 1.33), 0.008, pink, None)
    poster = empty("poster", (-0.02, 0.945, F + 1.22))
    box((0.34, 0.012, 0.42), (0, 0, 0), 0.006, pale, poster)
    box((0.30, 0.014, 0.38), (0, -0.004, 0), 0.004, material("night", (0.03, 0.03, 0.16), 0.6), poster)
    ball((0.16, 0.02, 0.16), (0, -0.010, 0.02), glow("moon", (1.0, 0.75, 0.25), 1.0), poster)
    turned(ring(0.115, 0.008, (1, 1, 1), (0, -0.016, 0.02), pink, poster), 74, 14)
    pad = turned(empty("pad", (-0.86, 0.945, F + 1.26)), 0, 0, 0)
    arc([(-0.17, 0, -0.10), (-0.19, 0, 0.12), (-0.04, 0, 0.10), (0, 0, 0.075), (0.04, 0, 0.10), (0.19, 0, 0.12), (0.17, 0, -0.10), (0.09, 0, -0.04), (-0.09, 0, -0.04), (-0.17, 0, -0.10)], 0.014, cyan, pad)
    box((0.08, 0.02, 0.022), (-0.10, 0, 0.045), 0.006, pink, pad)
    box((0.022, 0.02, 0.08), (-0.10, 0, 0.045), 0.006, pink, pad)
    for x, z in ((0.085, 0.045), (0.125, 0.045), (0.105, 0.070), (0.105, 0.020)):
        ball((0.022, 0.016, 0.022), (x, 0, z), pink, pad)
    bag = ball((0.60, 0.56, 0.42), (0.80, 0.36, F + 0.16), red, None)
    ball((0.50, 0.32, 0.46), (0.86, 0.54, F + 0.34), red, None)
    console = turned(empty("console", (0.78, -0.42, F + 0.045)), 0, 0, 24)
    box((0.26, 0.12, 0.05), (0, 0, 0), 0.022, pale, console)
    for side in (-1, 1):
        ball((0.10, 0.17, 0.065), (side * 0.115, -0.035, 0), pale, console)
        cone(0.020, 0.026, 0.035, (side * 0.050, -0.025, 0.035), black, console)
    for k in range(4):
        a = TAU * k / 4
        ball((0.022, 0.022, 0.016), (0.105 + 0.026 * math.cos(a), 0.020 + 0.026 * math.sin(a), 0.036), (red, blue, gold, leaf)[k], console)
    for x, y, z in ((-0.90, -0.42, 0.055), (-0.84, -0.56, 0.055), (-0.87, -0.49, 0.145)):
        cone(0.052, 0.052, 0.11, (x, y, F + z), (red, blue, gold)[int(-x * 100) % 3], None)
        cone(0.044, 0.044, 0.012, (x, y, F + z + 0.056), pale, None)
    light((-0.6, 0.35, 0.35), 9, 0.4, (0.35, 0.65, 1.0))
    light((0.5, 0.55, 0.85), 10, 0.6, (1.0, 0.25, 0.75))


def beach():
    sand, wet = material("sand", (0.93, 0.70, 0.40), 0.95), material("wet", (0.72, 0.48, 0.24), 0.7)
    sea, foam = material("sea", (0.02, 0.44, 0.66), 0.08, 0.1, 1), material("foam", (0.90, 0.97, 1.0), 0.6)
    trunk, leaf, nut = material("trunk", (0.40, 0.22, 0.10), 0.8), material("palm", (0.06, 0.46, 0.13), 0.5, 0.1, 0.3), material("nut", (0.20, 0.09, 0.03), 0.6)
    red, pale, gold, coral = material("red", (0.88, 0.07, 0.09), 0.5), material("pale", (0.95, 0.93, 0.88), 0.6), material("yellow", (1.0, 0.62, 0.05), 0.4, 0, 0.5), material("coral", (1.0, 0.33, 0.20), 0.6)
    ball((2.95, 2.30, 0.30), (0, 0.10, F - 0.245), sea, None)
    ball((2.44, 1.88, 0.30), (0.04, 0.06, F - 0.210), foam, None)
    ball((2.36, 1.80, 0.36), (0.04, 0.06, F - 0.215), wet, None)
    ball((2.24, 1.70, 0.46), (0.04, 0.07, F - 0.225), sand, None)
    for k in range(9):
        a = TAU * k / 9 + 0.3
        turned(ball((0.34, 0.07, 0.035), (0.04 + 1.33 * math.cos(a), 0.08 + 1.05 * math.sin(a), F - 0.135), foam, None), 0, 0, math.degrees(a) + 90)
    palm = [(-0.72, 0.50, F - 0.02), (-0.80, 0.50, F + 0.50), (-0.70, 0.50, F + 1.02), (-0.46, 0.48, F + 1.44)]
    for k in range(15):
        t = k / 14
        a, b, c, d = palm
        p = [(1 - t) ** 3 * a[i] + 3 * (1 - t) ** 2 * t * b[i] + 3 * (1 - t) * t * t * c[i] + t ** 3 * d[i] for i in range(3)]
        cone(0.082 - 0.030 * t, 0.094 - 0.030 * t, 0.115, p, trunk, None).rotation_euler = (0, math.radians(-10 + 36 * t), 0)
    top = Vector(palm[-1])
    for k in range(9):
        a = TAU * k / 9 + 0.2
        out = Vector((math.cos(a), 0.8 * math.sin(a), 0))
        points = [top + out * r + Vector((0, 0, h)) for r, h in ((0.0, 0.02), (0.20, 0.15), (0.42, 0.10), (0.62, -0.12))]
        for j in range(11):
            t = (j + 0.6) / 11
            p = points[0] * (1 - t) ** 3 + points[1] * 3 * (1 - t) ** 2 * t + points[2] * 3 * (1 - t) * t * t + points[3] * t ** 3
            wide = 0.24 * math.sin(math.pi * min(t * 0.85 + 0.13, 1)) + 0.03
            blade = ball((0.095, wide, 0.022), p, leaf, None)
            blade.rotation_euler = (0, math.radians(-35 + 95 * t), a)
        arc([tuple(p) for p in points], 0.011, material("rib", (0.20, 0.55, 0.14), 0.5), None)
    for x, y in ((-0.06, -0.07), (0.07, -0.05), (0.0, 0.07)):
        ball((0.13, 0.13, 0.14), top + Vector((x, y, -0.06)), nut, None)
    shade = turned(empty("shade", (0.78, 0.42, F)), 0, 14, 0)
    cone(0.018, 0.018, 1.22, (0, 0, 0.58), pale, shade)
    for k in range(12):
        a, b = TAU * k / 12, TAU * (k + 1) / 12
        rings = [(0.0, 1.24), (0.20, 1.19), (0.38, 1.09), (0.52, 0.94)]
        verts = [(r * math.cos(u), r * math.sin(u), z) for r, z in rings for u in (a, b)]
        mesh = bpy.data.meshes.new("cloth")
        mesh.from_pydata(verts, [], [(2 * j, 2 * j + 2, 2 * j + 3, 2 * j + 1) for j in range(3)])
        o = bpy.data.objects.new("cloth", mesh)
        bpy.context.collection.objects.link(o)
        mesh.materials.append(red if k % 2 else pale)
        o.modifiers.new("solid", "SOLIDIFY").thickness = 0.014
        o.parent = shade
    ball((0.05, 0.05, 0.07), (0, 0, 1.26), red, shade)
    towel = turned(empty("towel", (0.80, -0.12, F + 0.012)), 3, 4, 20)
    for k in range(7):
        box((0.074, 0.60, 0.018), (-0.222 + 0.074 * k, 0, 0), 0.004, (coral, pale)[k % 2], towel)
    toy = empty("toy", (-0.90, -0.30, F + 0.13))
    ball((0.30, 0.30, 0.30), (0, 0, 0), pale, toy)
    for k in range(3):
        a = TAU * k / 3 + 0.4
        ball((0.17, 0.30, 0.295), (0.070 * math.cos(a), 0.070 * math.sin(a) - 0.0, 0), (red, gold, sea)[k], toy)
    ball((0.07, 0.07, 0.31), (0, 0, 0), pale, toy)
    for x, y, r, h in ((0.50, -0.52, 0.10, 0.18), (0.66, -0.56, 0.075, 0.13), (0.37, -0.58, 0.070, 0.12)):
        cone(r, r * 0.82, h, (x, y, F + h / 2 - 0.03), wet, None)
        for j in range(5):
            u = TAU * j / 5
            box((0.032, 0.032, 0.036), (x + 0.72 * r * math.cos(u), y + 0.72 * r * math.sin(u), F + h - 0.020), 0.005, wet, None)
    cone(0.006, 0.006, 0.20, (0.50, -0.52, F + 0.24), pale, None)
    box((0.09, 0.010, 0.055), (0.548, -0.52, F + 0.31), 0.003, red, None)
    for x, y, tone, turn in ((-0.52, -0.60, coral, 10), (0.16, 0.66, gold, 40)):
        s = turned(empty("starfish", (x, y, F + 0.015)), 0, 0, turn)
        for k in range(5):
            a = TAU * k / 5
            turned(ball((0.13, 0.055, 0.035), (0.050 * math.cos(a), 0.050 * math.sin(a), 0), tone, s), 0, 0, math.degrees(a))
    sun = glow("sun", (1.0, 0.72, 0.16), 1.5)
    ball((0.40, 0.05, 0.40), (0.30, 1.3, 1.06), sun, None)


def space():
    moon, crater, edge = material("moon", (0.50, 0.47, 0.64), 0.95), material("crater", (0.27, 0.24, 0.40), 0.95), material("lip", (0.62, 0.59, 0.76), 0.95)
    white, red, dark = material("white", (0.92, 0.92, 0.95), 0.3, 0, 0.8), material("red", (0.85, 0.05, 0.10), 0.35, 0, 0.6), material("dark", (0.04, 0.04, 0.06), 0.4, 0, 0.5)
    gold, port, spark = metal("gold", (1.0, 0.56, 0.06)), glow("port", (0.10, 0.60, 1.0), 1.4), glow("spark", (1.0, 0.88, 0.55), 2.2)
    ball((2.50, 1.96, 0.70), (0, 0.08, F - 0.33), moon, None)

    def ground(x, y):
        return F - 0.33 + 0.35 * math.sqrt(max(0, 1 - (x / 1.25) ** 2 - ((y - 0.08) / 0.98) ** 2))
    for x, y, r in ((-0.70, -0.30, 0.17), (0.62, -0.52, 0.14), (-0.18, -0.68, 0.10), (0.95, 0.02, 0.10), (-0.98, 0.10, 0.09), (0.18, 0.72, 0.13)):
        z = ground(x, y)
        tilt = (math.degrees(math.atan2(-(y - 0.08), 1.6)) * 0.9, math.degrees(math.atan2(x, 1.9)) * 0.9, 0)
        turned(ball((2 * r, 2 * r, 0.05), (x, y, z), crater, None), *tilt)
        turned(ring(r, 0.026, (1, 1, 0.8), (x, y, z + 0.006), edge, None), *tilt)
    dice = random.Random(5)
    for _ in range(18):
        x, y = dice.uniform(-1.0, 1.0), dice.uniform(-0.6, 0.7)
        if x * x + (y + 0.1) ** 2 > 0.25:
            r = dice.uniform(0.03, 0.075)
            ball((r, r, 0.8 * r), (x, y, ground(x, y) + 0.01), edge, None)
    ship = turned(empty("ship", (-0.76, 0.52, F + 0.62)), 0, -8, 0)
    ball((0.42, 0.42, 1.10), (0, 0, 0), white, ship)
    cone(0.150, 0.010, 0.30, (0, 0, 0.49), red, ship)
    ring(0.205, 0.022, (1, 1, 1), (0, 0, 0.10), gold, ship)
    turned(ring(0.082, 0.020, (1, 1, 1), (0.03, -0.205, 0.22), gold, ship), 90)
    ball((0.14, 0.05, 0.14), (0.03, -0.200, 0.22), port, ship)
    for a in (30, 150, 270):
        fin = empty("fin", (0, 0, -0.34), ship)
        fin.rotation_euler = (0, 0, math.radians(a))
        turned(box((0.26, 0.045, 0.34), (0.20, 0, -0.04), 0.02, red, fin), 0, 24)
    cone(0.13, 0.09, 0.12, (0, 0, -0.54), dark, ship)
    flag = turned(empty("flag", (0.72, 0.26, ground(0.72, 0.26))), 0, 5, 0)
    cone(0.013, 0.013, 0.78, (0, 0, 0.36), white, flag)
    box((0.36, 0.014, 0.22), (0.185, 0, 0.63), 0.006, material("flagcloth", (0.95, 0.35, 0.16), 0.6), flag)
    ball((0.10, 0.02, 0.10), (0.185, -0.008, 0.63), white, flag)
    planet = turned(empty("planet", (0.66, 1.15, 0.98)), 16, -18, 0)
    ball((0.62, 0.62, 0.62), (0, 0, 0), material("planet", (0.92, 0.52, 0.22), 0.6, 0.1, 0.3), planet)
    for z, r, tone in ((0.10, 0.296, (0.98, 0.74, 0.42)), (-0.06, 0.306, (0.72, 0.30, 0.14))):
        ring(r - 0.012, 0.026, (1, 1, 1), (0, 0, z), material("band", tone, 0.6), planet)
    for r, tone in ((0.46, (0.98, 0.80, 0.55)), (0.54, (0.75, 0.55, 0.85))):
        ring(r, 0.030, (1, 1, 0.18), (0, 0, 0), material("ring", tone, 0.5), planet)
    earth = empty("earth", (-0.24, 1.35, 1.12))
    ball((0.30, 0.30, 0.30), (0, 0, 0), material("ocean", (0.04, 0.30, 0.90), 0.3, 0.1, 0.8), earth)
    land = material("land", (0.12, 0.58, 0.18), 0.8)
    for x, z, w in ((-0.05, 0.05, 0.13), (0.06, -0.03, 0.11), (-0.03, -0.09, 0.08), (0.07, 0.08, 0.06)):
        ball((w, 0.10, w * 0.8), (x, -0.105, z), land, earth)
    for x, z, size in ((-1.14, 1.02, 1.0), (-0.52, 1.36, 0.6), (0.18, 1.30, 0.8), (1.20, 1.36, 0.7), (1.24, 0.42, 0.9), (-1.26, 0.36, 0.6), (0.10, 0.86, 0.5)):
        star(x, 1.2, z, size, spark)
    light((-0.4, -1.2, 0.2), 6, 0.6, (0.6, 0.7, 1.0))


def disc(mat, under, wide=2.44, deep=1.96, y=0.06):
    cone(1, 1, 0.12, (0, y, F - 0.06), mat, None).scale = (wide / 2, deep / 2, 1)
    cone(0.80, 0.97, 0.20, (0, y, F - 0.21), under, None).scale = (wide / 2, deep / 2, 1)


def flame(x, y, z, size, tones):
    for k, (dx, h, w) in enumerate(((0, 1.0, 0.30), (-0.10, 0.70, 0.22), (0.11, 0.62, 0.20))):
        ball((w * size, w * size, 0.34 * h * size), (x + dx * size, y - 0.02 * k, z + 0.13 * h * size), tones[k % 2], None)
        cone(0.42 * w * size, 0.006, 0.42 * h * size, (x + dx * size, y - 0.02 * k, z + 0.36 * h * size), tones[k % 2], None)
    ball((0.15 * size, 0.12 * size, 0.24 * size), (x, y - 0.10 * size, z + 0.11 * size), tones[2], None)


def pine(x, y, size, mat, trunk, snow=None):
    cone(0.050 * size, 0.042 * size, 0.24 * size, (x, y, F + 0.10 * size), trunk, None)
    for k in range(4):
        r, z = (0.36 - 0.075 * k) * size, F + (0.34 + 0.25 * k) * size
        cone(r, 0.05 * r, 0.40 * size, (x, y, z), mat, None)
        if snow:
            cone(0.62 * r, 0.03 * r, 0.235 * size, (x, y, z + 0.092 * size), snow, None)


def camp():
    grass, earth = material("grass", (0.10, 0.30, 0.10), 0.95), material("earth", (0.20, 0.11, 0.06), 0.95)
    bark, green, deep = material("bark", (0.24, 0.12, 0.05), 0.85), material("pine", (0.05, 0.27, 0.13), 0.8), material("pine2", (0.03, 0.20, 0.12), 0.8)
    cloth, inner, stone, rope = material("cloth", (0.95, 0.42, 0.10), 0.7), material("inner", (0.24, 0.07, 0.03), 0.9), material("stone", (0.36, 0.36, 0.42), 0.9), material("rope", (0.86, 0.80, 0.66), 0.8)
    fire = [glow("fire", (1.0, 0.36, 0.03), 1.9), glow("fire2", (1.0, 0.62, 0.08), 2.0), glow("fire3", (1.0, 0.90, 0.40), 2.3)]
    disc(grass, earth)
    for x, y, size, mat in ((-0.98, 0.62, 1.12, green), (-0.52, 0.84, 1.30, deep), (0.02, 0.92, 1.12, green), (0.46, 0.90, 1.34, deep), (1.02, 0.52, 1.02, green)):
        pine(x, y, size, mat, bark)
    peak, half, deepth = 0.66, 0.36, 0.62
    tent = turned(empty("tent", (0.70, 0.30, F)), 0, 0, -24)
    for side in (-1, 1):
        mesh = bpy.data.meshes.new("side")
        mesh.from_pydata([(side * half, -deepth / 2, 0), (side * half, deepth / 2, 0), (0, deepth / 2, peak), (0, -deepth / 2, peak)], [], [(0, 1, 2, 3)])
        o = bpy.data.objects.new("side", mesh)
        bpy.context.collection.objects.link(o)
        o.modifiers.new("solid", "SOLIDIFY").thickness = 0.03
        mesh.materials.append(cloth)
        o.parent = tent
    mesh = bpy.data.meshes.new("back")
    mesh.from_pydata([(-half, 0.10, 0), (half, 0.10, 0), (0, 0.10, peak)], [], [(0, 1, 2)])
    o = bpy.data.objects.new("back", mesh)
    bpy.context.collection.objects.link(o)
    mesh.materials.append(inner)
    o.parent = tent
    for side in (-1, 1):
        flap = bpy.data.meshes.new("flap")
        flap.from_pydata([(side * half, -deepth / 2, 0), (side * 0.13, -deepth / 2 - 0.03, 0), (0, -deepth / 2, peak)], [], [(0, 1, 2)])
        o = bpy.data.objects.new("flap", flap)
        bpy.context.collection.objects.link(o)
        o.modifiers.new("solid", "SOLIDIFY").thickness = 0.018
        flap.materials.append(rope)
        o.parent = tent
    for k in range(9):
        a = TAU * k / 9
        ball((0.12, 0.11, 0.09), (-0.76 + 0.21 * math.cos(a), -0.22 + 0.17 * math.sin(a), F + 0.03), stone, None)
    for turn in (20, 85, 145):
        turned(cone(0.030, 0.030, 0.30, (-0.76, -0.22, F + 0.055), bark, None), 90, 0, turn)
    flame(-0.76, -0.22, F + 0.05, 0.95, fire)
    light((-0.76, -0.34, F + 0.42), 14, 0.35, (1.0, 0.50, 0.15))
    log = turned(cone(0.085, 0.085, 0.46, (0.66, -0.50, F + 0.08), bark, None), 90, 0, 62)
    ring(0.050, 0.010, (1, 1, 1), (0, 0, 0.232), rope, log)
    turned(ball((0.34, 0.05, 0.34), (-0.34, 1.35, 1.10), glow("moon", (0.95, 0.93, 0.76), 1.3), None))
    spark = glow("star", (1.0, 0.92, 0.70), 1.9)
    for x, z, size in ((-1.05, 1.18, 0.7), (0.24, 1.32, 0.6), (0.92, 1.24, 0.8), (-0.72, 1.36, 0.5)):
        star(x, 1.3, z, size, spark)
    fly = glow("fly", (0.80, 1.0, 0.35), 2.2)
    for x, y, z in ((-0.42, 0.40, 0.42), (0.36, 0.36, 0.55), (-1.02, 0.10, 0.28), (1.04, -0.10, 0.36), (0.16, 0.52, 0.80)):
        ball((0.030,) * 3, (x, y, F + z), fly, None)


def christmas():
    snow, under, trunk = material("snow", (0.93, 0.95, 1.0), 0.75, 0.1), material("ice", (0.62, 0.74, 0.92), 0.5), material("trunk", (0.26, 0.13, 0.06), 0.8)
    green, red, gold = material("fir", (0.03, 0.33, 0.14), 0.7), material("red", (0.82, 0.03, 0.06), 0.35, 0, 0.6), metal("gold", (1.0, 0.60, 0.08))
    white, blue, coal, carrot = material("white", (0.96, 0.97, 1.0), 0.6, 0.1), material("blue", (0.05, 0.28, 0.85), 0.35, 0, 0.6), material("coal", (0.02, 0.02, 0.025), 0.5), material("carrot", (1.0, 0.36, 0.03), 0.6)
    lamps = [glow("lamp-a", (1.0, 0.75, 0.20), 2.2), glow("lamp-b", (1.0, 0.15, 0.20), 1.9), glow("lamp-c", (0.20, 0.65, 1.0), 1.9)]
    disc(snow, under)
    for x, y, r in ((-0.95, 0.55, 0.42), (1.0, 0.45, 0.40), (0.42, 0.86, 0.5), (-0.30, 0.92, 0.5)):
        ball((r, 0.8 * r, 0.26 * r), (x, y, F + 0.01), snow, None)
    cx, cy = -0.62, 0.50
    cone(0.065, 0.055, 0.22, (cx, cy, F + 0.10), trunk, None)
    for k in range(5):
        r, z = 0.50 - 0.090 * k, F + 0.36 + 0.235 * k
        cone(r, 0.10 * r, 0.40, (cx, cy, z), green, None)
        for j in range(9 - k):
            a = TAU * j / (9 - k) + 0.6 * k
            ball((0.052,) * 3, (cx + 0.94 * r * math.cos(a), cy + 0.94 * r * math.sin(a), z - 0.165), (*lamps, red, gold)[(j + 2 * k) % 5], None)
    tips = [((0.150 if k % 2 == 0 else 0.062) * math.sin(TAU * k / 10), (0.150 if k % 2 == 0 else 0.062) * math.cos(TAU * k / 10)) for k in range(10)]
    mesh = bpy.data.meshes.new("top")
    mesh.from_pydata([(0, -0.045, 0), (0, 0.045, 0)] + [(x, 0, z) for x, z in tips], [], [(0, 2 + (k + 1) % 10, 2 + k) for k in range(10)] + [(1, 2 + k, 2 + (k + 1) % 10) for k in range(10)])
    top = bpy.data.objects.new("top", mesh)
    bpy.context.collection.objects.link(top)
    mesh.materials.append(material("top", (1.0, 0.68, 0.06), 0.25, 0, 0.8))
    turned(top, 0, 0, -14).location = (cx, cy - 0.02, F + 1.60)
    for x, y, w, h, tone, bow, turn in ((-0.98, 0.02, 0.22, 0.20, red, gold, 14), (-0.72, 0.00, 0.17, 0.26, blue, white, -10), (-0.99, -0.26, 0.17, 0.13, gold, red, 30)):
        gift = turned(empty("gift", (x, y, F + h / 2)), 0, 0, turn)
        box((w, w, h), (0, 0, 0), 0.012, tone, gift)
        box((w * 1.03, w * 0.20, h * 1.03), (0, 0, 0), 0.006, bow, gift)
        box((w * 0.20, w * 1.03, h * 1.03), (0, 0, 0), 0.006, bow, gift)
        for side in (-1, 1):
            turned(ring(0.034, 0.012, (1, 0.8, 1), (side * 0.034, 0, h / 2 + 0.030), bow, gift), 90, 0, side * 24)
    man = turned(empty("man", (0.80, 0.34, F)), 0, 0, -14)
    for z, r in ((0.17, 0.42), (0.49, 0.31), (0.74, 0.225)):
        ball((r, r, 0.94 * r), (0, 0, z), white, man)
    for side in (-1, 1):
        ball((0.030, 0.02, 0.030), (side * 0.045, -0.102, 0.775), coal, man)
        arc([(side * 0.14, 0, 0.52), (side * 0.26, -0.02, 0.60), (side * 0.36, -0.02, 0.70)], 0.012, trunk, man)
    turned(cone(0.022, 0.003, 0.13, (0, -0.165, 0.74), carrot, man), 90)
    for z in (0.44, 0.52):
        ball((0.032, 0.02, 0.032), (0, -0.150, z), coal, man)
    ring(0.125, 0.030, (1, 1, 1), (0, 0, 0.635), red, man)
    box((0.065, 0.03, 0.20), (0.07, -0.145, 0.545), 0.012, red, man)
    cone(0.165, 0.165, 0.022, (0, 0, 0.845), coal, man)
    cone(0.105, 0.110, 0.17, (0, 0, 0.94), coal, man)
    cone(0.112, 0.112, 0.035, (0, 0, 0.875), red, man)
    for side in (-1, 1):
        turned(cone(0.026, 0.026, 0.56, (1.00 - 0.16 * (side < 0), -0.34, F + 0.26), white, None))
        x = 1.00 - 0.16 * (side < 0)
        arc([(x, -0.34, F + 0.53), (x, -0.34, F + 0.66), (x + side * 0.13, -0.34, F + 0.66), (x + side * 0.13, -0.34, F + 0.55)], 0.026, red, None)
        for k in range(4):
            cone(0.0285, 0.0285, 0.045, (x, -0.34, F + 0.07 + 0.13 * k), red, None)
    dice = random.Random(4)
    for _ in range(22):
        r = dice.uniform(0.022, 0.046)
        ball((r,) * 3, (dice.uniform(-1.2, 1.2), dice.uniform(0.7, 1.3), F + dice.uniform(0.5, 1.75)), white, None)
    light((-0.62, 0.0, 0.35), 7, 0.5, (1.0, 0.70, 0.35))


def japan():
    moss, earth, sand = material("moss", (0.22, 0.42, 0.14), 0.95), material("earth", (0.30, 0.20, 0.13), 0.9), material("gravel", (0.86, 0.83, 0.76), 0.9)
    red, black, stone = material("vermilion", (0.86, 0.09, 0.035), 0.45, 0, 0.4), material("ink", (0.03, 0.03, 0.04), 0.5), material("stone", (0.45, 0.45, 0.47), 0.9)
    bark, pink, rose = material("bark", (0.20, 0.10, 0.07), 0.85), material("petal", (1.0, 0.58, 0.72), 0.7, 0.15), material("petal2", (1.0, 0.72, 0.82), 0.7, 0.15)
    water, lampion, paper = material("water", (0.05, 0.38, 0.52), 0.06, 0.1, 1), glow("paper", (1.0, 0.72, 0.32), 1.4), material("wood", (0.40, 0.18, 0.08), 0.6)
    disc(moss, earth)
    cone(1, 1, 0.02, (0, -0.10, F + 0.004), sand, None).scale = (0.62, 0.52, 1)
    for r in (0.40, 0.50, 0.58):
        ring(r, 0.010, (1, 0.84, 0.6), (0, -0.10, F + 0.015), material("rake", (0.72, 0.68, 0.60), 0.9), None)
    gate = empty("gate", (0.18, 0.72, F))
    for side in (-1, 1):
        cone(0.062, 0.052, 1.22, (side * 0.46, 0, 0.60), red, gate)
        cone(0.085, 0.085, 0.10, (side * 0.46, 0, 0.05), black, gate)
    box((1.12, 0.075, 0.085), (0, 0, 0.97), 0.012, red, gate)
    box((0.11, 0.06, 0.17), (0, 0, 1.09), 0.010, red, gate)
    for x0, x1, z0, z1, thick, tone in ((-0.72, 0.72, 1.235, 1.235, 0.050, red), (-0.78, 0.78, 1.315, 1.315, 0.050, black)):
        arc([(x0, 0, z0 + 0.09), (x0 * 0.45, 0, z0), (x1 * 0.45, 0, z1), (x1, 0, z1 + 0.09)], thick, tone, gate)
    arc([(-0.86, 0.42, F), (-0.90, 0.42, F + 0.36), (-0.72, 0.42, F + 0.66), (-0.80, 0.40, F + 1.02)], 0.070, bark, None)
    arc([(-0.77, 0.42, F + 0.62), (-0.62, 0.38, F + 0.78), (-0.50, 0.36, F + 0.92), (-0.42, 0.34, F + 0.98)], 0.036, bark, None)
    arc([(-0.80, 0.42, F + 0.74), (-0.98, 0.38, F + 0.86), (-1.08, 0.34, F + 0.98), (-1.12, 0.34, F + 1.02)], 0.034, bark, None)
    dice = random.Random(9)
    for cx, cy, cz, r in ((-0.80, 0.42, 1.22, 0.30), (-0.50, 0.36, 1.08, 0.22), (-1.08, 0.36, 1.10, 0.22), (-0.62, 0.50, 1.36, 0.22), (-0.96, 0.50, 1.36, 0.22)):
        for _ in range(12):
            a, b, q = dice.uniform(0, TAU), dice.uniform(-1, 1), dice.uniform(0.35, 1)
            w = dice.uniform(0.13, 0.21)
            ball((w, w, 0.82 * w), (cx + r * q * math.cos(a), cy + 0.7 * r * q * math.sin(a), F + cz + 0.62 * r * b), (pink, rose)[dice.random() < 0.5], None)
    lamp = empty("lantern", (0.88, 0.24, F))
    for w, h, z in ((0.26, 0.07, 0.035), (0.11, 0.28, 0.21), (0.25, 0.06, 0.375)):
        box((w, w, h), (0, 0, z), 0.014, stone, lamp)
    box((0.17, 0.17, 0.17), (0, 0, 0.49), 0.010, lampion, lamp)
    for sx in (-1, 1):
        for sy in (-1, 1):
            box((0.030, 0.030, 0.19), (sx * 0.085, sy * 0.085, 0.49), 0.004, stone, lamp)
    turned(cone(0.25, 0.05, 0.15, (0, 0, 0.655), stone, lamp), 0, 0, 45)
    ball((0.075, 0.075, 0.085), (0, 0, 0.755), stone, lamp)
    cone(1, 1, 0.02, (0.66, -0.42, F + 0.006), water, None).scale = (0.30, 0.19, 1)
    for k in range(12):
        a = TAU * k / 12
        ball((0.11, 0.09, 0.075), (0.66 + 0.31 * math.cos(a), -0.42 + 0.20 * math.sin(a), F + 0.02), stone, None)
    for x, y, turn, tone in ((0.58, -0.40, 20, red), (0.76, -0.45, 200, sand)):
        fish = turned(empty("koi", (x, y, F + 0.020)), 0, 0, turn)
        ball((0.12, 0.045, 0.02), (0, 0, 0), tone, fish)
        turned(cone(0.030, 0.004, 0.05, (-0.075, 0, 0), tone, fish), 0, 90)
    for x, y, r in ((-0.86, -0.34, 0.24), (-0.68, -0.48, 0.14), (-1.00, -0.18, 0.13)):
        ball((r, 0.85 * r, 0.75 * r), (x, y, F + 0.15 * r), stone, None)
    for _ in range(16):
        turned(ball((0.050, 0.036, 0.010), (dice.uniform(-1.05, 0.55), dice.uniform(-0.70, 0.35), F + 0.018), pink, None), 0, 0, dice.uniform(0, 180))
    for x, y, z in ((-0.28, 0.50, 0.72), (0.52, 0.45, 0.60), (-0.10, 0.40, 1.05), (0.95, 0.55, 1.10)):
        turned(ball((0.055, 0.016, 0.040), (x, y, F + z), pink, None), 20, 30, 40)
    ball((0.46, 0.05, 0.46), (0.66, 1.32, 1.00), glow("sun", (1.0, 0.30, 0.16), 1.4), None)


def race():
    grass, under, road, line = material("grass", (0.16, 0.46, 0.12), 0.9), material("earth", (0.24, 0.15, 0.09), 0.9), material("road", (0.105, 0.110, 0.130), 0.85), material("line", (0.94, 0.94, 0.94), 0.6)
    red, dark, rubber, chrome = material("red", (0.85, 0.03, 0.04), 0.18, 0, 1), material("dark", (0.03, 0.03, 0.04), 0.4, 0, 0.5), material("rubber", (0.035, 0.035, 0.040), 0.8), metal("chrome", (0.72, 0.74, 0.80))
    blue, gold, glassy = material("blue", (0.03, 0.26, 0.90), 0.25, 0, 0.8), metal("gold", (1.0, 0.58, 0.07)), material("glassy", (0.03, 0.08, 0.14), 0.05, 0, 1)
    disc(grass, under)
    box((2.02, 0.98, 0.014), (0, -0.06, F + 0.004), 0.004, road, None)
    for y in (-0.55, 0.43):
        for k in range(14):
            box((0.140, 0.075, 0.030), (-0.91 + 0.14 * k, y, F + 0.012), 0.008, red if k % 2 else line, None)
    for row in range(3):
        for k in range(8):
            if (row + k) % 2:
                box((0.105, 0.115, 0.006), (0.36 + 0.105 * row, -0.46 + 0.115 * k, F + 0.013), 0.001, line, None)
    arch = empty("arch", (0.04, 0.60, F))
    for side in (-1, 1):
        box((0.11, 0.11, 1.18), (side * 0.80, 0, 0.59), 0.014, blue, arch)
        for z in (0.30, 0.62, 0.94):
            box((0.118, 0.118, 0.07), (side * 0.80, 0, z), 0.010, line, arch)
    box((1.82, 0.13, 0.32), (0, 0, 1.24), 0.020, dark, arch)
    for row in range(3):
        for k in range(20):
            if (row + k) % 2:
                box((0.0885, 0.012, 0.0935), (-0.841 + 0.0885 * k, -0.068, 1.147 + 0.0935 * row), 0.002, line, arch)
    for k in range(5):
        cone(0.050, 0.050, 0.05, (-0.24 + 0.12 * k, -0.075, 1.24), dark, arch).rotation_euler = (math.pi / 2, 0, 0)
        ball((0.075, 0.03, 0.075), (-0.24 + 0.12 * k, -0.100, 1.24), glow("light-a", (1.0, 0.06, 0.05), 2.1) if k < 3 else glow("light-b", (0.10, 1.0, 0.25), 1.9), arch)
    car = turned(empty("car", (-0.80, -0.16, F + 0.02)), 0, 0, 24)
    ball((0.80, 0.33, 0.21), (0, 0, 0.13), red, car)
    box((0.58, 0.31, 0.09), (0.0, 0, 0.09), 0.035, red, car)
    ball((0.36, 0.26, 0.20), (0.03, 0, 0.215), glassy, car)
    box((0.045, 0.40, 0.020), (0.37, 0, 0.29), 0.006, dark, car)
    for y in (-0.15, 0.15):
        box((0.03, 0.02, 0.12), (0.36, y, 0.235), 0.004, dark, car)
    box((0.82, 0.055, 0.012), (-0.01, 0, 0.231), 0.004, line, car)
    for x in (-0.24, 0.25):
        for y in (-0.165, 0.165):
            wheel = turned(empty("wheel", (x, y, 0.075)), 90)
            wheel.parent = car
            ring(0.062, 0.030, (1, 1, 1.2), (0, 0, 0), rubber, wheel)
            cone(0.045, 0.045, 0.055, (0, 0, 0), chrome, wheel)
    for y in (-0.10, 0.10):
        ball((0.03, 0.06, 0.035), (-0.385, y, 0.135), glow("beam", (1.0, 0.95, 0.70), 2.2), car)
    for x, y, high in ((0.96, 0.28, 4), (0.76, 0.32, 2), (1.02, 0.04, 2)):
        for k in range(high):
            ring(0.105, 0.045, (1, 1, 0.85), (x, y, F + 0.045 + 0.075 * k), rubber if k % 2 == 0 else line, None)
    cone(0.024, 0.100, 0.15, (0.88, -0.34, F + 0.36), gold, None)
    cone(0.075, 0.026, 0.07, (0.86, -0.36, F + 0.255), gold, None)
    box((0.17, 0.17, 0.20), (0.86, -0.36, F + 0.11), 0.014, dark, None)
    for side in (-1, 1):
        turned(ring(0.045, 0.012, (1, 1, 1), (0.86 + side * 0.105, -0.36, F + 0.375), gold, None), 90)
    for x, turn in ((-1.08, -8), (1.10, 8)):
        pole = turned(empty("pole", (x, 0.56, F)), 0, turn)
        cone(0.015, 0.015, 1.12, (0, 0, 0.56), line, pole)
        for row in range(3):
            for k in range(4):
                box((0.072, 0.012, 0.072), ((1 if x < 0 else -1) * (0.045 + 0.072 * k), 0, 1.02 - 0.072 * row), 0.002, dark if (row + k) % 2 else line, pole)
    puff = material("cloud", (0.95, 0.97, 1.0), 0.9, 0.2)
    for x, z in ((-0.62, 1.08), (0.70, 1.14)):
        for dx, r in ((-0.11, 0.17), (0.02, 0.24), (0.15, 0.16)):
            ball((r, 0.7 * r, 0.62 * r), (x + dx, 1.2, z), puff, None)


def ocean():
    sand, under = material("sand", (0.86, 0.72, 0.46), 0.95), material("deep", (0.05, 0.22, 0.42), 0.7)
    coral = [material("coral", c, 0.6, 0.2) for c in ((1.0, 0.24, 0.32), (1.0, 0.52, 0.10), (0.66, 0.22, 0.85), (0.98, 0.40, 0.66))]
    weed, stone, gold = material("weed", (0.05, 0.50, 0.26), 0.6, 0.1), material("stone", (0.24, 0.30, 0.42), 0.9), metal("gold", (1.0, 0.58, 0.07))
    wood, dark, bubble = material("wood", (0.36, 0.17, 0.07), 0.6), material("dark", (0.02, 0.02, 0.03), 0.4), material("bubble", (0.62, 0.90, 1.0), 0.05, 0.1, 1)
    disc(sand, under)
    dice = random.Random(6)
    for x, y, mat, high in ((-1.00, 0.30, 0, 0.62), (-0.66, 0.70, 2, 0.98), (0.98, 0.46, 1, 0.80), (0.56, 0.84, 3, 1.00), (-0.90, -0.40, 1, 0.34)):
        for k in range(6):
            lean = dice.uniform(-0.26, 0.26)
            top = F + high * dice.uniform(0.80, 1.05)
            arc([(x, y, F - 0.02), (x + 0.4 * lean, y, F + 0.36 * high), (x + lean, y, F + 0.68 * high), (x + 1.25 * lean, y + 0.02, top)], 0.046, coral[mat], None)
            ball((0.115,) * 3, (x + 1.25 * lean, y + 0.02, top), coral[mat], None)
    for x, y, r in ((-0.30, 0.90, 0.40), (0.14, 0.94, 0.30), (0.82, 0.70, 0.34), (-1.02, 0.62, 0.30)):
        ball((r, 0.8 * r, 0.85 * r), (x, y, F + 0.18 * r), stone, None)
    for x, y, high in ((-0.36, 0.72, 1.10), (-0.24, 0.80, 0.86), (0.26, 0.74, 1.00), (1.10, 0.20, 0.66), (0.36, 0.82, 0.74)):
        for j in range(9):
            t = j / 8
            leaf = ball((0.105 * (1.1 - 0.6 * t), 0.030, 0.20), (x + 0.060 * math.sin(5.2 * t + x * 9), y, F + 0.06 + high * t), weed, None)
            leaf.rotation_euler = (0, 0.42 * math.cos(5.2 * t + x * 9), 0)
    chest = turned(empty("chest", (0.80, -0.06, F)), 0, 0, -22)
    box((0.42, 0.27, 0.20), (0, 0, 0.10), 0.016, wood, chest)
    lid = turned(empty("lid", (0, 0.13, 0.20)), -58)
    lid.parent = chest
    cone(0.135, 0.135, 0.42, (0, -0.13, 0.0), wood, lid).rotation_euler = (0, math.pi / 2, 0)
    for x in (-0.15, 0.15):
        box((0.045, 0.285, 0.215), (x, 0, 0.10), 0.006, gold, chest)
        ring(0.137, 0.012, (1, 1, 1.6), (x, -0.13, 0.0), gold, lid).rotation_euler = (0, math.pi / 2, 0)
    box((0.07, 0.03, 0.08), (0, -0.142, 0.15), 0.008, gold, chest)
    for _ in range(26):
        turned(cone(0.040, 0.040, 0.012, (dice.uniform(-0.16, 0.16), dice.uniform(-0.09, 0.09), 0.205 + dice.uniform(0, 0.055)), gold, chest), dice.uniform(-40, 40), dice.uniform(-40, 40))
    for x, y in ((0.52, -0.40), (0.62, -0.52), (0.46, -0.55)):
        cone(0.045, 0.045, 0.014, (x, y, F + 0.012), gold, None)
    shell = empty("shell", (-0.68, -0.56, F + 0.02))
    for k in range(7):
        a = math.radians(-60 + 20 * k)
        turned(ball((0.050, 0.030, 0.17), (0.070 * math.sin(a), 0, 0.070 * math.cos(a)), coral[3], shell), 0, math.degrees(a))
    for x, z, size, tone, way in ((-0.54, 1.12, 1.0, coral[1], 1), (0.20, 1.34, 0.72, material("fish", (0.98, 0.80, 0.10), 0.4), 1), (0.74, 1.10, 0.86, material("fish2", (0.10, 0.60, 1.0), 0.4), -1), (-1.02, 0.92, 0.58, material("fish3", (0.98, 0.80, 0.10), 0.4), 1)):
        fish = turned(empty("fish", (x, 0.55, F + z)), 0, 0, 0 if way > 0 else 180)
        ball((0.27 * size, 0.11 * size, 0.18 * size), (0, 0, 0), tone, fish)
        turned(cone(0.10 * size, 0.012, 0.13 * size, (-0.165 * size, 0, 0), tone, fish), 0, 90)
        cone(0.05 * size, 0.004, 0.09 * size, (0, 0, 0.115 * size), tone, fish)
        for y in (-0.050, 0.050):
            ball((0.034 * size, 0.014, 0.034 * size), (0.082 * size, y * size, 0.022 * size), dark, fish)
        ball((0.030 * size, 0.114 * size, 0.165 * size), (0.015 * size, 0, 0), material("band", (0.96, 0.96, 0.98), 0.5), fish)
    for _ in range(20):
        r = dice.uniform(0.028, 0.075)
        ball((r,) * 3, (dice.uniform(-1.12, 1.12), dice.uniform(0.3, 0.9), F + dice.uniform(0.3, 1.66)), bubble, None)
    light((0, -0.4, 1.3), 16, 1.6, (0.35, 0.75, 1.0))


def castle():
    grass, under, wall, joint = material("grass", (0.18, 0.44, 0.13), 0.9), material("earth", (0.26, 0.17, 0.10), 0.9), material("wall", (0.50, 0.50, 0.56), 0.85), material("joint", (0.36, 0.36, 0.43), 0.9)
    roof, flag, gold = material("roof", (0.10, 0.17, 0.62), 0.5, 0, 0.3), material("flag", (0.86, 0.05, 0.08), 0.6), metal("gold", (1.0, 0.58, 0.07))
    wood, dark, path, warm = material("wood", (0.30, 0.14, 0.06), 0.6), material("dark", (0.035, 0.030, 0.045), 0.7), material("path", (0.70, 0.60, 0.44), 0.95), glow("window", (1.0, 0.70, 0.22), 1.7)
    fire = [glow("fire", (1.0, 0.36, 0.03), 1.9), glow("fire2", (1.0, 0.62, 0.08), 2.0), glow("fire3", (1.0, 0.90, 0.40), 2.3)]
    disc(grass, under)
    cone(1, 1, 0.02, (0, -0.12, F + 0.003), path, None).scale = (0.60, 0.50, 1)
    box((0.42, 0.62, 0.016), (0, 0.42, F + 0.006), 0.004, path, None)
    box((1.50, 0.18, 0.72), (0, 0.84, F + 0.36), 0.012, wall, None)
    for k in range(8):
        box((0.115, 0.20, 0.12), (-0.665 + 0.19 * k, 0.84, F + 0.775), 0.010, wall, None)
    for x, high, r in ((-0.86, 1.02, 0.225), (0.86, 1.02, 0.225), (-0.30, 1.16, 0.155), (0.30, 1.16, 0.155)):
        y = 0.80 if abs(x) > 0.5 else 0.88
        cone(r * 1.05, r, high, (x, y, F + high / 2), wall, None)
        ring(r * 1.05, 0.026, (1, 1, 1), (x, y, F + high), joint, None)
        cone(r * 1.34, 0.008, r * 2.0, (x, y, F + high + r * 0.98), roof, None)
        ball((0.045,) * 3, (x, y, F + high + r * 2.0), gold, None)
        cone(0.008, 0.008, 0.20, (x, y, F + high + r * 2.0 + 0.09), dark, None)
        box((0.15, 0.010, 0.085), (x + 0.078, y, F + high + r * 2.0 + 0.145), 0.003, flag, None)
        box((0.070, 0.04, 0.15), (x, y - r * 1.0, F + 0.72 * high), 0.020, warm, None)
    box((0.36, 0.05, 0.40), (0, 0.745, F + 0.20), 0.010, dark, None)
    turned(cone(0.18, 0.18, 0.05, (0, 0.745, F + 0.40), dark, None), 90)
    turned(ring(0.200, 0.030, (1, 1, 1), (0, 0.735, F + 0.40), joint, None), 90)
    for x in (-0.20, 0.20):
        box((0.055, 0.07, 0.40), (x, 0.735, F + 0.20), 0.008, joint, None)
    for k in range(4):
        box((0.016, 0.02, 0.52), (-0.105 + 0.07 * k, 0.715, F + 0.27), 0.004, gold, None)
    dice = random.Random(3)
    for _ in range(26):
        box((0.10, 0.012, 0.045), (dice.uniform(-0.66, 0.66), 0.746, F + dice.uniform(0.08, 0.66)), 0.006, joint, None) if dice.random() < 0.9 else None
    for x in (-0.90, 0.90):
        cone(0.030, 0.026, 0.50, (x, 0.02, F + 0.25), wood, None)
        cone(0.050, 0.090, 0.10, (x, 0.02, F + 0.52), dark, None)
        flame(x, 0.02, F + 0.56, 0.52, fire)
        light((x, -0.10, F + 0.80), 4, 0.25, (1.0, 0.55, 0.18))
    shield = turned(empty("shield", (-0.84, -0.42, F + 0.17)), -14, 0, 16)
    ball((0.31, 0.055, 0.35), (0, 0, 0), flag, shield)
    ring(0.158, 0.018, (1, 1.12, 1), (0, 0, 0), gold, shield).rotation_euler = (math.pi / 2, 0, 0)
    box((0.045, 0.02, 0.27), (0, -0.030, 0), 0.006, gold, shield)
    box((0.24, 0.02, 0.045), (0, -0.030, 0.02), 0.006, gold, shield)
    ball((0.24, 0.22, 0.17), (0.84, -0.42, F + 0.04), wall, None)
    sword = turned(empty("sword", (0.84, -0.42, F + 0.10)), 0, 9)
    box((0.055, 0.016, 0.42), (0, 0, 0.17), 0.006, metal("steel", (0.75, 0.78, 0.86)), sword)
    box((0.19, 0.030, 0.032), (0, 0, 0.385), 0.008, gold, sword)
    cone(0.017, 0.017, 0.12, (0, 0, 0.455), wood, sword)
    ball((0.045,) * 3, (0, 0, 0.525), gold, sword)
    puff = material("cloud", (0.95, 0.96, 1.0), 0.9, 0.2)
    for x, z in ((-0.56, 1.24), (0.60, 1.32)):
        for dx, r in ((-0.10, 0.16), (0.02, 0.22), (0.13, 0.15)):
            ball((r, 0.7 * r, 0.62 * r), (x + dx, 1.3, z), puff, None)


def pumpkin(x, y, size, skin, stem, light_=None, turn=0):
    root = turned(empty("pumpkin", (x, y, F + 0.10 * size)), 0, 0, turn)
    for k in range(8):
        a = TAU * k / 8
        turned(ball((0.15 * size, 0.12 * size, 0.235 * size), (0.070 * size * math.cos(a), 0.070 * size * math.sin(a), 0), skin, root), 0, 0, math.degrees(a))
    turned(cone(0.022 * size, 0.014 * size, 0.09 * size, (0, 0, 0.13 * size), stem, root), 0, 14)
    if light_:
        for side in (-1, 1):
            turned(cone(0.030 * size, 0.030 * size, 0.03, (side * 0.055 * size, -0.133 * size, 0.030 * size), light_, root), 90)
        for k in range(5):
            box((0.026 * size, 0.03, 0.030 * size), (-0.060 * size + 0.030 * size * k, -0.134 * size + 0.006 * abs(k - 2), -0.045 * size + 0.007 * size * abs(k - 2)), 0.003, light_, root)
    return root


def halloween():
    grass, earth, stone = material("grass", (0.13, 0.17, 0.12), 0.95), material("earth", (0.17, 0.10, 0.10), 0.95), material("stone", (0.42, 0.42, 0.50), 0.9)
    bark, orange, stem, dark = material("bark", (0.090, 0.055, 0.070), 0.85), material("orange", (1.0, 0.34, 0.02), 0.45, 0.1, 0.3), material("stem", (0.18, 0.30, 0.07), 0.7), material("dark", (0.020, 0.015, 0.030), 0.6)
    purple, glowing, bone, slime = material("roof", (0.27, 0.08, 0.42), 0.6), glow("grin", (1.0, 0.72, 0.10), 2.3), material("bone", (0.90, 0.88, 0.80), 0.6), glow("slime", (0.25, 1.0, 0.20), 1.5)
    disc(grass, earth)
    turned(ball((0.62, 0.05, 0.62), (0.34, 1.36, 1.06), glow("moon", (1.0, 0.78, 0.34), 1.2), None))
    house = turned(empty("house", (-0.62, 0.62, F)), 0, 0, 10)
    wall = material("wall", (0.23, 0.17, 0.30), 0.8)
    box((0.56, 0.36, 0.62), (0, 0, 0.31), 0.012, wall, house)
    box((0.26, 0.26, 1.02), (0.26, 0.05, 0.51), 0.012, wall, house)
    turned(cone(0.46, 0.02, 0.36, (-0.04, 0, 0.79), purple, house), 0, 0, 45)
    turned(cone(0.24, 0.006, 0.52, (0.26, 0.05, 1.27), purple, house), 0, 0, 45)
    for x, z, w, h, y in ((-0.15, 0.42, 0.11, 0.15, -0.185), (0.02, 0.42, 0.11, 0.15, -0.185), (0.26, 0.84, 0.10, 0.16, -0.085), (0.26, 0.50, 0.10, 0.14, -0.085)):
        box((w, 0.02, h), (x, y, z), 0.004, glowing, house)
        box((0.014, 0.03, h), (x, y - 0.004, z), 0.002, dark, house)
        box((w, 0.03, 0.014), (x, y - 0.004, z), 0.002, dark, house)
    box((0.13, 0.03, 0.22), (-0.07, -0.185, 0.11), 0.006, dark, house)
    trunk = [(0.86, 0.52, F - 0.02), (0.92, 0.52, F + 0.38), (0.78, 0.52, F + 0.72), (0.88, 0.50, F + 1.06)]
    arc(trunk, 0.066, bark, None)
    for pts in ([(0.83, 0.52, F + 0.62), (0.62, 0.48, F + 0.78), (0.52, 0.46, F + 0.92), (0.40, 0.46, F + 0.96)], [(0.84, 0.52, F + 0.80), (1.02, 0.48, F + 0.92), (1.10, 0.46, F + 1.06), (1.20, 0.46, F + 1.08)], [(0.87, 0.50, F + 1.02), (0.76, 0.48, F + 1.14), (0.72, 0.46, F + 1.26), (0.62, 0.46, F + 1.32)], [(0.88, 0.50, F + 1.02), (0.96, 0.48, F + 1.18), (0.94, 0.46, F + 1.30), (1.04, 0.46, F + 1.42)]):
        arc(pts, 0.026, bark, None)
    pumpkin(-0.86, -0.22, 1.50, orange, stem, glowing, 18)
    pumpkin(-0.58, -0.50, 0.88, orange, stem, glowing, 6)
    pumpkin(1.02, 0.12, 0.95, orange, stem)
    light((-0.86, -0.42, F + 0.26), 5, 0.3, (1.0, 0.55, 0.12))
    for x, y, turn, tall in ((0.62, 0.24, -8, 0.34), (0.30, 0.66, 6, 0.30)):
        tomb = turned(empty("tomb", (x, y, F)), -4, turn, 0)
        box((0.24, 0.07, tall), (0, 0, tall / 2), 0.010, stone, tomb)
        turned(cone(0.12, 0.12, 0.07, (0, 0, tall), stone, tomb), 90)
        box((0.026, 0.012, 0.15), (0, -0.040, tall - 0.02), 0.003, dark, tomb)
        box((0.090, 0.012, 0.026), (0, -0.040, tall + 0.015), 0.003, dark, tomb)
    pot = empty("pot", (0.74, -0.38, F + 0.13))
    ball((0.31, 0.31, 0.25), (0, 0, 0), dark, pot)
    ring(0.128, 0.022, (1, 1, 1), (0, 0, 0.085), dark, pot)
    cone(0.120, 0.120, 0.02, (0, 0, 0.088), slime, pot)
    for x, y, z, r in ((-0.05, -0.03, 0.12, 0.06), (0.05, 0.02, 0.15, 0.045), (0.00, -0.02, 0.23, 0.035), (0.06, -0.03, 0.31, 0.026)):
        ball((r,) * 3, (x, y, z), slime, pot)
    light((0.74, -0.44, F + 0.42), 4, 0.25, (0.35, 1.0, 0.30))
    for x, z, size in ((-0.18, 1.52, 1.0), (0.06, 1.28, 0.7), (0.62, 1.58, 0.8), (-1.10, 1.12, 0.7)):
        bat = empty("bat", (x, 1.0, F + z))
        ball((0.055 * size, 0.04, 0.075 * size), (0, 0, 0), dark, bat)
        for side in (-1, 1):
            mesh = bpy.data.meshes.new("wing")
            mesh.from_pydata([(0, 0, 0.02), (side * 0.10 * size, 0, 0.075 * size), (side * 0.19 * size, 0, 0.03 * size), (side * 0.145 * size, 0, -0.005 * size), (side * 0.10 * size, 0, 0.012 * size), (side * 0.055 * size, 0, -0.022 * size)], [], [(0, 1, 2, 3, 4, 5)])
            o = bpy.data.objects.new("wing", mesh)
            bpy.context.collection.objects.link(o)
            o.modifiers.new("solid", "SOLIDIFY").thickness = 0.012
            mesh.materials.append(dark)
            o.parent = bat


def pirate():
    wood, plank, dark, gold = material("hull", (0.33, 0.15, 0.06), 0.6), material("plank", (0.62, 0.36, 0.17), 0.7), material("dark", (0.03, 0.025, 0.03), 0.5), metal("gold", (1.0, 0.58, 0.07))
    sail, black, rope, red = material("sail", (0.93, 0.89, 0.78), 0.8, 0.1), material("black", (0.030, 0.028, 0.036), 0.7), material("rope", (0.70, 0.55, 0.32), 0.9), material("red", (0.74, 0.05, 0.06), 0.6)
    sea, foam, white = material("sea", (0.02, 0.36, 0.60), 0.08, 0.1, 1), material("foam", (0.90, 0.97, 1.0), 0.6), material("bone", (0.95, 0.94, 0.90), 0.6)
    ball((2.90, 2.20, 0.34), (0, 0.06, F - 0.30), sea, None)
    for k in range(9):
        a = TAU * k / 9 + 0.2
        turned(ball((0.34, 0.075, 0.045), (1.24 * math.cos(a), 0.06 + 0.92 * math.sin(a), F - 0.185), foam, None), 0, 0, math.degrees(a) + 90)
    hull = box((2.06, 0.96, 0.30), (0, 0.08, F - 0.16), 0.05, wood, None)
    for v in hull.data.vertices:
        if v.co.x < -0.9:
            v.co.y *= 0.42
        if v.co.z < 0:
            v.co.x *= 0.90
            v.co.y *= 0.82
    for k in range(9):
        box((1.94 if abs(k - 4) < 3 else 1.70, 0.092, 0.022), (0.04 if abs(k - 4) < 3 else 0.12, -0.31 + 0.098 * k, F + 0.002), 0.005, plank, None)
    for y in (-0.37, 0.53):
        box((1.62, 0.040, 0.045), (0.16, y, F + 0.045 if y < 0 else F + 0.24), 0.010, wood, None)
    for k in range(9):
        cone(0.018, 0.018, 0.22, (-0.60 + 0.19 * k, 0.53, F + 0.11), gold, None)
    box((0.42, 0.90, 0.26), (0.86, 0.10, F + 0.12), 0.020, wood, None)
    box((0.46, 0.94, 0.035), (0.86, 0.10, F + 0.26), 0.008, plank, None)
    wheel = turned(empty("wheel", (0.74, 0.02, F + 0.50)), 90, 0, -58)
    cone(0.024, 0.030, 0.22, (0.76, 0.04, F + 0.38), wood, None)
    ring(0.145, 0.018, (1, 1, 1), (0, 0, 0), wood, wheel)
    cone(0.034, 0.034, 0.04, (0, 0, 0), gold, wheel)
    for k in range(4):
        turned(cone(0.012, 0.012, 0.42, (0, 0, 0), wood, wheel), 90, 0, 45 * k)
    cone(0.050, 0.034, 1.70, (-0.06, 0.44, F + 0.84), wood, None)
    for z, w in ((1.42, 0.98), (0.74, 1.20)):
        turned(cone(0.024, 0.024, w, (-0.06, 0.40, F + z), wood, None), 0, 90)
    def cloth(width0, width1, z0, z1, mat, belly):
        rows, cols, verts, faces = 8, 10, [], []
        for r in range(rows + 1):
            t = r / rows
            w = width0 + (width1 - width0) * t
            for c in range(cols + 1):
                u = c / cols - 0.5
                verts.append((-0.06 + w * u, 0.38 - belly * math.sin(math.pi * t) * math.cos(math.pi * u), F + z1 + (z0 - z1) * t))
        for r in range(rows):
            for c in range(cols):
                a = r * (cols + 1) + c
                faces.append((a, a + cols + 1, a + cols + 2, a + 1))
        mesh = bpy.data.meshes.new("cloth")
        mesh.from_pydata(verts, [], faces)
        o = bpy.data.objects.new("cloth", mesh)
        bpy.context.collection.objects.link(o)
        o.modifiers.new("solid", "SOLIDIFY").thickness = 0.014
        for p in mesh.polygons:
            p.use_smooth = True
        mesh.materials.append(mat)
    cloth(0.92, 1.10, 0.78, 1.40, sail, 0.16)
    skull = empty("skull", (-0.06, 0.205, F + 1.12))
    ball((0.20, 0.05, 0.18), (0, 0, 0.02), black, skull)
    box((0.10, 0.05, 0.08), (0, 0, -0.080), 0.016, black, skull)
    for side in (-1, 1):
        ball((0.050, 0.03, 0.055), (side * 0.045, -0.022, 0.015), sail, skull)
        turned(box((0.36, 0.022, 0.034), (0, 0.004, -0.135), 0.012, black, skull), 0, side * 20)
    box((0.30, 0.012, 0.19), (0.12, 0.44, F + 1.70), 0.004, black, None)
    ball((0.075, 0.02, 0.070), (0.12, 0.430, F + 1.715), white, None)
    box((0.036, 0.02, 0.028), (0.12, 0.430, F + 1.675), 0.004, white, None)
    for x0, x1, y1 in ((-0.10, -0.98, 0.34), (-0.02, 0.90, 0.44)):
        for dy in (0, 0.10):
            arc([(x0, 0.44, F + 1.50), (x0 + (x1 - x0) * 0.33, 0.44, F + 1.02), (x0 + (x1 - x0) * 0.66, y1, F + 0.60), (x1, y1 - dy, F + 0.20)], 0.007, rope, None)
    turned(cone(0.030, 0.012, 0.52, (-1.16, 0.08, F + 0.14), wood, None), 0, -66)
    for y in (0.24,):
        gun = turned(empty("gun", (-0.76, y - 0.30, F + 0.12)), 0, 0, 26)
        turned(cone(0.075, 0.058, 0.38, (-0.02, 0, 0.055), dark, gun), 0, -82)
        ring(0.060, 0.014, (1, 1, 1), (-0.205, 0, 0.082), gold, gun).rotation_euler = (0, math.radians(-82), 0)
        box((0.26, 0.15, 0.07), (0.04, 0, -0.030), 0.012, wood, gun)
        for x in (-0.05, 0.12):
            for s2 in (-0.085, 0.085):
                turned(cone(0.046, 0.046, 0.03, (x, s2, -0.070), dark, gun), 90)
    for x, y, z in ((-0.90, -0.24, 0.045), (-0.98, -0.16, 0.045), (-0.94, -0.20, 0.115)):
        ball((0.082,) * 3, (x, y + 0.02, F + z), dark, None)
    for x, y, h in ((-0.66, 0.42, 0.30), (-0.84, 0.34, 0.26)):
        cone(0.115, 0.115, h, (x, y, F + h / 2), wood, None).scale = (1, 1, 1)
        for z in (0.25, 0.75):
            ring(0.117, 0.011, (1, 1, 1), (x, y, F + h * z), gold, None)
    bird = turned(empty("bird", (0.96, -0.20, F + 0.40)), 0, 0, 30)
    ball((0.12, 0.13, 0.20), (0, 0, 0), red, bird)
    ball((0.115,) * 3, (0, -0.02, 0.135), red, bird)
    turned(cone(0.030, 0.004, 0.075, (0, -0.090, 0.125), gold, bird), 110)
    for side in (-1, 1):
        ball((0.022,) * 3, (side * 0.045, -0.058, 0.155), dark, bird)
        ball((0.035, 0.10, 0.15), (side * 0.062, 0.015, -0.01), material("wing", (0.05, 0.35, 0.80), 0.6), bird)
    ball((0.36, 0.05, 0.36), (0.62, 1.30, 1.14), glow("sun", (1.0, 0.66, 0.18), 1.4), None)


def concert():
    floor, side, black, steel = material("floor", (0.12, 0.10, 0.16), 0.35, 0, 0.6), material("side", (0.06, 0.05, 0.09), 0.7), material("black", (0.022, 0.022, 0.030), 0.45, 0, 0.4), metal("steel", (0.55, 0.57, 0.64))
    red, cream, wood, gold = material("red", (0.80, 0.03, 0.07), 0.25, 0, 0.8), material("cream", (0.92, 0.89, 0.82), 0.6), material("wood", (0.55, 0.25, 0.08), 0.3, 0, 0.7), metal("gold", (1.0, 0.62, 0.12))
    tones = [glow("pink", (1.0, 0.08, 0.55), 2.1), glow("cyan", (0.05, 0.62, 1.0), 2.0), glow("amber", (1.0, 0.62, 0.10), 2.0), glow("violet", (0.50, 0.16, 1.0), 2.0)]
    box((2.30, 1.66, 0.16), (0, 0.10, F - 0.08), 0.03, floor, None)
    box((2.22, 1.58, 0.12), (0, 0.10, F - 0.20), 0.02, side, None)
    for k in range(13):
        ball((0.055,) * 3, (-1.08 + 0.18 * k, -0.735, F - 0.075), tones[k % 4], None)
    for x in (-1.04, 1.04):
        for z in range(9):
            for dx, dy in ((-0.045, -0.045), (0.045, -0.045), (-0.045, 0.045), (0.045, 0.045)):
                if z == 0:
                    cone(0.011, 0.011, 1.62, (x + dx, 0.80 + dy, F + 0.81), steel, None)
            turned(cone(0.007, 0.007, 0.20, (x, 0.755, F + 0.10 + 0.18 * z), steel, None), 0, 30 if z % 2 else -30)
    for dy, dz in ((-0.045, -0.045), (0.045, -0.045), (-0.045, 0.045), (0.045, 0.045)):
        turned(cone(0.011, 0.011, 2.18, (0, 0.80 + dy, F + 1.62 + dz), steel, None), 0, 90)
    for k in range(12):
        turned(cone(0.007, 0.007, 0.20, (-0.95 + 0.173 * k, 0.755, F + 1.62), steel, None), 0, 60 if k % 2 else -60)
    for k, x in enumerate((-0.72, -0.24, 0.24, 0.72)):
        lamp = turned(empty("spot", (x, 0.70, F + 1.50)), -24, 18 * (1 if x < 0 else -1) * (abs(x) / 0.72), 0)
        cone(0.075, 0.050, 0.15, (0, 0, 0), black, lamp)
        cone(0.066, 0.066, 0.012, (0, 0, -0.078), tones[k], lamp)
        beam = cone(0.20, 0.055, 0.62, (0, 0, -0.40), None or tones[k], lamp)
        m = bpy.data.materials.new("beam")
        m.use_nodes = True
        nodes = m.node_tree.nodes
        shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
        color = ((1.0, 0.20, 0.62), (0.15, 0.70, 1.0), (1.0, 0.70, 0.22), (0.58, 0.28, 1.0))[k]
        shader.inputs["Base Color"].default_value = (*color, 1)
        shader.inputs["Emission Color"].default_value = (*color, 1)
        shader.inputs["Emission Strength"].default_value = 0.9
        shader.inputs["Alpha"].default_value = 0.10
        beam.data.materials.clear()
        beam.data.materials.append(m)
        light((x * 0.9, 0.30, F + 1.15), 7, 0.3, color)
    screen = empty("screen", (0, 0.90, F + 0.92))
    box((1.50, 0.05, 0.86), (0, 0, 0), 0.02, black, screen)
    box((1.42, 0.02, 0.78), (0, -0.028, 0), 0.008, material("panel", (0.05, 0.03, 0.14), 0.4), screen)
    dice = random.Random(8)
    for k in range(17):
        h = 0.10 + 0.56 * abs(math.sin(0.55 * k + 0.6)) * dice.uniform(0.65, 1)
        box((0.052, 0.02, h), (-0.64 + 0.080 * k, -0.042, -0.36 + h / 2), 0.006, tones[(k // 5) % 4], screen)
    for x in (-0.92, 0.94):
        for z, r in ((0.19, 0.125), (0.56, 0.105)):
            box((0.36, 0.28, 0.36), (x, 0.40, F + z), 0.018, black, None)
            turned(cone(r, r * 0.72, 0.05, (x, 0.248, F + z), steel, None), 90)
            ball((r * 0.95, 0.05, r * 0.95), (x, 0.232, F + z), side, None)
    drum = turned(empty("drum", (-0.40, 0.54, F)), 0, 0, 12)
    turned(cone(0.185, 0.185, 0.20, (0, 0, 0.19), red, drum), 90)
    turned(cone(0.165, 0.165, 0.012, (0, -0.104, 0.19), cream, drum), 90)
    for x, z in ((-0.13, 0.43), (0.13, 0.43)):
        cone(0.085, 0.085, 0.12, (x, 0, z), red, drum)
        cone(0.082, 0.082, 0.012, (x, 0, z + 0.062), cream, drum)
    for x, z in ((-0.33, 0.62), (0.31, 0.66)):
        cone(0.010, 0.010, z, (x, 0.02, z / 2), steel, drum)
        turned(cone(0.125, 0.012, 0.022, (x, 0.02, z), gold, drum), 0, 9 if x < 0 else -9)
    guitar = turned(empty("guitar", (-0.80, -0.16, F + 0.20)), -12, -14, 14)
    for z, w, h in ((-0.05, 0.27, 0.25), (0.10, 0.205, 0.20)):
        ball((w, 0.075, h), (0, 0, z), red, guitar)
    box((0.040, 0.035, 0.44), (0, -0.012, 0.36), 0.006, wood, guitar)
    box((0.068, 0.035, 0.10), (0, -0.012, 0.61), 0.010, black, guitar)
    ball((0.17, 0.03, 0.16), (0.02, -0.034, 0.0), cream, guitar)
    for z in (-0.03, 0.05):
        box((0.10, 0.02, 0.022), (0, -0.050, z), 0.004, black, guitar)
    for k in range(4):
        cone(0.0018, 0.0018, 0.62, (-0.012 + 0.008 * k, -0.050, 0.26), steel, guitar)
    cone(0.095, 0.095, 0.018, (0.68, -0.38, F + 0.010), black, None)
    cone(0.010, 0.010, 0.78, (0.68, -0.38, F + 0.39), steel, None)
    mic = turned(empty("mic", (0.66, -0.40, F + 0.80)), 62, 0, -30)
    cone(0.018, 0.026, 0.13, (0, 0, 0), black, mic)
    ball((0.066, 0.066, 0.075), (0, 0, 0.085), steel, mic)
    note = glow("note", (1.0, 0.86, 0.35), 1.9)
    for x, z, size in ((-1.16, 1.86, 1.0), (1.18, 1.80, 0.9)):
        ball((0.075 * size, 0.03, 0.055 * size), (x, 0.7, F + z - 0.10), note, None)
        box((0.014, 0.02, 0.17 * size), (x + 0.031 * size, 0.7, F + z - 0.02), 0.003, note, None)
        turned(box((0.075 * size, 0.02, 0.026), (x + 0.062 * size, 0.7, F + z + 0.055), 0.003, note, None), 0, 22)


def candy():
    icing, cake, choco = material("icing", (1.0, 0.62, 0.78), 0.5, 0.2, 0.3), material("cake", (0.82, 0.52, 0.27), 0.85, 0.1), material("choco", (0.20, 0.075, 0.03), 0.35, 0, 0.6)
    white, red, mint, yellow = material("white", (0.98, 0.96, 0.94), 0.35, 0.1, 0.6), material("red", (0.92, 0.05, 0.12), 0.25, 0, 0.8), material("mint", (0.35, 0.90, 0.72), 0.35, 0.1, 0.6), material("yellow", (1.0, 0.78, 0.12), 0.35, 0.1, 0.6)
    violet, blue = material("violet", (0.66, 0.38, 0.95), 0.35, 0.1, 0.6), material("blue", (0.22, 0.62, 1.0), 0.3, 0.1, 0.7)
    tones = [red, yellow, mint, violet, blue, white]
    disc(icing, cake)
    dice = random.Random(14)
    for k in range(20):
        a = TAU * k / 20
        ball((0.20, 0.15, dice.uniform(0.13, 0.27)), (1.19 * math.cos(a), 0.06 + 0.955 * math.sin(a), F - 0.085), icing, None)
    for _ in range(60):
        a, r = dice.uniform(0, TAU), math.sqrt(dice.uniform(0.28, 0.92))
        turned(box((0.055, 0.017, 0.017), (1.16 * r * math.cos(a), 0.06 + 0.92 * r * math.sin(a), F + 0.008), 0.007, dice.choice(tones), None), 0, 0, dice.uniform(0, 180))
    house = turned(empty("house", (0.80, 0.42, F)), 0, 0, -24)
    box((0.66, 0.42, 0.50), (0, 0, 0.25), 0.030, cake, house)
    for side in (-1, 1):
        turned(box((0.52, 0.56, 0.060), (side * 0.185, 0, 0.665), 0.024, choco, house), 0, side * 42)
        for k in range(4):
            for j in range(3):
                ball((0.062, 0.062, 0.036), (side * (0.062 + 0.098 * k), -0.18 + 0.18 * j, 0.835 - 0.088 * k), tones[(k + 2 * j + (side > 0)) % 6], house)
    mesh = bpy.data.meshes.new("gable")
    mesh.from_pydata([(-0.32, -0.205, 0.49), (0.32, -0.205, 0.49), (0, -0.205, 0.80)], [], [(0, 1, 2)])
    gable = bpy.data.objects.new("gable", mesh)
    bpy.context.collection.objects.link(gable)
    mesh.materials.append(cake)
    gable.parent = house
    box((0.155, 0.03, 0.27), (0.02, -0.215, 0.135), 0.030, choco, house)
    ball((0.026,) * 3, (0.07, -0.236, 0.13), yellow, house)
    for x in (-0.20, 0.23):
        box((0.125, 0.03, 0.125), (x, -0.215, 0.30), 0.020, glow("window", (1.0, 0.85, 0.42), 1.3), house)
        for dx, dz, w, h in ((0, 0.066, 0.15, 0.018), (0, -0.066, 0.15, 0.018), (-0.066, 0, 0.018, 0.15), (0.066, 0, 0.018, 0.15)):
            box((w, 0.035, h), (x + dx, -0.218, 0.30 + dz), 0.006, white, house)
    for x in (-0.335, 0.335):
        cone(0.026, 0.026, 0.50, (x, -0.215, 0.25), white, house)
        for k in range(4):
            cone(0.0275, 0.0275, 0.055, (x, -0.215, 0.07 + 0.12 * k), red, house)
    for x, y, z, r, one, two in ((-0.92, 0.44, 0.98, 0.25, red, white), (-0.52, 0.76, 1.26, 0.22, violet, yellow), (-0.70, 0.12, 0.56, 0.155, mint, white)):
        cone(0.019, 0.019, z, (x, y, F + z / 2), white, None)
        turned(cone(r, r, 0.060, (x, y, F + z), one, None), 90)
        for k in range(26):
            t = k / 25
            ball((0.040 + 0.030 * t,) * 3, (x + 0.88 * r * t * math.cos(11 * t), y - 0.030, F + z + 0.88 * r * t * math.sin(11 * t)), two, None).scale[1] *= 0.45
    for x, y, size, tone in ((-0.96, -0.24, 1.0, mint), (0.98, -0.26, 0.9, violet)):
        cone(0.075 * size, 0.105 * size, 0.13 * size, (x, y, F + 0.065 * size), choco, None)
        for k in range(4):
            ball(((0.24 - 0.050 * k) * size, (0.24 - 0.050 * k) * size, 0.085 * size), (x, y, F + (0.155 + 0.058 * k) * size), tone, None)
        ball((0.070 * size,) * 3, (x, y, F + 0.385 * size), red, None)
    for x, y, tone, turn in ((-0.62, -0.52, red, 24), (0.66, -0.52, blue, -18), (0.86, -0.42, yellow, 40)):
        sweet = turned(empty("sweet", (x, y, F + 0.055)), 0, 0, turn)
        ball((0.13, 0.10, 0.10), (0, 0, 0), tone, sweet)
        for side in (-1, 1):
            turned(cone(0.012, 0.050, 0.065, (side * 0.085, 0, 0), white, sweet), 0, 90 * side)
    puff = material("floss", (1.0, 0.80, 0.90), 0.9, 0.2)
    for x, z in ((-0.12, 1.62), (0.98, 1.44)):
        for dx, r in ((-0.12, 0.17), (0.02, 0.24), (0.15, 0.16)):
            ball((r, 0.7 * r, 0.62 * r), (x + dx, 1.1, F + z), puff, None)


def mountain():
    snow, ice, rock = material("snow", (0.93, 0.95, 1.0), 0.75, 0.1), material("ice", (0.55, 0.70, 0.90), 0.5), material("rock", (0.30, 0.33, 0.43), 0.9)
    green, trunk, log, dark = material("pine", (0.05, 0.27, 0.16), 0.8), material("trunk", (0.24, 0.12, 0.06), 0.85), material("log", (0.46, 0.22, 0.09), 0.7), material("dark", (0.03, 0.03, 0.04), 0.5)
    red, blue, warm, steel = material("red", (0.88, 0.05, 0.08), 0.3, 0, 0.7), material("blue", (0.04, 0.30, 0.92), 0.3, 0, 0.7), glow("window", (1.0, 0.72, 0.26), 1.7), metal("steel", (0.62, 0.65, 0.72))
    disc(snow, ice)
    def peak(x, y, base, high, seed, cap=0.42):
        dice = random.Random(seed)
        levels, around, verts, faces = 7, 14, [], []
        for l in range(levels):
            t = l / levels
            for k in range(around):
                a = TAU * k / around
                r = base * (1 - t) ** 0.92 * dice.uniform(0.84, 1.14)
                verts.append((x + r * math.cos(a), y + 0.5 * r * math.sin(a), F + high * t * (1 + (dice.uniform(-0.04, 0.04) if l else 0))))
        verts.append((x, y, F + high))
        for l in range(levels - 1):
            for k in range(around):
                a, b = l * around + k, l * around + (k + 1) % around
                faces.append((a, b, b + around, a + around))
        for k in range(around):
            faces.append(((levels - 1) * around + k, (levels - 1) * around + (k + 1) % around, len(verts) - 1))
        mesh = bpy.data.meshes.new("peak")
        mesh.from_pydata(verts, [], faces)
        o = bpy.data.objects.new("peak", mesh)
        bpy.context.collection.objects.link(o)
        mesh.materials.append(rock)
        mesh.materials.append(snow)
        for p in mesh.polygons:
            p.material_index = 1 if p.center.z > F + high * (cap + 0.16 * math.sin(9 * math.atan2(p.center.y - y, p.center.x - x))) else 0
    peak(-0.52, 0.98, 0.62, 1.40, 3)
    peak(0.42, 1.02, 0.72, 1.66, 7)
    peak(1.02, 0.86, 0.40, 0.92, 9)
    peak(-1.04, 0.80, 0.36, 0.84, 12)
    for x, y, size in ((-1.02, 0.36, 0.80), (-0.70, 0.62, 0.92), (1.10, 0.44, 0.66), (0.16, 0.72, 0.72)):
        pine(x, y, size, green, trunk, snow)
    hut = turned(empty("hut", (0.74, 0.36, F)), 0, 0, -22)
    for k in range(5):
        for y in (-0.16, 0.16):
            turned(cone(0.036, 0.036, 0.54, (0, y, 0.035 + 0.066 * k), log, hut), 0, 90)
        for x in (-0.22, 0.22):
            turned(cone(0.036, 0.036, 0.40, (x, 0, 0.035 + 0.066 * k), log, hut), 90)
    for side in (-1, 1):
        turned(box((0.62, 0.30, 0.040), (0, side * 0.120, 0.455), 0.010, trunk, hut), side * -40)
        turned(box((0.64, 0.31, 0.050), (0, side * 0.122, 0.492), 0.022, snow, hut), side * -40)
    box((0.12, 0.03, 0.22), (-0.10, -0.196, 0.12), 0.008, dark, hut)
    box((0.12, 0.03, 0.10), (0.11, -0.196, 0.20), 0.008, warm, hut)
    box((0.080, 0.080, 0.22), (0.17, 0.07, 0.60), 0.008, rock, hut)
    smoke = material("smoke", (0.82, 0.85, 0.92), 0.95, 0.2)
    for k in range(4):
        ball((0.070 + 0.030 * k,) * 3, (0.83 + 0.030 * k, 0.42, F + 0.80 + 0.105 * k), smoke, None)
    for dx in (-0.045, 0.045):
        ski = turned(empty("ski", (-0.86 + dx, -0.14, F + 0.36)), -8, 6 * (1 if dx > 0 else -1), 0)
        box((0.058, 0.018, 0.72), (0, 0, 0), 0.008, red, ski)
        turned(box((0.058, 0.018, 0.10), (0, -0.018, 0.395), 0.008, red, ski), 24)
        box((0.050, 0.05, 0.10), (0, -0.026, -0.04), 0.010, dark, ski)
    for x, lean in ((-1.04, 9), (-0.68, -9)):
        pole = turned(empty("pole", (x, -0.18, F + 0.30)), 0, lean)
        cone(0.009, 0.009, 0.62, (0, 0, 0), steel, pole)
        cone(0.017, 0.017, 0.11, (0, 0, 0.30), blue, pole)
        ring(0.034, 0.006, (1, 1, 1), (0, 0, -0.24), dark, pole)
    sled = turned(empty("sled", (0.74, -0.42, F)), 0, 0, 24)
    for k in range(4):
        box((0.42, 0.040, 0.018), (0, -0.080 + 0.053 * k, 0.105), 0.006, log, sled)
    for y in (-0.085, 0.085):
        arc([(0.22, y, 0.020), (-0.08, y, 0.016), (-0.24, y, 0.012), (-0.27, y, 0.125)], 0.013, red, sled)
        for x in (-0.12, 0.13):
            cone(0.011, 0.011, 0.085, (x, y, 0.058), red, sled)
    dice = random.Random(2)
    for _ in range(18):
        r = dice.uniform(0.020, 0.040)
        ball((r,) * 3, (dice.uniform(-1.2, 1.2), dice.uniform(0.1, 0.7), F + dice.uniform(0.7, 1.8)), snow, None)


def city():
    roof, edge, brick = material("roof", (0.17, 0.17, 0.23), 0.9), material("edge", (0.30, 0.29, 0.38), 0.85), material("brick", (0.34, 0.13, 0.12), 0.85)
    dark, steel, wood = material("dark", (0.03, 0.03, 0.045), 0.5, 0, 0.3), metal("steel", (0.48, 0.52, 0.60)), material("wood", (0.42, 0.21, 0.10), 0.7)
    pink, cyan, warm, violet = glow("pink", (1.0, 0.10, 0.52), 2.1), glow("cyan", (0.06, 0.70, 1.0), 2.0), glow("warm", (1.0, 0.76, 0.32), 1.4), glow("violet", (0.55, 0.20, 1.0), 1.9)
    box((2.26, 1.62, 0.10), (0, 0.08, F - 0.05), 0.010, roof, None)
    box((2.22, 1.58, 0.30), (0, 0.08, F - 0.22), 0.010, brick, None)
    for y in (-0.70, 0.86):
        box((2.32, 0.085, 0.12 if y < 0 else 0.20), (0, y, F + (0.00 if y < 0 else 0.04)), 0.010, edge, None)
    for x in (-1.12, 1.12):
        box((0.085, 1.60, 0.14), (x, 0.08, F + 0.01), 0.010, edge, None)
    dice = random.Random(21)
    towers = [material("tower" + str(k), c, 0.6, 0, 0.2) for k, c in enumerate(((0.085, 0.095, 0.20), (0.13, 0.085, 0.22), (0.070, 0.12, 0.21)))]
    for k, (x, w, high, y) in enumerate(((-1.02, 0.30, 1.16, 1.20), (-0.70, 0.30, 1.58, 1.32), (-0.36, 0.34, 1.02, 1.16), (0.02, 0.32, 1.76, 1.34), (0.36, 0.30, 1.22, 1.18), (0.70, 0.34, 1.52, 1.30), (1.04, 0.28, 0.98, 1.16))):
        box((w, 0.24, high + 0.3), (x, y, F - 0.3 + (high + 0.3) / 2), 0.008, towers[k % 3], None)
        for row in range(int(high / 0.105)):
            for c in range(4):
                if dice.random() < 0.58:
                    box((0.042, 0.012, 0.055), (x - 0.375 * w + 0.25 * w * c, y - 0.122, F + 0.10 + 0.105 * row), 0.002, dice.choice((warm, warm, warm, cyan, pink)), None)
        if k in (1, 3, 5):
            cone(0.010, 0.004, 0.24, (x, y, F + high + 0.11), steel, None)
            ball((0.032,) * 3, (x, y, F + high + 0.24), glow("beacon", (1.0, 0.10, 0.10), 2.2), None)
    sign = turned(empty("sign", (-0.74, 0.66, F + 0.88)), 0, 0, 8)
    box((0.66, 0.06, 0.42), (0, 0.02, 0), 0.016, dark, sign)
    for x in (-0.24, 0.24):
        cone(0.017, 0.017, 0.72, (x, 0.05, -0.54), steel, sign)
    for dz, tone, w in ((0.170, cyan, 0.60), (-0.170, cyan, 0.60)):
        box((w, 0.02, 0.018), (0, -0.024, dz), 0.004, tone, sign)
    for dx in (-0.300, 0.300):
        box((0.018, 0.02, 0.35), (dx, -0.024, 0), 0.004, cyan, sign)
    for side in (-1, 1):
        arc([(-0.10, -0.03, -0.115), (-0.10 + side * 0.17, -0.03, 0.02), (-0.10 + side * 0.13, -0.03, 0.165), (-0.10, -0.03, 0.055)], 0.018, pink, sign)
    star_ = empty("bolt", (0.17, -0.03, 0))
    star_.parent = sign
    arc([(0.035, 0, 0.11), (-0.035, 0, 0.0), (0.045, 0, 0.0), (-0.025, 0, -0.11)], 0.017, violet, star_)
    tank = empty("tank", (0.74, 0.56, F))
    for sx in (-1, 1):
        for sy in (-1, 1):
            cone(0.017, 0.017, 0.46, (sx * 0.15, sy * 0.12, 0.23), steel, tank)
    turned(cone(0.010, 0.010, 0.46, (0, -0.12, 0.24), steel, tank), 0, 40)
    turned(cone(0.010, 0.010, 0.46, (0, -0.12, 0.24), steel, tank), 0, -40)
    cone(0.235, 0.225, 0.40, (0, 0, 0.66), wood, tank)
    for z in (0.52, 0.66, 0.80):
        ring(0.232, 0.010, (1, 1, 1), (0, 0, z), steel, tank)
    cone(0.255, 0.012, 0.18, (0, 0, 0.945), dark, tank)
    fan = turned(empty("fan", (-0.84, -0.20, F)), 0, 0, 16)
    box((0.36, 0.30, 0.24), (0, 0, 0.12), 0.014, steel, fan)
    turned(ring(0.095, 0.012, (1, 1, 1), (0, -0.152, 0.125), dark, fan), 90)
    for k in range(4):
        turned(box((0.17, 0.010, 0.036), (0, -0.152, 0.125), 0.004, dark, fan), 0, 45 * k + 10)
    chair = turned(empty("chair", (0.80, -0.28, F)), 0, 0, -28)
    box((0.30, 0.28, 0.12), (0, 0, 0.10), 0.030, violet if False else material("seat", (0.62, 0.10, 0.42), 0.8), chair)
    box((0.30, 0.09, 0.30), (0, 0.14, 0.24), 0.030, material("seat2", (0.62, 0.10, 0.42), 0.8), chair)
    for x in (-0.165, 0.165):
        box((0.065, 0.30, 0.20), (x, 0.01, 0.13), 0.024, material("arm", (0.50, 0.07, 0.34), 0.8), chair)
    for k in range(13):
        t = k / 12
        x = -1.02 + 2.04 * t
        z = F + 1.34 - 0.62 * t * (1 - t)
        ball((0.050,) * 3, (x, 0.40, z), (warm, pink, cyan)[k % 3], None)
    arc([(-1.06, 0.40, F + 1.38), (-0.36, 0.40, F + 1.18), (0.36, 0.40, F + 1.18), (1.06, 0.40, F + 1.38)], 0.006, dark, None)
    for x in (-1.06, 1.06):
        cone(0.014, 0.014, 1.38, (x, 0.40, F + 0.69), steel, None)
    ball((0.34, 0.05, 0.34), (-0.28, 1.60, 1.30), glow("moon", (0.92, 0.92, 1.0), 1.2), None)
    light((-0.6, 0.30, F + 0.90), 5, 0.4, (1.0, 0.20, 0.60))
    light((0.5, 0.10, F + 1.10), 6, 0.6, (0.40, 0.60, 1.0))


def main():
    out, size, name = sys.argv[sys.argv.index("--") + 1:]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.preferences.addon_enable(module="cycles")
    scene = setup(int(size))
    scene.camera.data.lens = LENS
    scene.camera.data.shift_y = 0.045
    {f.__name__: f for f in (room, beach, space, camp, christmas, japan, race, ocean, castle, halloween, pirate, concert, candy, mountain, city)}[name.replace("flat-", "")]()
    if name.startswith("flat-"):
        for o in bpy.data.objects:
            o.hide_render = o.hide_render or bool(getattr(o, "active_material", None) and o.active_material.name.startswith("beam") and o.parent and o.parent.name.startswith("spot"))
        flatten(SimpleNamespace(), scene)
    scene.render.filepath = os.path.join(out, name + ".png")
    bpy.ops.render.render(write_still=True)


main()

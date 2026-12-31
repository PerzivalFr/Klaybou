import math
import os
import random
import sys

import bpy

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
from claude3d import FLOOR, TAU, Character, arc, ball, blink, box, cone, empty, glow, light, material, ring, setup, smooth
from standin import STANDINS

FRAMES = 60
POSTER = 14


def metal(name, color, amount=0.55):
    m = material(name, color, 0.22, 0, 1)
    m.node_tree.nodes["Principled BSDF"].inputs["Metallic"].default_value = amount
    return m


def grow(o, amount):
    if "size" not in o:
        o["size"] = tuple(o.scale)
    o.scale = [max(amount, 0.001) * v for v in o["size"]]


def wave(t, times=1, shift=0.0):
    return math.sin(TAU * (times * t + shift))


class Stage:
    def __init__(self, scene):
        self.scene = scene
        self.hero = STANDINS.get(os.environ.get("HERO"), Character)()
        self.gold = metal("coin", (1.0, 0.56, 0.06))
        self.amber = metal("amber", (0.85, 0.36, 0.02))
        self.velvet = material("velvet", (0.50, 0.008, 0.03), 0.7)
        self.ruby = material("gem", (0.80, 0.01, 0.06), 0.15, 0, 1)
        self.wood = material("desk", (0.30, 0.13, 0.05), 0.5, 0, 0.3)
        self.dark = material("shell-dark", (0.03, 0.03, 0.04), 0.3, 0, 0.6)
        self.pale = material("pale", (0.86, 0.85, 0.82), 0.5, 0, 0.3)
        self.leaf = material("leaf", (0.10, 0.50, 0.08), 0.5, 0.1, 0.3)
        self.spark = glow("spark", (1.0, 0.86, 0.45), 2.0)
        self.model = None
        self.sparks = []

    def zoom(self, factor, down=0.0):
        self.scene.camera.data.lens = 85 * factor
        self.scene.camera.data.shift_y = -down

    def wear(self, *names):
        for name in names:
            for part in self.hero.worn[name]:
                part.hide_render = False

    def pose(self, legs=None, **pose):
        self.hero.pose(**pose)
        for k, hip in enumerate(self.hero.legs):
            hip.rotation_euler = (math.radians(legs[k]), 0, 0) if legs else hip.rotation_euler
        if legs:
            self.hero.step(legs)

    def coin(self, location, turn=(0, 0, 0), size=1.0, parent=None):
        if self.model is None:
            face = cone(0.12, 0.12, 0.036, (0, 0, -9), self.gold, None)
            edge = ring(0.108, 0.018, (1, 1, 1.25), (0, 0, 0), self.amber, face)
            self.model = (face.data, edge.data, tuple(edge.scale))
        face_data, edge_data, scale = self.model
        o = bpy.data.objects.new("coin", face_data)
        rim = bpy.data.objects.new("rim", edge_data)
        for part in (o, rim):
            bpy.context.collection.objects.link(part)
        rim.parent = o
        rim.scale = scale
        o.parent = parent
        o.location = location
        o.rotation_euler = turn
        o.scale = (size,) * 3
        return o

    def heap(self, x, y, radius, height, count, seed, floor=FLOOR):
        dice = random.Random(seed)
        core = ball((2 * radius * 0.86, 2 * radius * 0.86, 2 * height * 0.84), (x, y, floor), self.amber, None)
        for v in core.data.vertices:
            v.co.z = max(v.co.z, 0)
        for _ in range(count):
            a, r = dice.uniform(0, TAU), math.sqrt(dice.random())
            z = floor + height * math.sqrt(max(0, 1 - r * r)) * 0.92 + 0.02
            self.coin((x + radius * r * math.cos(a), y + radius * r * math.sin(a), z), (dice.uniform(-0.75, 0.75), dice.uniform(-0.75, 0.75), 0))

    def stack(self, x, y, count, seed, floor=FLOOR):
        dice = random.Random(seed)
        for k in range(count):
            self.coin((x + dice.uniform(-0.012, 0.012), y + dice.uniform(-0.012, 0.012), floor + 0.022 + 0.044 * k), (0, 0, dice.uniform(0, 3)))

    def twinkle(self, places):
        for x, y, z, phase, size in places:
            star = empty("star", (x, y, z))
            for turn in (0, math.pi / 2):
                ray = ball((0.035, 0.035, 0.26), (0, 0, 0), self.spark, star)
                ray.rotation_euler = (0, turn, 0)
            self.sparks.append((star, phase, size))

    def shimmer(self, t):
        for star, phase, size in self.sparks:
            life = max(0.0, wave(t, 1, phase))
            star.scale = (max(size * life, 0.001),) * 3
            star.rotation_euler = (0, 0.6 * life, math.radians(-16))

    def grip(self, side):
        paw = empty("paw", (side * 0.34, -0.05, 0), self.hero.arms[0 if side < 0 else 1])
        paw.rotation_euler = (0, math.radians(side * self.hero.flare[side > 0]), 0)
        return empty("grip", (0, 0, 0), paw)

    def headband(self, mat):
        self.hero.band(mat)


def sprout(s):
    s.zoom(1.05)
    plant = empty("plant", (0, 0, 0.32), s.hero.body)
    arc([(0, 0, 0), (0.02, 0, 0.09), (-0.02, 0, 0.18), (0, 0, 0.27)], 0.024, s.leaf, plant)
    leaves = []
    for side in (-1, 1):
        stem = empty("stem", (0, 0, 0.25), plant)
        ball((0.27, 0.13, 0.055), (side * 0.13, 0, 0), s.leaf, stem)
        leaves.append((stem, side))
    friend = s.coin((0.72, -0.18, FLOOR + 0.13), (math.pi / 2, 0, math.radians(-16)), 1.05)
    s.twinkle([(0.80, -0.30, FLOOR + 0.30, 0.1, 0.55)])

    def frame(i, t):
        s.pose(scale=0.66, squash=1 + 0.03 * wave(t, 2), tilt=4 * wave(t), turn=6, left=-10 + 8 * wave(t, 2), right=-10 - 8 * wave(t, 2), eyes=blink(i, 20))
        plant.rotation_euler = (0, math.radians(10 * wave(t, 1, -0.12)), 0)
        for stem, side in leaves:
            stem.rotation_euler = (0, math.radians(side * (-24 + 10 * wave(t, 2))), 0)
        friend.rotation_euler[1] = 0.12 * wave(t)
    return frame


def balance(s):
    s.zoom(0.98)
    wheel = empty("wheel", (0.05, 0, FLOOR + 0.40))
    wheel.rotation_euler = (0, 0, math.radians(-14))
    disc = empty("disc", (0, 0, 0), wheel)
    for shape in (cone(0.40, 0.40, 0.13, (0, 0, 0), s.gold, disc), ring(0.37, 0.05, (1, 1, 1.6), (0, 0, 0), s.amber, disc)):
        shape.rotation_euler = (math.pi / 2, 0, 0)
    for k in range(5):
        a = TAU * k / 5
        dot = ball((0.11, 0.06, 0.11), (0.21 * math.cos(a), -0.07, 0.21 * math.sin(a)), s.amber, disc)
        dot.rotation_euler = (0, -a, 0)
    ball((0.17, 0.07, 0.17), (0, -0.07, 0), s.amber, disc)
    s.twinkle([(0.42, -0.2, 0.12, 0.0, 0.6), (-0.36, -0.2, -0.32, 0.5, 0.5)])

    def frame(i, t):
        step = 24 * wave(t, 2)
        s.pose(legs=[step, -step, step, -step], lift=0.80 + 0.012 * abs(wave(t, 2)), scale=0.56, slide=0.05 + 0.03 * wave(t), tilt=8 * wave(t), left=20 + 26 * wave(t), right=20 - 26 * wave(t), smile=False, eyes=blink(i, 9))
        disc.rotation_euler = (0, TAU * t / 5, 0)
    return frame


def coffee(s):
    s.zoom(0.98)
    grip = s.grip(1)
    cup = empty("cup", (0.05, -0.12, 0.10), grip)
    cone(0.12, 0.135, 0.26, (0, 0, 0), s.pale, cup)
    cone(0.118, 0.118, 0.01, (0, 0, 0.132), s.wood, cup)
    handle = ring(0.075, 0.022, (1, 1, 1), (0.15, 0, 0), s.pale, cup)
    handle.rotation_euler = (math.pi / 2, 0, 0)
    steam = [ball((0.075, 0.05, 0.075), (0, 0, 0), glow("steam", (0.8, 0.86, 0.95), 0.5), cup) for _ in range(5)]

    def frame(i, t):
        raise_ = 26 + 9 * wave(t)
        s.pose(right=raise_, left=-12 + 6 * wave(t), tilt=-2 + 3 * wave(t), turn=5, squash=1 + 0.018 * wave(t, 2), smile=True)
        grip.rotation_euler = (0, math.radians(raise_), 0)
        for k, puff in enumerate(steam):
            life = (t + k / 5) % 1
            puff.location = (0.05 * math.sin(TAU * life + k), 0, 0.18 + 0.40 * life)
            grow(puff, math.sin(math.pi * life))
    return frame


def jog(s):
    s.zoom(0.98)
    s.headband(material("band", (0.75, 0.01, 0.03), 0.7))
    sweat = [ball((0.05, 0.05, 0.08), (0, 0, 0), material("sweat", (0.25, 0.60, 1.0), 0.05, 0, 1), None) for _ in range(3)]
    dust = [ball((0.17, 0.17, 0.15), (0, 0, 0), material("dust", (0.70, 0.62, 0.52), 0.9), None) for _ in range(4)]

    def frame(i, t):
        stride = 46 * wave(t, 2)
        s.pose(legs=[stride, -stride, -stride, stride], spin=-24, lift=0.10 * abs(wave(t, 2)), squash=1 + 0.06 * wave(t, 4, -0.12), left=8 + 34 * wave(t, 2), right=8 - 34 * wave(t, 2), tilt=-6, recline=-6, smile=True)
        for k, drop in enumerate(sweat):
            life = (2 * t + k / 3) % 1
            drop.location = (0.50 + 0.38 * life, 0.05 - 0.1 * k, 0.32 + 0.42 * life - 0.72 * life * life)
            grow(drop, math.sin(math.pi * life))
        for k, puff in enumerate(dust):
            life = (2 * t + k / 4) % 1
            puff.location = (0.34 + 0.62 * life, 0.12, FLOOR + 0.05 + 0.16 * life)
            grow(puff, math.sin(math.pi * life) ** 0.7 * (0.5 + 0.6 * life))
    return frame


def table(s):
    box((1.86, 0.62, 0.075), (0, -0.62, -0.21), 0.03, s.wood, None)
    for x in (-0.82, 0.82):
        box((0.10, 0.50, 0.28), (x, -0.60, -0.38), 0.03, s.wood, None)


def paper(s, count):
    sheets, dice = [], random.Random(3)
    for k in range(count):
        sheet = box((0.19, 0.012, 0.25), (0, 0, 0), 0.004, s.pale, None)
        sheets.append((sheet, k / count, dice.uniform(-0.75, 0.75), dice.uniform(-2, 2)))
    return sheets


def flutter(sheets, t, base=-0.05):
    for sheet, phase, side, turn in sheets:
        life = (t + phase) % 1
        sheet.location = (side * (0.75 + 0.45 * life), 0.25, base + 1.25 * life - 0.30 * life * life)
        sheet.rotation_euler = (1.4 * math.sin(TAU * life + phase), turn * life * 2, 0.8 * math.sin(TAU * life))
        sheet.scale = (max(min(1, 5 * life, 6 * (1 - life)), 0.001),) * 3


def desk(s):
    s.zoom(0.77)
    table(s)
    glowing = glow("screen", (0.10, 0.55, 1.0), 1.5)
    for x, turn in ((-0.70, 34), (0.70, -34)):
        screen = empty("screen", (x, -0.60, 0.17), None)
        screen.rotation_euler = (0, 0, math.radians(turn))
        box((0.56, 0.05, 0.38), (0, 0, 0.02), 0.022, s.dark, screen)
        box((0.50, 0.02, 0.32), (0, 0.03, 0.02), 0.008, glowing, screen)
        box((0.07, 0.05, 0.22), (0, 0, -0.24), 0.015, s.dark, screen)
        box((0.24, 0.16, 0.03), (0, 0, -0.33), 0.01, s.dark, screen)
        ball((0.10, 0.02, 0.10), (0, -0.03, 0.02), glowing, screen)
    keys = box((0.62, 0.22, 0.045), (0, -0.68, -0.15), 0.015, s.dark, None)
    caps = [box((0.05, 0.045, 0.03), (-0.24 + 0.08 * (k % 7), -0.74 + 0.065 * (k // 7), -0.12), 0.01, s.pale if k % 5 else glowing, None) for k in range(21)]
    cone(0.075, 0.085, 0.16, (0.44, -0.82, -0.09), s.velvet, None)
    sheets = paper(s, 5)
    light((0, -0.9, 0.25), 7, 0.6, (0.35, 0.65, 1))

    def frame(i, t):
        s.pose(lift=0.20, left=-20 + 22 * wave(t, 5), right=-20 - 22 * wave(t, 5), bob=0.014 * abs(wave(t, 5)), tilt=2 * wave(t, 5), turn=15 * wave(t), eyes=blink(i, 14) * 0.85, prop="headphones")
        for k, cap in enumerate(caps):
            cap.location.z = -0.12 - 0.014 * max(0, wave(t, 5, k * 0.37))
        flutter(sheets, t)
    return frame


def blaze(s):
    s.zoom(0.77)
    table(s)
    logo = glow("logo", (1.0, 0.45, 0.12), 2.0)
    lid = box((0.74, 0.045, 0.36), (0, -0.70, 0.0), 0.02, material("alu", (0.40, 0.42, 0.46), 0.3, 0, 0.6), None)
    lid.rotation_euler = (math.radians(8), 0, 0)
    ball((0.11, 0.03, 0.11), (0, -0.735, 0.0), logo, None)
    box((0.74, 0.34, 0.035), (0, -0.52, -0.155), 0.012, s.dark, None)
    tones = [glow("flame-red", (1.0, 0.10, 0.01), 1.3), glow("flame", (1.0, 0.36, 0.02), 1.6), glow("flame-core", (1.0, 0.78, 0.16), 1.9)]
    flames, dice = [], random.Random(5)
    for k in range(15):
        core = k >= 9
        x = -0.40 + 0.10 * k if not core else -0.29 + 0.115 * (k - 9)
        fire = empty("fire", (x, -0.14 if core else 0.03, 0.29), s.hero.body)
        tall = (0.62 if not core else 0.36) * (1 - 1.1 * x * x)
        tone = tones[2] if core else tones[k % 2]
        ball((0.21 if not core else 0.14, 0.18 if not core else 0.12, tall * 0.55), (0, 0, tall * 0.18), tone, fire)
        cone(0.088 if not core else 0.058, 0.004, tall * 0.66, (0, 0, tall * 0.60), tone, fire)
        flames.append((fire, dice.random(), dice.choice((2, 3))))
    embers = [ball((0.045, 0.045, 0.045), (0, 0, 0), tones[1 + k % 2], None) for k in range(9)]
    smoke = [ball((0.17, 0.14, 0.16), (0, 0, 0), material("smoke", (0.20, 0.20, 0.22), 1), None) for _ in range(4)]
    light((0, -0.3, 1.0), 9, 0.5, (1, 0.45, 0.1))

    def frame(i, t):
        s.pose(lift=0.17, left=-24 + 26 * wave(t, 6), right=-24 - 26 * wave(t, 6), bob=0.016 * abs(wave(t, 6)), tilt=2.5 * wave(t, 6), slide=0.008 * wave(t, 9), eyes=0.62)
        for fire, phase, speed in flames:
            fire.scale = (1 + 0.10 * wave(t, speed, phase), 1, 0.92 + 0.24 * wave(t, speed, phase + 0.3))
            fire.rotation_euler = (0, math.radians(9 * wave(t, speed, phase + 0.6)), 0)
        for k, ember in enumerate(embers):
            life = (2 * t + k / 9) % 1
            ember.location = (-0.42 + 0.105 * k + 0.08 * math.sin(TAU * life + k), 0, 0.75 + 0.55 * life)
            grow(ember, 1 - life)
        for k, puff in enumerate(smoke):
            life = (t + k / 4) % 1
            puff.location = (0.62 + 0.10 * math.sin(3 * life + k), -0.55, -0.10 + 0.62 * life)
            grow(puff, math.sin(math.pi * life) ** 0.8 * (0.4 + 0.7 * life))
    return frame


def piggy(s):
    s.zoom(0.78, 0.03)
    slot = box((0.34, 0.10, 0.02), (0, -0.02, 0.334), 0.006, s.dark, s.hero.body)
    falling = [s.coin((0, 0, 0)) for _ in range(3)]
    s.stack(-0.92, -0.10, 6, 1)
    s.stack(0.94, 0.05, 9, 2)
    s.stack(0.74, -0.34, 3, 3)
    s.coin((-0.72, -0.42, FLOOR + 0.03), (0.12, 0, 0))
    s.twinkle([(0.94, -0.12, -0.10, 0.0, 0.7), (-0.92, -0.2, -0.22, 0.4, 0.6)])

    def frame(i, t):
        beat = (3 * t + 0.10) % 1
        gulp = smooth(beat / 0.22) * math.exp(-4.5 * max(0, beat - 0.12)) * (1 - smooth((beat - 0.75) / 0.25))
        s.pose(scale=0.98, squash=0.94 - 0.05 * gulp, left=-2 + 16 * gulp, right=-2 + 16 * gulp, smile=True)
        s.hero.fatten(1.42 + 0.05 * gulp, 1.36 + 0.05 * gulp, 1.20)
        for part, side in zip(s.hero.legs, (-1, -1, 1, 1)):
            part.scale = (1.3, 1.3, 1)
        top = s.hero.root.location.z + (0.56 + 0.334 * 1.20) * 0.98 * (0.94 - 0.05 * gulp)
        for k, piece in enumerate(falling):
            life = (t + k / 3) % 1
            piece.location = (0, -0.02, top + 0.10 + 0.95 * (1 - life ** 1.5) - 0.24)
            piece.rotation_euler = (math.pi / 2, 0, 2 * TAU * (1 - life) if life < 0.7 else 2 * TAU * 0.3 * (1 - smooth((life - 0.7) / 0.18)))
            for part in (piece, *piece.children):
                part.hide_render = piece.location.z < top - 0.10
    return frame


def strong(s):
    s.zoom(0.86)
    s.headband(s.gold)
    clay = s.hero.arms[0].children[0].active_material
    muscles = []
    for side in (-1, 1):
        shoulder = empty("arm", (side * 0.50, -0.03, 0.02), s.hero.chest)
        ball((0.36, 0.33, 0.33), (side * 0.03, 0, 0.02), clay, shoulder)
        box((0.42, 0.23, 0.23), (side * 0.22, 0, 0), 0.10, clay, shoulder)
        bicep = ball((0.33, 0.28, 0.30), (side * 0.21, -0.01, 0.10), clay, shoulder)
        fore = empty("fore", (side * 0.41, 0, 0.0), shoulder)
        box((0.23, 0.22, 0.44), (0, 0, 0.17), 0.10, clay, fore)
        ball((0.27, 0.26, 0.25), (0, 0, 0.40), clay, fore)
        muscles.append((shoulder, bicep, fore, side))
    s.stack(-0.86, 0.35, 5, 1)
    s.stack(0.88, 0.35, 7, 2)
    s.twinkle([(-0.80, -0.25, 0.42, 0.05, 0.8), (0.86, -0.25, 0.38, 0.55, 0.8)])

    def frame(i, t):
        flex = 0.5 + 0.5 * wave(t, 2, -0.25)
        s.pose(squash=1.02 + 0.03 * flex, tilt=5 * wave(t), eyes=0.7, lift=0.0)
        s.hero.swell(1.0 + 0.04 * flex, 1.0, 1.05)
        for shoulder, bicep, fore, side in muscles:
            shoulder.rotation_euler = (0, math.radians(-side * (6 + 10 * flex)), 0)
            bicep.scale = tuple(v * (0.92 + 0.36 * flex) for v in (0.33, 0.28, 0.30))
            fore.rotation_euler = (0, math.radians(-side * (4 + 24 * flex)), 0)
        s.hero.bare()
    return frame


def seat(s, parent=None, floor=0.0):
    chair = empty("chair", (0, 0, FLOOR + floor), parent)
    box((1.12, 0.86, 0.34), (0, 0.04, 0.20), 0.05, s.gold, chair)
    box((0.86, 0.70, 0.12), (0, -0.03, 0.40), 0.05, s.velvet, chair)
    box((1.10, 0.15, 1.20), (0, 0.46, 0.80), 0.06, s.gold, chair)
    box((0.86, 0.06, 0.94), (0, 0.37, 0.86), 0.04, s.velvet, chair)
    crest = cone(0.42, 0.10, 0.24, (0, 0.46, 1.49), s.gold, chair)
    crest.scale = (1, 0.24, 1)
    ball((0.19, 0.13, 0.19), (0, 0.38, 1.46), s.ruby, chair)
    ball((0.15, 0.15, 0.15), (0, 0.46, 1.66), s.gold, chair)
    for side in (-1, 1):
        cone(0.075, 0.075, 1.36, (side * 0.58, 0.46, 0.74), s.amber, chair)
        ball((0.21, 0.21, 0.21), (side * 0.58, 0.46, 1.47), s.gold, chair)
        box((0.17, 0.74, 0.11), (side * 0.60, 0.02, 0.72), 0.045, s.gold, chair)
        cone(0.065, 0.065, 0.62, (side * 0.60, -0.30, 0.38), s.amber, chair)
        ball((0.19, 0.19, 0.19), (side * 0.60, -0.36, 0.76), s.gold, chair)
        ball((0.075, 0.075, 0.075), (side * 0.60, -0.455, 0.77), s.ruby, chair)
        for k in range(3):
            ball((0.05, 0.03, 0.05), (side * 0.48, 0.375, 0.62 + 0.26 * k), s.spark, chair)
    return chair


def scepter(s):
    grip = s.grip(1)
    staff = empty("staff", (0.02, -0.10, 0), grip)
    cone(0.026, 0.026, 0.92, (0, 0, 0.06), s.amber, staff)
    ball((0.17, 0.17, 0.17), (0, 0, 0.55), s.ruby, staff)
    ring(0.085, 0.022, (1, 1, 1), (0, 0, 0.50), s.gold, staff)
    return grip


def reign(s, grip, i, t, lift):
    kick = 14 * wave(t)
    right = 10 + 7 * max(0, wave(t, 2))
    s.pose(legs=[-72 + kick, -72 - kick, -72 + kick, -72 - kick], scale=0.92, lift=lift, depth=-0.10, left=-14 + 4 * wave(t), right=right, tilt=2.5 * wave(t), turn=7 * wave(t, 1, 0.2), squash=1 + 0.015 * wave(t, 2), eyes=blink(i, 17) * 0.86)
    grip.rotation_euler = (0, math.radians(right), 0)


def throne(s):
    s.zoom(0.635, -0.03)
    seat(s)
    s.wear("crown")
    grip = scepter(s)
    s.heap(-0.98, -0.12, 0.42, 0.40, 95, 11)
    s.heap(1.02, -0.02, 0.44, 0.52, 105, 12)
    s.heap(0.66, -0.62, 0.24, 0.14, 26, 13)
    box((0.80, 0.80, 0.03), (0, -0.70, FLOOR + 0.015), 0.012, s.velvet, None)
    s.twinkle([(-0.95, -0.55, 0.02, 0.0, 0.8), (1.0, -0.5, 0.16, 0.35, 0.8), (0.58, 0.2, 1.10, 0.65, 0.8), (-0.60, 0.2, 1.06, 0.2, 0.6)])
    return lambda i, t: reign(s, grip, i, t, 0.29)


def vault(s):
    s.zoom(0.76, -0.01)
    s.heap(0, 0.10, 1.12, 0.52, 430, 21)
    s.heap(-0.72, 0.42, 0.46, 0.66, 90, 22)
    s.heap(0.78, 0.40, 0.44, 0.74, 90, 23)
    chain = [ball((0.085, 0.06, 0.085), (0.34 * math.cos(a), -0.335 - 0.02 * math.sin(math.pi * k / 10), -0.05 + 0.20 * math.sin(a)), s.gold, s.hero.throat) for k, a in ((k, math.pi + math.pi * k / 10) for k in range(11))]
    medal = s.coin((0, -0.375, -0.28), (math.pi / 2, 0, 0), 0.9, s.hero.throat)
    s.wear("crown")
    dice = random.Random(9)
    rain = [(s.coin((0, 0, 0), size=0.85), dice.uniform(-1.0, 1.0), dice.uniform(-0.45, 0.5), k / 14, dice.uniform(-2, 2)) for k in range(14)]
    s.twinkle([(-0.55, -0.75, -0.28, 0.0, 0.8), (0.62, -0.7, -0.22, 0.4, 0.8), (0.80, 0.0, 0.34, 0.7, 0.7)])

    def frame(i, t):
        s.pose(legs=[-62 + 10 * wave(t), -62 - 10 * wave(t), -62 + 10 * wave(t), -62 - 10 * wave(t)], lift=0.30 + 0.01 * wave(t, 2), scale=0.88, recline=14, depth=-0.10, left=34 + 20 * wave(t), right=34 - 20 * wave(t), tilt=4 * wave(t), prop="shades", blind=True)
        for piece, x, y, phase, turn in rain:
            life = (t + phase) % 1
            piece.location = (x, y, 1.45 - 1.65 * life)
            piece.rotation_euler = (TAU * 2 * life + turn, turn * 3 * life, 0)
            piece.scale = (0.85 * max(min(1, 8 * (1 - life)), 0.001),) * 3
    return frame


def cosmos(s):
    s.zoom(0.66, -0.03)
    seat(s)
    s.wear("crown")
    grip = scepter(s)
    rock = material("rock", (0.20, 0.10, 0.42), 0.8)
    ball((1.75, 1.45, 0.80), (0, 0.02, FLOOR - 0.36), rock, None)
    for x, y, r in ((-0.55, -0.58, 0.20), (0.32, -0.68, 0.26), (0.72, -0.38, 0.15)):
        z = -0.40 * math.sqrt(max(0, 1 - (x / 0.875) ** 2 - (y / 0.725) ** 2)) if (x / 0.875) ** 2 + (y / 0.725) ** 2 < 1 else 0
        ball((r, r, 0.10), (x, y, FLOOR - 0.36 - z - 0.02), material("crater", (0.12, 0.05, 0.28), 0.9), None)
    orbit = empty("orbit", (0, 0, 0.05))
    orbit.rotation_euler = (math.radians(12), math.radians(-13), 0)
    loop = ring(1.24, 0.015, (1, 1, 1), (0, 0, 0), s.spark, orbit)
    moons = [s.coin((0, 0, 0), size=1.15, parent=orbit) for _ in range(6)]
    s.twinkle([(-1.05, 0.7, 0.95, 0.0, 1.0), (1.10, 0.7, 1.02, 0.3, 1.1), (-1.15, 0.6, -0.30, 0.6, 0.8), (1.18, 0.6, -0.42, 0.8, 0.9), (0.10, 0.8, 1.42, 0.45, 0.9), (-0.72, 0.8, 1.30, 0.15, 0.7)])

    def frame(i, t):
        reign(s, grip, i, t, 0.29)
        for k, moon in enumerate(moons):
            a = TAU * (k + t) / 6
            moon.location = (1.24 * math.cos(a), 1.24 * math.sin(a), 0)
            moon.rotation_euler = (math.pi / 2, 0, a + TAU * t)
    return frame


def rocket(s):
    s.zoom(0.70)
    ship = empty("ship", (0, 0, 0))
    ship.rotation_euler = (0, math.radians(-16), 0)
    hull = ball((1.75, 0.62, 0.62), (0, 0, 0), s.gold, ship)
    for x in (-0.40, 0.40):
        band = ring(0.275 if x < 0 else 0.275, 0.028, (1, 1, 1), (x, 0, 0), s.velvet, ship)
        band.rotation_euler = (0, math.pi / 2, 0)
    nose = cone(0.215, 0.01, 0.42, (-0.83, 0, 0), s.velvet, ship)
    nose.rotation_euler = (0, -math.pi / 2, 0)
    for a in (90, 210, 330):
        fin = box((0.40, 0.055, 0.34), (0.70, 0.30 * math.cos(math.radians(a)), 0.30 * math.sin(math.radians(a))), 0.02, s.velvet, ship)
        fin.rotation_euler = (math.radians(a - 90), math.radians(20), 0)
    for x in (-0.18, 0.12):
        port = ball((0.17, 0.05, 0.17), (x, -0.30, 0.0), glow("port", (0.10, 0.60, 1.0), 1.3), ship)
    nozzle = cone(0.13, 0.19, 0.16, (0.87, 0, 0), s.dark, ship)
    nozzle.rotation_euler = (0, math.pi / 2, 0)
    tones = [glow("jet-red", (1.0, 0.14, 0.01), 1.5), glow("jet", (1.0, 0.40, 0.03), 1.8), glow("jet-core", (1.0, 0.85, 0.35), 2.2)]
    jets = []
    for k, (radius, length) in enumerate(((0.21, 0.78), (0.15, 0.58), (0.09, 0.38))):
        jet = empty("jet", (0.94, -0.05 * k, 0), ship)
        plume = cone(radius, 0.008, length, (length / 2, 0, 0), tones[k], jet)
        plume.rotation_euler = (0, math.pi / 2, 0)
        jets.append(jet)
    s.hero.root.parent = ship
    s.wear("crown")
    streaks = [(box((0.30, 0.012, 0.012), (0, 0, 0), 0.005, s.spark, ship), k / 9, -1.0 + 0.27 * k) for k in range(9)]
    tail = [s.coin((0, 0, 0), size=0.75, parent=ship) for _ in range(5)]
    s.twinkle([(-0.95, 0.7, 0.98, 0.0, 0.9), (0.95, 0.7, 0.88, 0.4, 1.0), (-0.80, 0.6, -0.86, 0.7, 0.8), (0.35, 0.7, 1.22, 0.2, 0.7)])

    def frame(i, t):
        s.pose(legs=[-46, -46, -46, -46], scale=0.72, lift=FLOOR * -1 + 0.10, slide=-0.02, tilt=5 + 3 * wave(t, 2), left=48 + 14 * wave(t, 2), right=22 - 16 * wave(t, 2), smile=True)
        ship.location = (-0.12 + 0.02 * wave(t, 3), 0, -0.22 + 0.045 * wave(t))
        ship.rotation_euler = (math.radians(3 * wave(t)), math.radians(16 + 2 * wave(t, 1, 0.2)), 0)
        for k, jet in enumerate(jets):
            jet.scale = (1 + 0.20 * wave(t, 5, 0.3 * k), 1 + 0.10 * wave(t, 6, 0.2 * k), 1 + 0.10 * wave(t, 6, 0.2 * k))
        for streak, phase, z in streaks:
            life = (2 * t + phase) % 1
            streak.location = (-1.35 + 2.7 * life, 0.75, z)
            streak.scale = (max(math.sin(math.pi * life), 0.001), 1, 1)
        for k, piece in enumerate(tail):
            life = (t + k / 5) % 1
            piece.location = (0.95 + 0.55 * life, -0.05, 0.18 * math.sin(5 * k) * life - 0.10 * life)
            piece.rotation_euler = (TAU * life + k, k, TAU * life)
            piece.scale = (0.75 * max(math.sin(math.pi * life), 0.001),) * 3
    return frame


def yacht(s):
    s.zoom(0.70, 0.02)
    ship = empty("ship", (0, 0, 0))
    white = material("hull", (0.90, 0.90, 0.93), 0.25, 0, 0.8)
    glass = material("glass", (0.02, 0.10, 0.22), 0.05, 0, 1)
    hull = box((2.05, 0.74, 0.44), (0, 0, -0.42), 0.07, white, ship)
    stripe = box((2.07, 0.755, 0.075), (0, 0, -0.33), 0.02, s.gold, ship)
    for part in (hull, stripe):
        for v in part.data.vertices:
            if v.co.x < 0:
                v.co.y *= 0.12
                v.co.x -= 0.22 if v.co.z > 0 else -0.10
            if v.co.z < 0:
                v.co.y *= 0.72
    box((1.72, 0.52, 0.03), (0.12, 0, -0.195), 0.01, s.wood, ship)
    box((0.62, 0.50, 0.30), (0.62, 0.02, -0.04), 0.08, white, ship)
    box((0.50, 0.52, 0.11), (0.60, 0.02, 0.0), 0.04, glass, ship)
    box((0.72, 0.58, 0.05), (0.62, 0.02, 0.13), 0.02, s.gold, ship)
    cone(0.018, 0.014, 0.80, (0.88, 0.02, 0.52), s.amber, ship)
    flag = empty("flag", (0.88, 0.02, 0.76), ship)
    box((0.38, 0.018, 0.24), (0.20, 0, 0), 0.008, s.velvet, flag)
    ball((0.12, 0.03, 0.12), (0.20, -0.01, 0), s.gold, flag)
    for x in (-0.60, -0.36, -0.12):
        ball((0.10, 0.05, 0.10), (x, -0.24 - 0.10 * (x + 0.6), -0.45), glass, ship)
    s.hero.root.parent = ship
    s.wear("cap")
    sea = [material("sea", (0.02, 0.28, 0.62), 0.12, 0.1, 1), material("foam", (0.80, 0.92, 1.0), 0.5)]
    ball((2.75, 1.90, 0.34), (0, 0, -0.76), sea[0], None)
    waves = [(ball((0.44, 0.30, 0.15), (0, 0, 0), sea[1 if k % 4 == 0 else 0], None), k / 13) for k in range(13)]
    s.twinkle([(-0.70, -0.5, -0.20, 0.0, 0.8), (0.92, -0.35, 0.16, 0.4, 0.8), (-0.15, 0.6, 0.85, 0.7, 0.7)])

    def frame(i, t):
        s.pose(scale=0.72, lift=-FLOOR - 0.18, slide=-0.32, left=34 + 24 * wave(t, 2), right=6 + 5 * wave(t), tilt=3 * wave(t), prop="shades", blind=True)
        ship.location = (0, 0, 0.045 * wave(t))
        ship.rotation_euler = (math.radians(1.5 * wave(t, 1, 0.3)), math.radians(4 * wave(t, 1, 0.22)), 0)
        flag.rotation_euler = (0, math.radians(6 * wave(t, 3)), math.radians(14 * wave(t, 2)))
        for crest, phase in waves:
            life = (t + phase) % 1
            crest.location = (-1.25 + 2.5 * life, -0.62 + 0.10 * math.sin(TAU * 3 * phase), -0.62 + 0.035 * wave(t, 2, phase))
            grow(crest, math.sin(math.pi * life) ** 0.6)
    return frame


def limo(s):
    s.zoom(0.72, 0.0)
    car = empty("car", (0, 0, 0))
    paint = material("paint", (0.012, 0.012, 0.016), 0.08, 0, 1)
    glass = material("tint", (0.03, 0.09, 0.16), 0.05, 0, 1)
    box((2.35, 0.78, 0.36), (0, 0, -0.42), 0.13, paint, car)
    box((1.62, 0.68, 0.32), (0.10, 0, -0.16), 0.12, paint, car)
    box((2.37, 0.80, 0.035), (0, 0, -0.40), 0.012, s.gold, car)
    for x in (-0.42, 0.02, 0.46):
        box((0.36, 0.70, 0.17), (x + 0.08, 0, -0.14), 0.04, glass, car)
    box((0.46, 0.44, 0.03), (-0.02, 0, 0.005), 0.012, s.gold, car)
    box((0.05, 0.46, 0.17), (-1.17, 0, -0.42), 0.02, s.gold, car)
    ball((0.08, 0.08, 0.12), (-1.02, 0, -0.20), s.gold, car)
    for y in (-0.29, 0.29):
        ball((0.07, 0.14, 0.13), (-1.15, y, -0.38), glow("lamp", (1.0, 0.92, 0.65), 2.2), car)
    wheels = []
    for x in (-0.74, 0.76):
        for y in (-0.37, 0.37):
            wheel = empty("wheel", (x, y, -0.58), car)
            tire = ring(0.155, 0.058, (1, 1, 1.2), (0, 0, 0), s.dark, wheel)
            rim = cone(0.125, 0.125, 0.09, (0, 0, 0), s.gold, wheel)
            for part in (tire, rim):
                part.rotation_euler = (math.pi / 2, 0, 0)
            for k in range(5):
                ball((0.045, 0.05, 0.045), (0.07 * math.cos(TAU * k / 5), -0.045 if y < 0 else 0.045, 0.07 * math.sin(TAU * k / 5)), s.dark, wheel)
            wheels.append(wheel)
    s.hero.root.parent = car
    s.wear("tophat", "bow")
    toss = [(s.coin((0, 0, 0), size=0.9), k / 8, (-1) ** k * (0.35 + 0.08 * k)) for k in range(8)]
    road = [(box((0.42, 0.10, 0.012), (0, 0, 0), 0.004, s.pale, None), k / 4) for k in range(4)]
    s.twinkle([(-1.05, -0.5, -0.12, 0.0, 0.8), (0.85, -0.45, 0.0, 0.5, 0.8)])

    def frame(i, t):
        s.pose(scale=0.72, lift=-FLOOR - 0.28, slide=-0.02, left=36 + 26 * wave(t, 2), right=36 - 26 * wave(t, 2), tilt=4 * wave(t), smile=True)
        for hip in s.hero.legs:
            for part in hip.children:
                part.hide_render = True
        car.location = (0, 0, 0.012 * abs(wave(t, 4)))
        for wheel in wheels:
            wheel.rotation_euler = (0, -TAU * 2 * t, 0)
        for piece, phase, side in toss:
            life = (t + phase) % 1
            piece.location = (side * 1.35 * life, -0.10 - 0.25 * life, 0.42 + 1.75 * life - 1.95 * life * life)
            piece.rotation_euler = (TAU * 2 * life + phase, 3 * life, 0)
            piece.scale = (0.9 * max(min(1, 7 * life, 6 * (1 - life)), 0.001),) * 3
        for line, phase in road:
            life = (t + phase) % 1
            line.location = (-1.35 + 2.7 * life, -0.62, -0.79)
            line.scale = (max(math.sin(math.pi * life), 0.001), 1, 1)
    return frame


def dragon(s):
    s.zoom(0.68, -0.01)
    s.heap(0, 0.12, 1.18, 0.42, 430, 31)
    s.heap(0.82, 0.38, 0.42, 0.58, 80, 32)
    hide = material("hide", (0.42, 0.015, 0.035), 0.5, 0, 0.5)
    horn = material("horn", (0.92, 0.82, 0.60), 0.35, 0, 0.6)
    for side in (-1, 1):
        for k, (x, z, lean, size) in enumerate(((0.30, 0.42, 16, 1.0), (0.42, 0.52, 40, 0.7))):
            spike = cone(0.075 * size, 0.008, 0.28 * size, (side * x, 0.02, z), horn, s.hero.body)
            spike.rotation_euler = (0, math.radians(side * lean), 0)
    for k in range(4):
        ridge = cone(0.075, 0.006, 0.17 - 0.02 * k, (0, 0.05 + 0.10 * k, 0.40 - 0.02 * k), hide, s.hero.body)
        ridge.scale = (0.5, 1, 1)
    wings = []
    for side in (-1, 1):
        wing = empty("wing", (side * 0.34, 0.30, 0.10), s.hero.plumes)
        tips = [(1.02, 0.66), (1.12, 0.22), (0.98, -0.20)]
        points = [(0, 0), (0.42, 0.62), tips[0], (0.88, 0.32), tips[1], (0.84, 0.02), tips[2], (0.42, -0.14)]
        mesh = bpy.data.meshes.new("membrane")
        mesh.from_pydata([(side * x, 0, z) for x, z in points], [], [tuple(range(len(points)))])
        sheet = bpy.data.objects.new("membrane", mesh)
        bpy.context.collection.objects.link(sheet)
        solid = sheet.modifiers.new("solid", "SOLIDIFY")
        solid.thickness = 0.035
        mesh.materials.append(material("membrane", (0.80, 0.08, 0.04), 0.6, 0.2))
        sheet.parent = wing
        for x, z in tips:
            arc([(0, 0, 0), (side * 0.20, -0.01, 0.36), (side * 0.42, -0.02, 0.62), (side * x, -0.01, z)] if z > 0.5 else [(side * 0.42, -0.02, 0.62), (side * 0.60, -0.02, 0.50), (side * (x - 0.15), -0.01, (z + 0.3) / 1.5), (side * x, -0.01, z)], 0.026, hide, wing)
        wings.append((wing, side))
    tones = [glow("breath-red", (1.0, 0.10, 0.01), 0.9), glow("breath", (1.0, 0.32, 0.02), 1.0), glow("breath-core", (1.0, 0.68, 0.14), 1.0)]
    s.hero.roars = True
    breath = [(ball((0.24, 0.24, 0.24), (0, 0, 0), tones[k % 3], None), k / 12) for k in range(12)]
    s.twinkle([(-0.72, -0.7, -0.24, 0.0, 0.8), (0.62, -0.75, -0.22, 0.5, 0.8), (0.92, 0.0, 0.20, 0.25, 0.7)])

    def frame(i, t):
        flap = wave(t, 2)
        s.pose(legs=[-58, -58, -58, -58], scale=0.88, lift=0.30 + 0.03 * wave(t, 2, -0.2), depth=-0.06, turn=-14, left=16 + 12 * flap, right=16 + 12 * flap, tilt=-2 + 2 * wave(t), eyes=0.72)
        for wing, side in wings:
            wing.rotation_euler = (0, math.radians(-side * (4 + 15 * flap)), math.radians(side * (10 + 8 * flap)))
        x, y, z = s.hero.maw()
        for flame, phase in breath:
            life = (2 * t + phase) % 1
            flame.location = (x - 0.78 * life + 0.05 * math.sin(9 * life + 5 * phase), y - 0.55 * life, z + 0.10 * life + 0.05 * math.sin(11 * phase + 6 * life))
            grow(flame, (0.35 + 1.15 * life) * min(1, 3.2 * (1 - life)))
    return frame


def volcano(s):
    s.zoom(0.62, 0.035)
    rock = material("basalt", (0.075, 0.050, 0.055), 0.85)
    lava = glow("lava", (1.0, 0.20, 0.01), 1.7)
    core = glow("magma", (1.0, 0.62, 0.08), 2.0)
    base = cone(1.12, 0.40, 0.78, (0, 0.05, -0.52), rock, None)
    dice = random.Random(17)
    for v in base.data.vertices:
        if v.co.z < 0:
            bump = dice.uniform(0.90, 1.10)
            v.co.x *= bump
            v.co.y *= bump
    ring(0.40, 0.07, (1, 1, 0.8), (0, 0.05, -0.14), rock, None)
    ball((0.76, 0.76, 0.12), (0, 0.05, -0.13), core, None)
    for x, y, spread in ((-0.24, -0.42, -0.30), (0.10, -0.46, 0.06), (0.36, -0.28, 0.40)):
        arc([(x * 0.8, y * 0.62, -0.12), (x, y - 0.02, -0.24), (x + spread * 0.4, y - 0.24, -0.55), (x + spread * 0.62, y - 0.50, -0.88)], 0.062, lava, None)
    s.wear("crown")
    column = [ball((0.60, 0.50, 0.30), (0, 0.05, -0.05 + 0.10 * k), core if k % 2 else lava, None) for k in range(3)]
    burst = [(s.coin((0, 0, 0), size=0.95), k / 14, dice.uniform(-1, 1), dice.uniform(-0.8, 0.3), dice.uniform(0.85, 1.15)) for k in range(14)]
    drops = [(ball((0.13, 0.13, 0.13), (0, 0, 0), (lava, core)[k % 2], None), k / 11, dice.uniform(-1, 1), dice.uniform(-0.8, 0.4), dice.uniform(0.7, 1.05)) for k in range(11)]
    ash = [(ball((0.30, 0.24, 0.24), (0, 0, 0), material("ash", (0.16, 0.14, 0.16), 1), None), k / 6) for k in range(6)]
    light((0, -0.5, 0.1), 16, 0.6, (1, 0.35, 0.08))

    def frame(i, t):
        s.pose(scale=0.80, lift=0.66 + 0.055 * wave(t, 2), left=44 + 20 * wave(t, 2, 0.1), right=44 - 20 * wave(t, 2, 0.1), tilt=7 * wave(t), tuck=10, smile=True)
        for k, blob in enumerate(column):
            grow(blob, 1 + 0.12 * wave(t, 3, 0.3 * k))
        for group in (burst, drops):
            for piece, phase, side, depth, power in group:
                life = (t + phase) % 1
                piece.location = (side * 1.15 * life, 0.05 + depth * 0.7 * life, 0.05 + power * (3.0 * life - 3.35 * life * life))
                size = max(min(1, 8 * life, 6 * (1 - life)), 0.001)
                if group is burst:
                    piece.scale = (0.95 * size,) * 3
                    piece.rotation_euler = (TAU * 2 * life + phase * 9, 4 * life, 0)
                else:
                    grow(piece, size)
        for puff, phase in ash:
            life = (t + phase) % 1
            puff.location = (0.45 * math.sin(5 * phase * TAU) + 0.25 * life, 0.55, 0.35 + 0.95 * life)
            grow(puff, math.sin(math.pi * life) ** 0.7 * (0.6 + 0.7 * life))
    return frame


def gild(hero, mat):
    for o in bpy.data.objects:
        if o.type in ("MESH", "CURVE"):
            up = o
            while up.parent:
                up = up.parent
            if up == hero.root:
                for k in range(len(o.data.materials)):
                    o.data.materials[k] = mat


def monument(s):
    s.zoom(0.64, -0.06)
    marble = material("marble", (0.82, 0.80, 0.76), 0.3, 0, 0.6)
    box((1.42, 0.98, 0.14), (0.12, 0.10, FLOOR - 0.10), 0.03, marble, None)
    box((1.16, 0.80, 0.34), (0.12, 0.10, FLOOR + 0.12), 0.03, marble, None)
    box((1.28, 0.90, 0.09), (0.12, 0.10, FLOOR + 0.32), 0.03, marble, None)
    box((0.56, 0.03, 0.18), (0.12, -0.31, FLOOR + 0.13), 0.012, s.gold, None)
    giant = type(s.hero)()
    giant.pose(scale=1.06, lift=0.37, slide=0.12, depth=0.10, left=52, right=-26, smile=False)
    for part in giant.worn["crown"]:
        part.hide_render = False
    gild(giant, s.gold)
    torch = empty("torch", (-0.60, 0.04, 0.80))
    cone(0.05, 0.10, 0.24, (0, 0, 0), s.amber, torch)
    fire = [ball((0.17, 0.17, 0.27), (0, 0, 0.21), glow("beacon", (1.0, 0.40, 0.03), 1.8), torch), ball((0.095, 0.095, 0.17), (0, -0.06, 0.19), glow("beacon-core", (1.0, 0.85, 0.30), 2.3), torch)]
    bits, dice = [], random.Random(4)
    inks = [material("scrap", c, 0.5) for c in ((1.0, 0.60, 0.03), (0.05, 0.42, 1.0), (0.95, 0.08, 0.35), (0.10, 0.75, 0.30))]
    for k in range(26):
        bits.append((box((0.065, 0.012, 0.045), (0, 0, 0), 0.004, inks[k % 4], None), dice.uniform(-1.2, 1.2), dice.uniform(-0.7, 0.5), k / 26, dice.uniform(-3, 3)))
    s.twinkle([(0.52, -0.5, 0.72, 0.0, 1.0), (-0.20, -0.5, 0.44, 0.35, 0.9), (0.72, -0.4, 0.10, 0.65, 0.9), (0.10, -0.4, 1.12, 0.5, 0.9)])

    def frame(i, t):
        hop = abs(wave(t, 2))
        s.pose(scale=0.46, lift=-0.13 + 0.09 * hop, slide=-0.86, depth=-0.52, turn=22, left=42 + 18 * wave(t, 4), right=42 - 18 * wave(t, 4), squash=0.95 + 0.08 * hop, smile=True)
        for k, flame in enumerate(fire):
            grow(flame, 1 + 0.13 * wave(t, 4, 0.3 * k))
        for bit, x, y, phase, turn in bits:
            life = (t + phase) % 1
            bit.location = (x + 0.08 * math.sin(TAU * life + turn), y, 1.55 - 2.2 * life)
            bit.rotation_euler = (TAU * life + turn, turn * 2 * life, phase * 9)
            bit.scale = (max(min(1, 8 * life, 8 * (1 - life)), 0.001),) * 3
    return frame


def pharaoh(s):
    s.zoom(0.70, -0.01)
    sand = material("sand", (0.80, 0.52, 0.22), 0.9)
    stone = material("sandstone", (0.86, 0.58, 0.24), 0.7)
    lapis = material("lapis", (0.02, 0.09, 0.50), 0.3, 0, 0.6)
    ball((2.75, 1.70, 0.55), (0, 0.15, -0.72), sand, None)
    for x, y, size, turn in ((-0.62, 0.95, 1.0, 30), (0.78, 1.05, 0.78, 18)):
        steps = 7
        for k in range(steps):
            wide = size * 1.25 * (1 - k / steps)
            slab = box((wide, wide, 0.152 * size), (x, y, -0.50 + 0.15 * size * (k + 0.5)), 0.012, stone if k < steps - 1 else s.gold, None)
            slab.rotation_euler = (0, 0, math.radians(turn))
    on = s.hero.body
    box((1.10, 0.62, 0.17), (0, 0.03, 0.315), 0.07, s.gold, on)
    for k in range(5):
        box((0.13, 0.635, 0.175), (-0.42 + 0.21 * k, 0.03, 0.317), 0.05, lapis, on)
    for side in (-1, 1):
        box((0.17, 0.46, 0.62), (side * 0.565, 0.04, 0.02), 0.06, s.gold, on)
        for k in range(4):
            box((0.178, 0.47, 0.065), (side * 0.566, 0.04, 0.23 - 0.145 * k), 0.02, lapis, on)
    arc([(0, -0.30, 0.32), (0, -0.38, 0.40), (0, -0.31, 0.47), (0, -0.38, 0.55)], 0.032, s.gold, on)
    ball((0.09, 0.10, 0.075), (0, -0.40, 0.55), s.gold, on)
    ball((0.075, 0.05, 0.075), (0, -0.345, 0.37), s.ruby, on)
    box((0.085, 0.08, 0.21), (0, -0.335, -0.27), 0.025, lapis, s.hero.visage)
    grip = s.grip(1)
    cone(0.028, 0.028, 0.86, (0.02, -0.12, 0.02), s.gold, grip)
    arc([(0.02, -0.12, 0.44), (0.02, -0.12, 0.60), (0.20, -0.12, 0.62), (0.20, -0.12, 0.46)], 0.03, lapis, grip)
    sun = ball((0.36, 0.05, 0.36), (0.05, 1.3, 1.06), glow("sun", (1.0, 0.62, 0.10), 1.7), None)
    s.stack(-0.92, -0.38, 7, 1, -0.50)
    s.stack(-0.70, -0.52, 4, 2, -0.52)
    s.twinkle([(0.0, -0.6, 0.62, 0.0, 0.8), (-0.90, -0.6, -0.10, 0.4, 0.8), (-0.55, 0.3, 0.62, 0.7, 0.8)])

    def frame(i, t):
        right = 12 + 6 * max(0, wave(t, 2))
        s.pose(scale=0.94, lift=0.06, left=-10 + 30 * max(0, wave(t)), right=right, turn=9 * wave(t, 1, 0.1), tilt=2 * wave(t), squash=1 + 0.014 * wave(t, 2), eyes=blink(i, 22) * 0.85)
        grip.rotation_euler = (0, math.radians(right), 0)
        grow(sun, 1 + 0.05 * wave(t))
    return frame


def zen(s):
    s.zoom(0.70, 0.0)
    aura = [glow("aura", (1.0, 0.62, 0.10), 1.6), glow("aura-light", (1.0, 0.86, 0.40), 2.0)]
    halo = empty("halo", (0, 0.42, 0.10))
    halo.rotation_euler = (math.pi / 2, 0, 0)
    ring(0.86, 0.026, (1, 1, 1), (0, 0, 0), aura[1], halo)
    ring(0.70, 0.014, (1, 1, 1), (0, 0, 0), aura[0], halo)
    for k in range(16):
        a = TAU * k / 16
        ray = box((0.20 if k % 2 else 0.11, 0.030, 0.020), (1.02 * math.cos(a), 1.02 * math.sin(a), 0), 0.009, aura[k % 2], halo)
        ray.rotation_euler = (0, 0, a)
    lotus = empty("lotus", (0, 0, -0.52))
    petal = material("petal", (0.95, 0.35, 0.58), 0.5, 0.25, 0.3)
    for tier, (count, reach, lean) in enumerate(((10, 0.60, 62), (8, 0.44, 38))):
        for k in range(count):
            a = TAU * (k + 0.5 * tier) / count
            leaf = ball((0.30, 0.10, 0.52), (reach * math.cos(a), reach * 0.86 * math.sin(a), 0.03 + 0.05 * tier), petal, lotus)
            leaf.rotation_euler = (math.radians(lean), 0, a + math.pi / 2)
    ball((0.85, 0.75, 0.14), (0, 0, 0.05), s.gold, lotus)
    planets = []
    for k, (radius, color, size, speed) in enumerate(((1.10, (0.05, 0.40, 0.95), 0.21, 1), (1.24, (0.85, 0.25, 0.10), 0.16, 1), (1.02, (0.25, 0.75, 0.40), 0.13, 2), (1.28, (0.92, 0.70, 0.25), 0.25, 1))):
        planet = ball((size,) * 3, (0, 0, 0), material("planet", color, 0.5, 0.1, 0.4), None)
        if k == 3:
            belt = ring(0.80, 0.09, (1, 1, 0.25), (0, 0, 0), s.pale, planet)
            belt.rotation_euler = (math.radians(24), 0, 0)
        planets.append((planet, radius, k / 4 + 0.05, speed))
    s.wear("halo")
    s.twinkle([(-1.05, 0.7, 1.05, 0.0, 0.9), (1.08, 0.7, 1.10, 0.35, 1.0), (-1.18, 0.6, -0.55, 0.6, 0.8), (1.12, 0.6, -0.62, 0.8, 0.9)])

    def frame(i, t):
        rise = 0.035 * wave(t)
        s.pose(legs=[-82, -82, -82, -82], scale=0.88, lift=0.10 + rise, left=-22 + 3 * wave(t), right=-22 + 3 * wave(t), squash=1 + 0.02 * wave(t, 1, 0.25), eyes=0.1)
        lotus.location.z = -0.52 + rise
        halo.rotation_euler = (math.pi / 2, TAU * t / 8, 0)
        halo.scale = (1 + 0.025 * wave(t, 2),) * 3
        for planet, radius, phase, speed in planets:
            a = TAU * (speed * t + phase)
            planet.location = (radius * math.cos(a), 0.80 * radius * math.sin(a), 0.10 + 0.26 * math.sin(a + 1.1) - 0.10)
    return frame


def blackhole(s):
    s.zoom(0.68, 0.0)
    void = material("void", (0, 0, 0), 1)
    void.node_tree.nodes["Principled BSDF"].inputs["Specular IOR Level"].default_value = 0
    hole = empty("hole", (0, 0.25, -0.22))
    ball((0.92, 0.92, 0.92), (0, 0, 0), void, hole)
    lens = ring(0.52, 0.030, (1, 1, 1), (0, 0, 0), glow("photon", (1.0, 0.80, 0.42), 1.4), hole)
    lens.rotation_euler = (math.radians(78), 0, math.radians(-16))
    disk = empty("disk", (0, 0, 0), hole)
    disk.rotation_euler = (math.radians(10), math.radians(-10), 0)
    for radius, thick, color, strength in ((0.68, 0.055, (1.0, 0.70, 0.22), 1.0), (0.82, 0.065, (1.0, 0.36, 0.03), 0.95), (0.98, 0.060, (0.90, 0.09, 0.06), 0.8), (1.12, 0.040, (0.36, 0.06, 0.62), 0.8)):
        ring(radius, thick, (1, 1, 0.20), (0, 0, 0), glow("disk", color, strength), disk)
    swallow = [(s.coin((0, 0, 0), size=1.05), k / 14) for k in range(14)]
    dust = [(ball((0.045, 0.045, 0.045), (0, 0, 0), s.spark, disk), k / 22, (k * 7 % 22) / 22) for k in range(22)]
    for piece, _ in swallow:
        piece.parent = disk
    s.wear("crown")
    s.twinkle([(-1.10, 0.8, 1.02, 0.0, 1.0), (1.12, 0.8, 0.92, 0.3, 1.0), (-1.16, 0.7, -0.80, 0.6, 0.9), (0.62, 0.8, 1.26, 0.8, 0.8)])

    def frame(i, t):
        s.pose(scale=0.78, lift=0.76 + 0.03 * wave(t), depth=0.20, left=30 + 14 * wave(t), right=30 - 14 * wave(t), tilt=4 * wave(t), turn=6 * wave(t, 1, 0.2), eyes=blink(i, 11) * 0.72)
        for piece, phase in swallow:
            life = (t + phase) % 1
            radius, a = 1.30 - 0.88 * life ** 1.4, TAU * (1.5 * life * life + phase * 3)
            piece.location = (radius * math.cos(a), radius * math.sin(a), 0.03)
            piece.rotation_euler = (TAU * 2 * life, a, 0)
            piece.scale = (1.05 * max(min(1, 6 * life) * (1 - life ** 3), 0.001),) * 3
        for speck, phase, shift in dust:
            a = TAU * (t + phase)
            radius = 0.66 + 0.55 * shift
            speck.location = (radius * math.cos(a), radius * math.sin(a), 0.05)
    return frame


def hourglass(s):
    s.zoom(0.70, -0.01)
    brass = metal("brass", (0.80, 0.42, 0.08))
    glass = material("glass", (0.45, 0.75, 0.95), 0.1, 0.1, 1)
    frame3 = empty("glass", (0, 0.30, 0.10))
    for z in (-0.80, 0.80):
        cone(0.62, 0.62, 0.11, (0, 0, z), brass, frame3)
        cone(0.50, 0.50, 0.06, (0, 0, z * 0.90), s.gold, frame3)
    for k in range(4):
        a = TAU * (k + 0.5) / 4
        cone(0.045, 0.045, 1.56, (0.52 * math.cos(a), 0.52 * math.sin(a), 0), brass, frame3)
    dial = empty("dial", (0, 0.62, 0.12))
    dial.rotation_euler = (math.pi / 2, 0, 0)
    ring(1.16, 0.045, (1, 1, 1), (0, 0, 0), s.gold, dial)
    ring(1.02, 0.014, (1, 1, 1), (0, 0, 0), s.spark, dial)
    for k in range(12):
        a = TAU * k / 12
        tick = box((0.16 if k % 3 == 0 else 0.09, 0.04, 0.04), (1.05 * math.cos(a), 1.05 * math.sin(a), 0.02), 0.012, s.pale if k % 3 else s.gold, dial)
        tick.rotation_euler = (0, 0, a)
    hands = []
    for reach, wide in ((0.86, 0.05), (0.60, 0.075)):
        pivot = empty("hand", (0, 0, 0.05), dial)
        box((reach, wide, 0.03), (reach / 2, 0, 0), 0.012, s.velvet, pivot)
        hands.append(pivot)
    sand = [(ball((0.055, 0.055, 0.055), (0, 0, 0), s.spark, None), k / 18, k * 2.4) for k in range(18)]
    heap = ball((0.72, 0.62, 0.34), (0, 0.24, -0.60), material("hoursand", (0.95, 0.62, 0.20), 0.8), None)
    gears = []
    for x, z, r, way in ((-0.98, -0.62, 0.24, 1), (0.98, -0.66, 0.20, -1), (0.72, -0.84, 0.14, 1)):
        gear = empty("gear", (x, 0.1, z))
        disc = cone(r, r, 0.09, (0, 0, 0), brass, gear)
        disc.rotation_euler = (math.pi / 2, 0, 0)
        for k in range(8):
            a = TAU * k / 8
            tooth = box((0.09, 0.09, 0.08), (r * math.cos(a), 0, r * math.sin(a)), 0.015, brass, gear)
            tooth.rotation_euler = (0, -a, 0)
        ball((r * 0.6, 0.12, r * 0.6), (0, -0.02, 0), s.gold, gear)
        gears.append((gear, way))
    s.wear("tophat", "monocle")
    s.twinkle([(-0.95, 0.2, 0.92, 0.0, 1.0), (0.98, 0.2, 0.96, 0.4, 0.9), (1.12, 0.2, -0.20, 0.7, 0.8)])

    def frame(i, t):
        s.pose(scale=0.76, lift=0.10 + 0.05 * wave(t), depth=-0.30, left=22 + 14 * wave(t), right=22 - 14 * wave(t), tilt=5 * wave(t, 1, 0.25), turn=6 * wave(t), eyes=blink(i, 21))
        hands[0].rotation_euler = (0, 0, TAU * 2 * t)
        hands[1].rotation_euler = (0, 0, TAU * t + 1)
        for gear, way in gears:
            gear.rotation_euler = (0, way * TAU * t, 0)
        for grain, phase, turn in sand:
            life = (t + phase) % 1
            grain.location = (0.10 * math.sin(turn), 0.26 + 0.06 * math.cos(turn), 0.70 - 1.2 * life * life)
            grow(grain, max(0.001, min(1, 6 * (1 - life))))
        grow(heap, 1 + 0.03 * wave(t))
    return frame


def abyss(s):
    s.zoom(0.68, 0.0)
    deep = material("deep", (0.02, 0.16, 0.40), 0.35, 0.2, 0.8)
    coral = [material("coral", c, 0.6, 0.2) for c in ((0.95, 0.20, 0.30), (0.95, 0.45, 0.10), (0.55, 0.15, 0.75))]
    ball((2.35, 1.50, 0.62), (0, 0.1, -0.86), deep, None)
    dice = random.Random(8)
    for x, y, mat, high in ((-0.98, 0.05, 0, 0.60), (-0.74, 0.40, 1, 0.80), (0.98, 0.10, 2, 0.64), (0.74, 0.42, 0, 0.86), (-0.60, -0.42, 2, 0.34), (0.66, -0.44, 1, 0.32)):
        for k in range(5):
            lean = dice.uniform(-0.22, 0.22)
            arc([(x, y, -0.66), (x + lean * 0.4, y, -0.66 + high * 0.4), (x + lean, y, -0.66 + high * 0.75), (x + lean * 1.3 + 0.03 * k, y, -0.66 + high * dice.uniform(0.85, 1.05))], 0.045, coral[mat], None)
    shell = material("pearl", (0.95, 0.75, 0.80), 0.25, 0.2, 1)
    clam = empty("clam", (0, 0.22, -0.58))
    for side in (-1, 1):
        for k in range(7):
            a = math.radians(-54 + 18 * k)
            rib = ball((0.24, 0.12, 0.86), (0.46 * math.sin(a), 0.30 if side > 0 else 0, (0.46 * math.cos(a)) if side > 0 else 0), shell, clam)
            rib.rotation_euler = (0 if side > 0 else math.pi / 2, a if side > 0 else 0, 0 if side > 0 else -a)
            if side < 0:
                rib.location = (0.42 * math.sin(a), -0.40 * math.cos(a), 0.02)
    s.wear("crown")
    grip = s.grip(1)
    cone(0.030, 0.030, 1.05, (0.02, -0.12, 0.10), s.gold, grip)
    for x in (-0.13, 0, 0.13):
        cone(0.028, 0.006, 0.26, (0.02 + x, -0.12, 0.80 + (0.05 if x == 0 else 0)), s.gold, grip)
    box((0.32, 0.05, 0.05), (0.02, -0.12, 0.66), 0.02, s.gold, grip)
    fishes = []
    for k, (color, size, high) in enumerate((((1.0, 0.45, 0.02), 1.0, 0.62), ((0.10, 0.65, 0.95), 0.8, 0.20), ((0.95, 0.80, 0.10), 0.7, 0.98))):
        body = material("fish", color, 0.35, 0.2, 0.6)
        fish = empty("fish", (0, 0, 0))
        ball((0.30 * size, 0.12 * size, 0.18 * size), (0, 0, 0), body, fish)
        tail = cone(0.10 * size, 0.01, 0.14 * size, (-0.19 * size, 0, 0), body, fish)
        tail.rotation_euler = (0, math.pi / 2, 0)
        ball((0.035, 0.03, 0.035), (0.09 * size, -0.05 * size, 0.02), s.dark, fish)
        fishes.append((fish, k / 3, high))
    bubbles = [(ball((r, r, r), (0, 0, 0), material("bubble", (0.65, 0.90, 1.0), 0.05, 0.1, 1), None), k / 14, dice.uniform(-1.1, 1.1), dice.uniform(-0.5, 0.5)) for k, r in enumerate(dice.uniform(0.05, 0.12) for _ in range(14))]

    def frame(i, t):
        right = 14 + 8 * wave(t)
        s.pose(scale=0.86, lift=0.16 + 0.05 * wave(t), left=20 + 16 * wave(t, 2), right=right, tilt=4 * wave(t, 1, 0.2), turn=6 * wave(t), eyes=blink(i, 15), smile=i > 36)
        grip.rotation_euler = (0, math.radians(right), 0)
        for fish, phase, high in fishes:
            a = TAU * (t + phase)
            fish.location = (1.08 * math.cos(a), 0.75 * math.sin(a), high + 0.06 * wave(t, 2, phase))
            fish.rotation_euler = (0, 0, a + math.pi / 2 + 0.2 * wave(t, 6, phase))
        for bubble, phase, x, y in bubbles:
            life = (t + phase) % 1
            bubble.location = (x + 0.06 * math.sin(TAU * 2 * life + x * 9), y, -0.55 + 1.85 * life)
            grow(bubble, max(0.001, min(1, 7 * life, 9 * (1 - life))))
    return frame


def lab(s):
    s.zoom(0.72, 0.0)
    coat = material("coat", (0.90, 0.91, 0.94), 0.7)
    green, violet = glow("potion", (0.15, 1.0, 0.25), 1.2), glow("brew", (0.65, 0.15, 1.0), 1.3)
    blue = glow("bolt", (0.35, 0.70, 1.0), 2.4)
    table(s)
    on = s.hero.body
    s.hero.smock(coat, s.dark)
    for k in range(9):
        a = math.radians(-80 + 20 * k)
        tuft = cone(0.11, 0.006, 0.34, (0.40 * math.sin(a), 0.03, 0.36 + 0.10 * math.cos(a)), coat, on)
        tuft.rotation_euler = (0, a * 0.8, 0)
    for x in (-0.23, 0.23):
        hoop = ring(0.155, 0.035, (1, 1, 1), (x, -0.355, 0.06), s.amber, s.hero.visage)
        hoop.rotation_euler = (math.pi / 2, 0, 0)
    flasks = []
    for x, mat, wide in ((-0.66, green, 0.30), (0.64, violet, 0.26)):
        jar = empty("flask", (x, -0.52, -0.15))
        ball((wide, wide, wide), (0, 0, 0.13), mat, jar)
        cone(0.05, 0.05, 0.20, (0, 0, 0.32), s.pale, jar)
        cone(0.075, 0.075, 0.04, (0, 0, 0.42), s.pale, jar)
        flasks.append((jar, x))
    steam = [(ball((0.12, 0.12, 0.12), (0, 0, 0), (green, violet)[k % 2], None), k / 12, -0.66 if k % 2 == 0 else 0.64, k) for k in range(12)]
    coils = []
    for side in (-1, 1):
        cone(0.17, 0.12, 0.80, (side * 1.06, 0.45, -0.14), s.dark, None)
        for k in range(5):
            ring(0.17 - 0.012 * k, 0.025, (1, 1, 1), (side * 1.06, 0.45, -0.42 + 0.14 * k), s.amber, None)
        coils.append(ball((0.36, 0.36, 0.36), (side * 1.06, 0.45, 0.38), s.gold, None))
    dice = random.Random(12)
    bolts = []
    for k in range(6):
        points = [(-1.0 + 2.0 * j / 8, 0.45, 0.42 + 0.30 * math.sin(math.pi * j / 8) + (0 if j in (0, 8) else dice.uniform(-0.16, 0.16))) for j in range(9)]
        bolt = arc(points, 0.022, blue, None)
        bolt.data.splines[0].order_u = 2
        bolts.append(bolt)
    s.twinkle([(-1.06, 0.2, 0.62, 0.1, 1.0), (1.06, 0.2, 0.62, 0.6, 1.0)])

    def frame(i, t):
        s.pose(scale=0.86, lift=0.14 + 0.04 * abs(wave(t, 2)), left=40 + 24 * wave(t, 2), right=40 - 24 * wave(t, 2), tilt=6 * wave(t), smile=30 * t % 30 > 18, eyes=blink(i, 10))
        for k, bolt in enumerate(bolts):
            bolt.hide_render = int(t * 30) % 6 != k
        for coil in coils:
            grow(coil, 1 + 0.06 * wave(t, 5))
        for jar, x in flasks:
            jar.rotation_euler = (0, 0.10 * wave(t, 3, x), 0)
        for puff, phase, x, k in steam:
            life = (t + phase) % 1
            puff.location = (x + 0.10 * math.sin(k * 2.1 + TAU * life), -0.52, 0.40 + 0.70 * life)
            grow(puff, max(0.001, math.sin(math.pi * life)))
    return frame


def colossus(s):
    s.zoom(0.60, 0.03)
    street = material("street", (0.10, 0.11, 0.14), 0.9)
    lawn = material("lawn", (0.16, 0.42, 0.12), 0.8)
    window = glow("window", (1.0, 0.78, 0.30), 1.1)
    cone(1.35, 1.35, 0.10, (0, 0.05, -0.86), lawn, None)
    box((2.45, 0.34, 0.03), (0, -0.55, -0.80), 0.01, street, None)
    for k in range(7):
        box((0.16, 0.03, 0.012), (-1.05 + 0.35 * k, -0.55, -0.782), 0.004, s.pale, None)
    walls = [material("tower", c, 0.5, 0, 0.3) for c in ((0.35, 0.42, 0.55), (0.62, 0.38, 0.30), (0.75, 0.70, 0.60), (0.25, 0.32, 0.42))]
    dice = random.Random(21)
    for k, (x, y, high) in enumerate(((-1.02, 0.10, 0.52), (-0.76, 0.52, 0.80), (-0.94, 0.62, 0.62), (0.98, 0.12, 0.60), (0.78, 0.56, 0.86), (1.04, 0.56, 0.48), (0.30, 0.86, 0.66), (-0.30, 0.88, 0.58), (-1.04, -0.22, 0.30), (1.06, -0.22, 0.34))):
        wide = 0.24
        box((wide, wide, high), (x, y, -0.82 + high / 2), 0.012, walls[k % 4], None)
        for row in range(int(high / 0.11)):
            for column in (-0.06, 0.06):
                if dice.random() < 0.7:
                    box((0.055, 0.012, 0.05), (x + column, y - wide / 2 - 0.002, -0.76 + 0.11 * row), 0.003, window, None)
    planes = []
    for k in range(2):
        plane = empty("plane", (0, 0, 0))
        ball((0.26, 0.07, 0.07), (0, 0, 0), s.pale, plane)
        box((0.07, 0.30, 0.018), (0.01, 0, 0), 0.006, s.ruby, plane)
        box((0.05, 0.10, 0.07), (-0.11, 0, 0.03), 0.006, s.ruby, plane)
        planes.append((plane, k / 2))
    cars = [(box((0.15, 0.08, 0.07), (0, -0.55 + (0.07 if k % 2 else -0.07), -0.745), 0.02, (s.ruby, s.gold, s.pale, s.leaf)[k], None), k / 4, 1 if k % 2 else -1) for k in range(4)]
    dust = [(ball((0.20, 0.16, 0.14), (0, 0, 0), material("dust", (0.60, 0.55, 0.48), 1), None), side, k) for side in (-1, 1) for k in range(4)]
    s.wear("belt", "cape")

    def frame(i, t):
        step = wave(t)
        s.pose(legs=[26 * max(0, step), 26 * max(0, step), 26 * max(0, -step), 26 * max(0, -step)], scale=1.12, lift=-0.20 + 0.05 * abs(wave(t)), left=-20 + 26 * wave(t), right=-20 - 26 * wave(t), tilt=5 * wave(t), turn=5 * wave(t, 1, 0.25), squash=1 - 0.03 * abs(wave(t, 1, 0.25)), eyes=blink(i, 18))
        for plane, phase in planes:
            a = -TAU * (t + phase)
            plane.location = (1.12 * math.cos(a), 0.55 * math.sin(a), 0.74 + 0.10 * wave(t, 1, phase))
            plane.rotation_euler = (math.radians(18), 0, a - math.pi / 2)
        for car, phase, way in cars:
            car.location.x = way * (-1.1 + 2.2 * ((t + phase) % 1))
            grow(car, max(0.001, min(1, 10 * ((t + phase) % 1), 10 * (1 - (t + phase) % 1))))
        for puff, side, k in dust:
            life = (2 * t + (0 if side < 0 else 0.5) + 0.25) % 1
            puff.location = (side * (0.34 + 0.36 * life + 0.05 * k), -0.20 + 0.16 * k, -0.76 + 0.12 * life)
            grow(puff, max(0.001, math.sin(math.pi * life) * 0.9))
    return frame


def storm(s):
    s.zoom(0.70, 0.025)
    cloud = [material("cloud", c, 0.95, 0.1) for c in ((0.30, 0.33, 0.44), (0.42, 0.46, 0.58), (0.20, 0.22, 0.32))]
    bolt = glow("lightning", (1.0, 0.85, 0.20), 2.6)
    puffs = []
    for k, (x, y, z, r) in enumerate(((0, 0, -0.62, 1.0), (-0.58, 0.02, -0.60, 0.78), (0.58, 0.02, -0.60, 0.80), (-1.0, 0.05, -0.66, 0.50), (1.02, 0.05, -0.66, 0.52), (-0.30, -0.34, -0.66, 0.66), (0.34, -0.34, -0.66, 0.66), (0, 0.42, -0.50, 0.80))):
        puffs.append((ball((r, r * 0.86, r * 0.62), (x, y, z), cloud[k % 3], None), k))
    strikes = []
    for x, turn in ((-0.62, 0), (0.12, 1), (0.74, 2)):
        root = empty("strike", (x, -0.18, -0.86))
        for (ax, az), (bx, bz) in zip(((0, 0.10), (-0.10, -0.12), (0.04, -0.12)), ((-0.10, -0.12), (0.04, -0.12), (-0.06, -0.38))):
            part = box((math.hypot(bx - ax, bz - az) + 0.03, 0.05, 0.075), ((ax + bx) / 2, 0, (az + bz) / 2), 0.012, bolt, root)
            part.rotation_euler = (0, -math.atan2(bz - az, bx - ax), 0)
        strikes.append((root, turn))
    s.wear("viking", "beard", "cape")
    grip = s.grip(-1)
    cone(0.032, 0.032, 0.56, (-0.02, -0.12, 0.12), s.wood, grip)
    box((0.46, 0.24, 0.26), (-0.02, -0.12, 0.46), 0.045, metal("hammer", (0.50, 0.54, 0.62)), grip)
    box((0.06, 0.25, 0.27), (-0.02, -0.12, 0.46), 0.02, s.gold, grip)
    drops = [(ball((0.025, 0.025, 0.12), (0, 0, 0), material("rain", (0.45, 0.75, 1.0), 0.2, 0, 1), None), k / 20, -1.0 + 2.0 * ((k * 7) % 20) / 19, -0.4 + 0.7 * ((k * 3) % 7) / 6) for k in range(20)]
    s.twinkle([(-0.72, -0.4, 0.98, 0.0, 1.2), (1.0, 0.4, 0.80, 0.5, 0.9)])

    def frame(i, t):
        left = 48 + 14 * wave(t)
        s.pose(scale=0.88, lift=0.14 + 0.04 * wave(t), left=left, right=-4 + 10 * wave(t, 2), tilt=4 * wave(t), turn=5 * wave(t, 1, 0.2), eyes=blink(i, 24))
        grip.rotation_euler = (0, -math.radians(left) * 0.6, 0)
        for puff, k in puffs:
            grow(puff, 1 + 0.035 * wave(t, 1, k * 0.17))
        for root, turn in strikes:
            life = (3 * t + turn / 3) % 1
            root.scale = (max(0.001, 1 if life < 0.34 else 0),) * 3
        for drop, phase, x, y in drops:
            life = (2 * t + phase) % 1
            drop.location = (x, y, -0.84 - 0.42 * life)
            grow(drop, max(0.001, min(1, 6 * life, 6 * (1 - life))))
    return frame


def phoenix(s):
    s.zoom(0.66, 0.0)
    ember, blaze2, sun = glow("ember", (1.0, 0.14, 0.01), 1.5), glow("flame", (1.0, 0.42, 0.02), 1.8), glow("sunfire", (1.0, 0.82, 0.25), 2.2)
    wings = []
    for side in (-1, 1):
        wing = empty("wing", (side * 0.34, 0.30, 0.06), s.hero.plumes)
        for layer, (mat, shrink, near) in enumerate(((ember, 1.0, 0), (blaze2, 0.80, -0.05), (sun, 0.56, -0.10))):
            for k in range(6):
                lean = 28 + 19 * k
                length = (0.98 - 0.09 * k) * shrink
                feather = ball((0.21 * shrink, 0.07, length), (side * 0.5 * length * math.sin(math.radians(lean)), near, 0.5 * length * math.cos(math.radians(lean)) + 0.10), mat, wing)
                feather.rotation_euler = (0, math.radians(side * lean), 0)
        wings.append((wing, side))
    on = s.hero.body
    crest = []
    for k, (x, high, mat) in enumerate(((-0.20, 0.30, ember), (-0.08, 0.42, blaze2), (0.06, 0.48, sun), (0.19, 0.34, blaze2))):
        plume = cone(0.085, 0.008, high, (x, 0, 0.32 + high / 2), mat, on)
        plume.rotation_euler = (0, 0.25 * x / 0.2, 0)
        crest.append((plume, k))
    beak = cone(0.075, 0.006, 0.15, (0, -0.38, -0.03), s.gold, s.hero.visage)
    beak.rotation_euler = (math.pi / 2, 0, 0)
    tail = []
    for k in range(5):
        x = -0.32 + 0.16 * k
        tail.append((arc([(x * 0.4, 0.26, -0.26), (x, 0.36, -0.55), (x * 1.7, 0.40, -0.84), (x * 2.2 + 0.05, 0.36, -1.02)], 0.055, (ember, blaze2, sun)[k % 3], on), k))
    nest = empty("ring", (0, 0.1, -0.82))
    ring(0.80, 0.055, (1, 0.72, 1), (0, 0, 0), ember, nest)
    ring(0.66, 0.035, (1, 0.72, 1), (0, 0, 0.02), sun, nest)
    sparks2 = [(ball((0.07, 0.07, 0.11), (0, 0, 0), (ember, blaze2, sun)[k % 3], None), k / 26, TAU * k * 0.381) for k in range(26)]
    light((0, -0.8, -0.4), 22, 0.8, (1, 0.45, 0.12))

    def frame(i, t):
        flap = wave(t, 2)
        s.pose(scale=0.80, lift=0.30 + 0.09 * wave(t, 2, 0.25), left=18 + 22 * flap, right=18 + 22 * flap, turn=6 * wave(t), tilt=4 * wave(t, 1, 0.2), tuck=8, eyes=blink(i, 13))
        for wing, side in wings:
            wing.rotation_euler = (0, math.radians(-side * 17 * flap), math.radians(side * 8 * flap))
        for plume, k in crest:
            grow(plume, 1 + 0.12 * wave(t, 4, 0.23 * k))
        for spark, phase, turn in sparks2:
            life = (t + phase) % 1
            radius = 0.80 - 0.35 * life
            spark.location = (radius * math.cos(turn + 2 * life), 0.1 + 0.72 * radius * math.sin(turn + 2 * life), -0.80 + 1.75 * life)
            grow(spark, max(0.001, min(1, 8 * life) * (1 - life)))
        nest.rotation_euler = (0, 0, TAU * t)
    return frame


def diamond(s):
    s.zoom(0.70, -0.01)
    gem = material("diamond", (0.45, 0.85, 1.0), 0.04, 0.05, 1)
    gem.node_tree.nodes["Principled BSDF"].inputs["Metallic"].default_value = 0.35
    rose = material("rose-gem", (1.0, 0.35, 0.65), 0.05, 0.05, 1)
    lilac = material("lilac-gem", (0.60, 0.35, 1.0), 0.05, 0.05, 1)
    cave = material("cave", (0.10, 0.08, 0.20), 0.8)

    def crystal(x, y, z, wide, high, lean, mat, parent=None):
        root = empty("crystal", (x, y, z), parent)
        root.rotation_euler = (0, math.radians(lean), 0)
        for low, top, height, at in ((wide * 0.8, wide, high * 0.62, high * 0.31), (wide, 0.004, high * 0.38, high * 0.81)):
            bpy.ops.mesh.primitive_cone_add(vertices=6, radius1=low, radius2=top, depth=height)
            o = bpy.context.object
            o.data.materials.append(mat)
            o.parent = root
            o.location = (0, 0, at)
        return root

    ball((2.20, 1.45, 0.60), (0, 0.10, -0.90), cave, None)
    for x, y, wide, high, lean, mat in ((-0.98, 0.10, 0.15, 0.80, -24, gem), (-0.70, 0.42, 0.20, 1.25, -14, lilac), (-0.36, 0.62, 0.17, 1.50, -6, gem), (0.10, 0.70, 0.21, 1.78, 2, rose), (0.50, 0.58, 0.18, 1.45, 9, gem), (0.80, 0.38, 0.19, 1.15, 17, lilac), (1.02, 0.08, 0.14, 0.74, 26, rose), (-0.78, -0.36, 0.10, 0.36, -18, rose), (0.80, -0.38, 0.11, 0.40, 20, gem), (0.50, -0.56, 0.07, 0.24, 12, lilac), (-0.48, -0.56, 0.07, 0.24, -10, gem)):
        crystal(x, y, -0.74, wide, high, lean, mat)
    on = s.hero.body
    for k, (x, high, mat) in enumerate(((-0.30, 0.22, lilac), (-0.15, 0.32, gem), (0, 0.42, rose), (0.15, 0.32, gem), (0.30, 0.22, lilac))):
        crystal(x, 0, 0.30, 0.075, high, x * 40, mat, on)
    heart = empty("heart", (0, -0.36, -0.16), s.hero.front)
    for vertices, low, top, height, z in ((8, 0.10, 0.15, 0.06, 0.05), (8, 0.004, 0.15, 0.15, -0.055)):
        bpy.ops.mesh.primitive_cone_add(vertices=vertices, radius1=low if z < 0 else 0.15, radius2=top if z < 0 else 0.10, depth=height)
        o = bpy.context.object
        o.data.materials.append(rose)
        o.parent = heart
        o.location = (0, 0, z)
    floating = [(crystal(0, 0, 0, 0.07, 0.24, 0, (gem, rose, lilac)[k % 3]), k / 6) for k in range(6)]
    s.twinkle([(-0.62, -0.2, 0.62, 0.0, 1.2), (0.20, -0.2, 1.06, 0.25, 1.2), (0.92, -0.2, 0.42, 0.5, 1.1), (-1.02, -0.4, -0.05, 0.7, 1.0), (0.46, -0.6, -0.30, 0.85, 0.9), (0.02, -0.7, -0.02, 0.4, 0.8)])

    def frame(i, t):
        s.pose(scale=0.88, lift=0.08, left=14 + 12 * wave(t), right=14 - 12 * wave(t), turn=9 * wave(t), tilt=3 * wave(t, 1, 0.2), squash=1 + 0.02 * wave(t, 2), eyes=blink(i, 20))
        heart.scale = (1 + 0.14 * max(0, wave(t, 2)),) * 3
        for shard, phase in floating:
            a = TAU * (t + phase)
            shard.location = (1.10 * math.cos(a), 0.70 * math.sin(a), 0.36 + 0.10 * math.sin(2 * a))
            shard.rotation_euler = (0.4, TAU * t, a)
    return frame


def portal(s):
    s.zoom(0.68, 0.0)
    magenta, cyan, white = glow("rift", (1.0, 0.10, 0.75), 1.6), glow("rift2", (0.05, 0.75, 1.0), 1.7), glow("rift3", (0.92, 0.88, 1.0), 2.0)
    void = material("void2", (0.02, 0.005, 0.06), 1)
    gate = empty("gate", (0, 0.42, 0.10))
    gate.rotation_euler = (math.pi / 2, 0, 0)
    hole = cone(0.92, 0.92, 0.02, (0, 0, -0.10), void, gate)
    rings = []
    for k, (radius, thick, mat) in enumerate(((1.02, 0.075, magenta), (0.88, 0.035, white), (0.72, 0.040, cyan), (0.54, 0.030, magenta), (0.36, 0.022, cyan))):
        loop = empty("loop", (0, 0, 0.02 - 0.03 * k), gate)
        ring(radius, thick, (1, 1, 0.7), (0, 0, 0), mat, loop)
        for j in range(3 + k):
            a = TAU * j / (3 + k)
            ball((thick * 3.2,) * 3, (radius * math.cos(a), radius * math.sin(a), 0), mat, loop)
        rings.append((loop, 1 if k % 2 else -1, 1 + k % 2))
    stone = material("runestone", (0.22, 0.20, 0.30), 0.85)
    runes = []
    for k in range(7):
        a = math.pi + math.pi * k / 6
        slab = box((0.30, 0.34, 0.20), (1.16 * math.cos(a), 0.34, 0.10 + 1.16 * math.sin(a) * 0.86), 0.03, stone, None)
        slab.rotation_euler = (0, -a - math.pi / 2, 0)
        runes.append((ball((0.09, 0.05, 0.09), (1.16 * math.cos(a), 0.15, 0.10 + 1.16 * math.sin(a) * 0.86), cyan if k % 2 else magenta, None), k))
    s.wear("wizard", "cape")
    key = s.grip(1)
    stem = empty("key", (0.02, -0.14, 0.26), key)
    cone(0.030, 0.030, 0.46, (0, 0, 0), s.gold, stem)
    loop = ring(0.10, 0.030, (1, 1, 1), (0, 0, 0.32), s.gold, stem)
    loop.rotation_euler = (math.pi / 2, 0, 0)
    for z in (-0.18, -0.08):
        box((0.12, 0.04, 0.045), (0.07, 0, z), 0.012, s.gold, stem)
    pulled = [(s.coin((0, 0, 0), size=0.95), k / 10, TAU * k * 0.381) for k in range(10)]
    motes = [(ball((0.05, 0.05, 0.05), (0, 0, 0), (magenta, cyan, white)[k % 3], None), k / 24, TAU * k * 0.618) for k in range(24)]

    def frame(i, t):
        right = 20 + 12 * wave(t)
        s.pose(scale=0.80, lift=0.05 + 0.05 * wave(t), depth=-0.34, left=36 + 16 * wave(t, 2), right=right, tilt=4 * wave(t), turn=6 * wave(t, 1, 0.2), eyes=blink(i, 16))
        for loop, way, times in rings:
            loop.rotation_euler = (0, 0, way * times * TAU * t)
        for rune, k in runes:
            grow(rune, 0.75 + 0.45 * max(0, wave(t, 1, -k / 7)))
        for piece, phase, turn in pulled:
            life = (t + phase) % 1
            radius = 1.05 * (1 - life)
            piece.location = (radius * math.cos(turn + 3 * life), 0.05 + 0.34 * life, 0.10 + radius * math.sin(turn + 3 * life))
            piece.rotation_euler = (TAU * 2 * life, turn, 0)
            piece.scale = (0.95 * max(0.001, min(1, 7 * life) * (1 - life)),) * 3
        for mote, phase, turn in motes:
            life = (2 * t + phase) % 1
            radius = 1.12 - 0.95 * life
            mote.location = (radius * math.cos(turn + 4 * life), 0.22, 0.10 + radius * math.sin(turn + 4 * life))
            grow(mote, max(0.001, min(1, 6 * life, 4 * (1 - life))))
    return frame


def worlds(s):
    s.zoom(0.64, 0.0)
    ocean, land, ice = material("ocean", (0.03, 0.25, 0.80), 0.25, 0.1, 0.9), material("continent", (0.12, 0.52, 0.14), 0.8), material("ice", (0.93, 0.96, 1.0), 0.6)
    earth = empty("earth", (0, 0.10, -0.62))
    ball((1.50, 1.50, 1.50), (0, 0, 0), ocean, earth)
    dice = random.Random(33)
    for k in range(15):
        a, b = dice.uniform(0, TAU), dice.uniform(-1.0, 1.1)
        for j in range(4):
            aa, bb = a + dice.uniform(-0.28, 0.28), b + dice.uniform(-0.22, 0.22)
            r = 0.715
            ball((dice.uniform(0.24, 0.40),) * 2 + (dice.uniform(0.18, 0.30),), (r * math.cos(aa) * math.cos(bb), r * math.sin(aa) * math.cos(bb), r * math.sin(bb)), land, earth).scale = (0.30, 0.30, 0.26)
    ball((0.70, 0.70, 0.18), (0, 0, 0.70), ice, earth)
    veil = empty("veil", (0, 0.10, -0.62))
    for k in range(12):
        a, b = TAU * k / 12 + dice.uniform(-0.2, 0.2), dice.uniform(-0.5, 0.7)
        for j in range(3):
            ball((0.24 - 0.05 * abs(j - 1), 0.12, 0.10), (0.84 * math.cos(a + 0.13 * j) * math.cos(b), 0.84 * math.sin(a + 0.13 * j) * math.cos(b), 0.84 * math.sin(b)), s.pale, veil)
    orbs = []
    for k, (color, size) in enumerate((((0.90, 0.30, 0.08), 0.30), ((0.92, 0.70, 0.30), 0.36), ((0.35, 0.80, 0.85), 0.26), ((0.60, 0.25, 0.80), 0.30), ((0.85, 0.85, 0.88), 0.20))):
        orb = ball((size,) * 3, (0, 0, 0), material("orb", color, 0.45, 0.1, 0.5), None)
        if k == 1:
            belt = ring(0.82, 0.10, (1, 1, 0.2), (0, 0, 0), s.gold, orb)
            belt.rotation_euler = (math.radians(20), 0, 0)
        orbs.append((orb, k / 5))
    s.wear("crown", "cape")
    s.twinkle([(-1.15, 0.8, 0.95, 0.0, 1.0), (1.18, 0.8, 0.88, 0.35, 1.1), (-1.22, 0.7, -0.40, 0.6, 0.9), (1.24, 0.7, -0.50, 0.8, 0.9), (0.12, 0.9, 1.42, 0.5, 0.9)])

    def frame(i, t):
        s.pose(scale=0.72, lift=0.78, depth=0.02, left=44 + 14 * wave(t, 2), right=44 + 14 * wave(t, 2, 0.5), tilt=4 * wave(t), turn=5 * wave(t, 1, 0.2), eyes=blink(i, 23), smile=i > 34)
        earth.rotation_euler = (math.radians(12), 0, TAU * t)
        veil.rotation_euler = (math.radians(12), 0, TAU * t)
        for orb, phase in orbs:
            a = TAU * (t + phase)
            orb.location = (0.98 * math.cos(a), 0.30 * math.sin(a), 0.92 + 0.52 * math.sin(a) * 0.55 + 0.30 * abs(math.cos(a)) * -0.5)
            orb.rotation_euler = (0, 0, a)
    return frame


def temple(s):
    s.zoom(0.64, -0.02)
    marble = material("holy-marble", (0.92, 0.89, 0.83), 0.25, 0.05, 0.7)
    puff = material("heaven", (0.96, 0.97, 1.0), 0.9, 0.2)
    ray, core = glow("ray", (1.0, 0.74, 0.22), 1.5), glow("ray-core", (1.0, 0.92, 0.62), 2.0)
    disc = empty("sunburst", (0, 0.92, 0.42))
    disc.rotation_euler = (math.pi / 2, 0, 0)
    for k in range(20):
        a = TAU * k / 20
        spoke = box((0.52 if k % 2 else 0.34, 0.055, 0.03), ((1.02 if k % 2 else 0.92) * math.cos(a), (1.02 if k % 2 else 0.92) * math.sin(a), 0), 0.012, ray if k % 2 else core, disc)
        spoke.rotation_euler = (0, 0, a)
    ring(0.64, 0.04, (1, 1, 1), (0, 0, 0), core, disc)
    for k, (wide, z) in enumerate(((2.05, -0.66), (1.76, -0.55), (1.48, -0.44))):
        box((wide, 1.15 - 0.14 * k, 0.11), (0, 0.18, z), 0.02, marble, None)
    for side in (-1, 1):
        for y, x in ((0.40, 0.62), (0.05, 0.80)):
            cone(0.085, 0.075, 1.02, (side * x, y, 0.12), marble, None)
            box((0.24, 0.24, 0.07), (side * x, y, 0.64), 0.015, s.gold, None)
            box((0.24, 0.24, 0.07), (side * x, y, -0.37), 0.015, s.gold, None)
    clouds = []
    for k, (x, y, z, r) in enumerate(((-0.95, -0.12, -0.80, 0.66), (0.95, -0.12, -0.80, 0.68), (-0.42, -0.30, -0.84, 0.74), (0.42, -0.30, -0.84, 0.74), (0, 0.10, -0.86, 0.95), (-1.22, 0.20, -0.74, 0.42), (1.22, 0.20, -0.74, 0.42))):
        clouds.append((ball((r, r * 0.8, r * 0.52), (x, y, z), puff, None), k))
    s.wear("crown", "angel", "chain")
    grip = scepter(s)
    halo = empty("halo2", (0, 0, 0.74), s.hero.body)
    ring(0.30, 0.030, (1, 1, 1), (0, 0, 0), core, halo)
    orbit = empty("coins", (0, 0.1, 0.30))
    orbit.rotation_euler = (math.radians(27), math.radians(8), 0)
    coins = [s.coin((0, 0, 0), size=1.1, parent=orbit) for _ in range(10)]
    rain = [(s.coin((0, 0, 0), size=0.8), k / 12, -1.0 + 2.0 * ((k * 5) % 12) / 11, -0.4 + 0.9 * ((k * 7) % 12) / 11) for k in range(12)]
    s.twinkle([(-1.05, -0.2, 0.86, 0.0, 1.2), (1.08, -0.2, 0.92, 0.3, 1.2), (-0.62, -0.5, 0.20, 0.6, 1.0), (0.66, -0.5, 0.05, 0.8, 1.0), (0.05, 0.2, 1.46, 0.45, 1.0)])
    light((0, 0.6, 0.6), 18, 0.8, (1, 0.80, 0.45))

    def frame(i, t):
        right = 16 + 7 * wave(t, 2)
        s.pose(scale=0.80, lift=0.22 + 0.06 * wave(t), depth=-0.06, left=34 + 12 * wave(t), right=right, turn=5 * wave(t, 1, 0.2), tilt=3 * wave(t), tuck=6, eyes=blink(i, 26), smile=i < 14)
        grip.rotation_euler = (0, math.radians(right), 0)
        disc.rotation_euler = (math.pi / 2, TAU * t / 10, 0)
        halo.rotation_euler = (0.10 * wave(t), 0.10 * wave(t, 1, 0.25), 0)
        for cloud, k in clouds:
            grow(cloud, 1 + 0.03 * wave(t, 1, 0.15 * k))
        for k, piece in enumerate(coins):
            a = TAU * (k + t) / 10
            piece.location = (1.18 * math.cos(a), 0.86 * math.sin(a), 0)
            piece.rotation_euler = (math.pi / 2, 0, a + TAU * t)
        for piece, phase, x, y in rain:
            life = (t + phase) % 1
            piece.location = (x, y, 1.45 - 2.1 * life)
            piece.rotation_euler = (TAU * 2 * life, phase * 9, 0)
            piece.scale = (0.8 * max(0.001, min(1, 7 * life, 7 * (1 - life))),) * 3
    return frame


def search(s):
    s.zoom(0.82, 0.03)
    s.heap(0.50, -0.10, 0.50, 0.30, 110, 5)
    s.stack(-0.90, 0.02, 4, 2)
    s.stack(0.98, 0.34, 7, 3)
    grip = s.grip(1)
    glass = empty("magnifier", s.hero.hold, grip)
    cone(0.040, 0.034, 0.30, (0, 0, -0.02), s.wood, glass)
    cone(0.044, 0.044, 0.05, (0, 0, 0.15), s.amber, glass)
    hoop = ring(0.235, 0.036, (1, 1, 1), (0, 0, 0.41), s.gold, glass)
    hoop.rotation_euler = (math.pi / 2, 0, 0)
    pane = material("pane", (0.55, 0.85, 1.0), 0.05, 0, 1)
    pane.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.30
    lens = ball((0.44, 0.05, 0.44), (0, 0, 0.41), pane, glass)
    glint = ball((0.05, 0.03, 0.15), (-0.11, -0.05, 0.50), s.spark, glass)
    glint.rotation_euler = (0, math.radians(35), 0)
    flying = [(s.coin((0, 0, -9), size=0.95), k / 5, side, reach) for k, (side, reach) in enumerate(((1, 0.52), (-1, 0.55), (1, 0.30), (-1, 0.80), (1, 0.62)))]
    s.twinkle([(0.66, -0.62, -0.10, 0.0, 0.8), (0.30, -0.62, -0.24, 0.45, 0.7), (0.98, -0.10, 0.02, 0.7, 0.6)])

    def frame(i, t):
        look = wave(t)
        right = 16 + 12 * wave(t, 2, 0.1)
        s.pose(scale=0.98, slide=-0.24 + 0.08 * look, lift=0.03 + 0.05 * abs(wave(t, 2)), depth=0.12, turn=9 + 8 * look, tilt=6 + 4 * wave(t, 2), left=30 + 30 * wave(t, 2, 0.3), right=right, squash=1 + 0.02 * wave(t, 4), eyes=blink(i, 40), smile=i in range(26, 34))
        grip.rotation_euler = (0, math.radians(right * 0.6 - 4), 0)
        for piece, phase, side, reach in flying:
            life = (2 * t + phase) % 1
            piece.location = (0.50 + side * reach * life, (0.55 if side < 0 else -0.12 - 0.25 * life), -0.25 + 4.0 * life * (1 - life) * 0.80 - 0.25 * life)
            piece.rotation_euler = (TAU * life + phase, side * TAU * life, 0)
            piece.scale = (0.95 * max(0.001, min(1, 9 * life, 7 * (1 - life))),) * 3
    return frame


SCENES = {f.__name__: f for f in (sprout, balance, coffee, jog, desk, blaze, piggy, strong, throne, vault, cosmos, rocket, yacht, limo, dragon, volcano, monument, pharaoh, zen, blackhole, hourglass, abyss, lab, colossus, storm, phoenix, diamond, portal, worlds, temple, search)}


def main():
    out, size, *jobs = sys.argv[sys.argv.index("--") + 1:]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.preferences.addon_enable(module="cycles")
    scene = setup(int(size))
    layer = jobs.pop(0)[1:] if jobs[0].startswith("+") else None
    name, _, only = jobs[0].partition(":")
    stage = Stage(scene)
    frame = SCENES[name.replace("flat-", "")](stage)
    if name.startswith("flat-"):
        from guest import flatten
        flatten(stage.hero, scene)
    if layer:
        stage.hero.isolate(layer)
        scene.cycles.samples = 24
    for i in [int(k) for k in only.split(",")] if only else range(FRAMES):
        path = os.path.join(out, f"{name}_{i:02}.png")
        if os.path.exists(path):
            continue
        frame(30 * i / FRAMES, i / FRAMES)
        stage.shimmer(i / FRAMES)
        scene.render.filepath = path
        bpy.ops.render.render(write_still=True)
    if "HERO" in os.environ and not only and not name.startswith("flat-"):
        scene.render.resolution_x = scene.render.resolution_y = 512
        frame(POSTER / 2, POSTER / FRAMES)
        stage.shimmer(POSTER / FRAMES)
        scene.render.filepath = os.path.join(out, "big", f"{name}_00.png")
        bpy.ops.render.render(write_still=True)


main()

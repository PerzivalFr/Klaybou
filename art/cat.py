import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest
from garments import Wardrobe
from claude3d import FLOOR, TAU, arc, ball, box, cone, empty, finish, glow, material, mix, ring


def ear(side, fur, pink, parent):
    root = empty("ear", (side * 0.31, 0.02, 0.27), parent)
    root.rotation_euler = (math.radians(-8), math.radians(side * 20), 0)
    for size, y, mat, z in ((1.0, 0, fur, 0), (0.62, -0.055, pink, -0.015)):
        bpy.ops.mesh.primitive_cone_add(vertices=4, radius1=0.24, radius2=0.03, depth=0.40, rotation=(0, 0, math.radians(45)))
        o = bpy.context.object
        bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
        o.scale = (size, size * 0.46, size)
        o.location = (0, y, 0.10 + z)
        bevel = o.modifiers.new("bevel", "BEVEL")
        bevel.width = 0.07
        bevel.segments = 8
        soft = o.modifiers.new("soft", "SUBSURF")
        soft.levels = soft.render_levels = 2
        finish(o, mat, root)
    return root


class Cat:
    neck = ("bell", "bow", "scarf", "chain", "cape", "wings")

    def __init__(self):
        fur = material("fur", (0.78, 0.27, 0.075), 0.5, 0.18, 0.15)
        stripe = material("stripe", (0.46, 0.115, 0.03), 0.5, 0.12, 0.1)
        cream = material("cream", (0.90, 0.80, 0.68), 0.5, 0.2, 0.1)
        pink = material("pink", (0.85, 0.28, 0.26), 0.5, 0.2, 0.1)
        ink = material("ink", (0.012, 0.010, 0.010), 0.10, 0, 1)
        shine = material("shine", (1, 1, 1), 0.3)
        cheek = material("cheek", (0.88, 0.20, 0.14), 0.6, 0.2)
        shell = material("shell", (0.86, 0.84, 0.78), 0.3, 0, 0.5)
        self.fur, self.cream = fur, cream

        self.root = empty("root", (0, 0, FLOOR))
        self.body = empty("body", (0, 0, 0), self.root)
        ball((0.60, 0.50, 0.62), (0, 0.02, 0.31), fur, self.body)
        ball((0.40, 0.20, 0.44), (0, -0.155, 0.29), cream, self.body)

        self.feet = []
        for side in (-1, 1):
            foot = empty("foot", (side * 0.17, -0.10, 0.06), self.root)
            ball((0.23, 0.31, 0.15), (0, 0, 0), cream, foot)
            self.feet.append(foot)

        self.arms = []
        for side in (-1, 1):
            shoulder = empty("shoulder", (side * 0.235, -0.07, 0.47), self.body)
            limb = arc([(0, 0, 0.03), (side * 0.015, 0, -0.07), (side * 0.02, 0, -0.17), (side * 0.015, 0, -0.23)], 0.072, fur, shoulder)
            limb.data.use_fill_caps = True
            ball((0.165, 0.165, 0.15), (side * 0.015, -0.005, -0.25), cream, shoulder)
            ball((0.072, 0.03, 0.055), (side * 0.015, -0.080, -0.238), pink, shoulder)
            for x, z in ((-0.040, -0.285), (0, -0.300), (0.040, -0.285)):
                ball((0.030, 0.024, 0.034), (side * 0.015 + x, -0.068, z), pink, shoulder)
            self.arms.append(shoulder)

        self.head = empty("head", (0, -0.02, 0.86), self.body)
        ball((1.02, 0.82, 0.78), (0, 0, 0), fur, self.head)
        ball((0.46, 0.20, 0.27), (0, -0.335, -0.155), cream, self.head)
        self.ears = [ear(side, fur, pink, self.head) for side in (-1, 1)]
        for x, long, lean in ((-0.135, 0.19, -10), (0, 0.27, 0), (0.135, 0.19, 10)):
            mark = ball((0.075, 0.06, long), (x, -0.245, 0.275), stripe, self.head)
            mark.rotation_euler = (math.radians(-40), math.radians(lean), 0)
        for side in (-1, 1):
            for z, long in ((0.02, 0.17), (-0.09, 0.13)):
                mark = ball((0.05, long * 1.4, 0.062), (side * 0.468, -0.10, z), stripe, self.head)
                mark.rotation_euler = (0, 0, math.radians(side * -11))

        self.eyes, self.smiles, self.lids = [], [], []
        for side in (-1, 1):
            x = side * 0.215
            eye = empty("eye", (x, -0.365, 0.015), self.head)
            eye.rotation_euler = (0, 0, math.radians(side * 14))
            ball((0.165, 0.07, 0.225), (0, 0, 0), ink, eye)
            ball((0.062, 0.03, 0.075), (-0.028, -0.035, 0.052), shine, eye)
            ball((0.030, 0.02, 0.034), (0.030, -0.036, -0.055), shine, eye)
            self.eyes.append(eye)
            y = -0.392
            self.smiles.append(arc([(x - 0.085, y + 0.01, -0.02), (x - 0.05, y, 0.07), (x + 0.05, y, 0.07), (x + 0.085, y + 0.01, -0.02)], 0.022, ink, self.head))
            self.lids.append(arc([(x - 0.085, y + 0.01, 0.03), (x - 0.05, y, -0.04), (x + 0.05, y, -0.04), (x + 0.085, y + 0.01, 0.03)], 0.020, ink, self.head))
            ball((0.15, 0.04, 0.08), (side * 0.345, -0.305, -0.115), cheek, self.head).rotation_euler = (0, 0, math.radians(side * 34))
            for z, dz in ((-0.115, 0.03), (-0.165, -0.035)):
                arc([(side * 0.20, -0.40, z), (side * 0.30, -0.42, z + dz * 0.4), (side * 0.37, -0.41, z + dz), (side * 0.43, -0.385, z + dz * 1.7)], 0.0070, shell, self.head)
        ball((0.085, 0.05, 0.055), (0, -0.435, -0.095), pink, self.head)
        for side in (-1, 1):
            arc([(0, -0.437, -0.125), (side * 0.012, -0.44, -0.185), (side * 0.065, -0.43, -0.195), (side * 0.085, -0.42, -0.155)], 0.012, ink, self.head)
        self.mouth = ball((0.075, 0.04, 0.07), (0, -0.43, -0.205), material("mouth", (0.35, 0.03, 0.03), 0.5), self.head)

        self.tail = arc([(0, 0.2, 0.12)] * 6, 0.062, fur, self.body)
        self.tip = arc([(0, 0.2, 0.12)] * 4, 0.062, cream, self.body)
        for p, size in zip(self.tip.data.splines[0].points, (1.05, 1.15, 0.95, 0.12)):
            p.radius = size

        steel = material("steel", (0.62, 0.65, 0.70), 0.3, 0, 0.5)
        lamp = glow("lamp", (0.65, 0.82, 1.0), 1.6)
        laptop = empty("laptop", (0, -0.50, 0), self.root)
        lid = box((0.60, 0.03, 0.36), (0, -0.13, 0.20), 0.014, steel, laptop)
        lid.rotation_euler = (math.radians(14), 0, 0)
        logo = ball((0.09, 0.02, 0.08), (0, -0.155, 0.20), lamp, laptop)
        logo.rotation_euler = (math.radians(14), 0, 0)
        toes = [ball((0.032, 0.02, 0.036), (x, -0.165, z), lamp, laptop) for x, z in ((-0.055, 0.255), (-0.02, 0.275), (0.02, 0.275), (0.055, 0.255))]
        self.props = {
            "laptop": [lid, logo, *toes, box((0.60, 0.32, 0.03), (0, 0.04, 0.03), 0.014, steel, laptop)],
            "headset": [
                arc([(-0.53, 0, 0.0), (-0.56, 0, 0.42), (0, -0.02, 0.56), (0.56, 0, 0.42), (0.53, 0, 0.0)], 0.032, shell, self.head),
                ball((0.13, 0.28, 0.28), (-0.52, -0.02, 0.0), shell, self.head), ball((0.13, 0.28, 0.28), (0.52, -0.02, 0.0), shell, self.head),
                arc([(-0.54, -0.10, -0.08), (-0.53, -0.36, -0.24), (-0.32, -0.46, -0.27), (-0.20, -0.47, -0.25)], 0.014, shell, self.head), ball((0.08, 0.06, 0.06), (-0.17, -0.475, -0.245), ink, self.head)],
        }
        navy = material("navy", (0.06, 0.12, 0.42), 0.7, 0.05)
        self.cushion = [ball((1.50, 1.10, 0.30), (0, 0, 0.10), navy, self.root), ring(0.60, 0.085, (1.18, 0.88, 1), (0, 0, 0.14), material("trim", (0.10, 0.20, 0.62), 0.7), self.root)]
        self.marks = guest.letters(self.root)
        self.worn = self.wardrobe(ink)
        top = empty("top", (0, 0.0, 0.335), self.head)
        top.rotation_euler = (math.radians(6), math.radians(4), 0)
        throat, wing = empty("throat", (0, -0.01, 0.525), self.body), empty("wing", (0, 0.24, 0.42), self.body)
        self.grip = empty("grip", (0.015, -0.08, -0.25), self.arms[1])
        self.cup = empty("cup", (0.035, -0.09, -0.25), self.arms[1])
        for anchor, size in ((self.cup, 0.25), (top, 0.245), (throat, 0.205), (wing, 0.36), (self.grip, 0.25)):
            anchor.scale = (size,) * 3
        face = dict(head=self.head, x=0.215, y=-0.425, z=0.010, r=0.125, w=0.515, mouth=(-0.462, -0.140))
        self.worn.update(Wardrobe(top, throat, self.cup, wing, face).make("mug"))
        self.worn.update(Wardrobe(top, throat, self.grip, wing, face).make("chef", "pirate", "santa", "cowboy", "cap", "shades", "patch", "moustache", "scarf", "chain", "cape", "wings", "wand", "sword", "fish", "spoon"))

    def wardrobe(self, ink):
        gold = material("gold", (1.0, 0.60, 0.10), 0.22, 0, 0.6)
        gold.node_tree.nodes["Principled BSDF"].inputs["Metallic"].default_value = 0.85
        red = material("red", (0.72, 0.03, 0.05), 0.4, 0, 0.3)
        plum = material("plum", (0.17, 0.05, 0.42), 0.55, 0.05, 0.1)
        teal = material("teal", (0.02, 0.38, 0.42), 0.45, 0, 0.2)
        star = glow("star", (1.0, 0.80, 0.25), 1.1)
        witch = empty("witch", (0, 0.0, 0.335), self.head)
        witch.rotation_euler = (math.radians(6), math.radians(6), 0)
        brim = ball((0.80, 0.70, 0.075), (0, 0, 0.02), plum, witch)
        tall = [cone(0.225, 0.15, 0.17, (0, 0, 0.10), plum, witch), cone(0.15, 0.075, 0.16, (0.015, 0, 0.255), plum, witch), cone(0.075, 0.008, 0.15, (0.05, 0, 0.395), plum, witch)]
        tall[2].rotation_euler = (0, math.radians(20), 0)
        hat = [brim, *tall, ring(0.222, 0.028, (1, 1, 1), (0, 0, 0.055), gold, witch), ball((0.075, 0.03, 0.075), (-0.06, -0.195, 0.16), star, witch), ball((0.05, 0.03, 0.05), (0.07, -0.145, 0.25), star, witch)]
        crown = empty("crown", (0, 0, 0.39), self.head)
        crown.rotation_euler = (math.radians(4), math.radians(-6), 0)
        points = [ring(0.20, 0.034, (1, 1, 1), (0, 0, 0), gold, crown)]
        for k in range(7):
            a = TAU * k / 7 - math.pi / 2
            points += [cone(0.062, 0.008, 0.15, (0.20 * math.cos(a), 0.20 * math.sin(a), 0.075), gold, crown), ball((0.045, 0.045, 0.045), (0.20 * math.cos(a), 0.20 * math.sin(a), 0.155), red, crown)]
        glasses = []
        for side in (-1, 1):
            lens = ring(0.135, 0.018, (1, 1, 1), (side * 0.215, -0.425, 0.01), gold, self.head)
            lens.rotation_euler = (math.radians(90), 0, math.radians(side * 12))
            glasses += [lens, arc([(side * 0.345, -0.39, 0.03), (side * 0.43, -0.28, 0.05), (side * 0.49, -0.15, 0.06), (side * 0.515, -0.02, 0.06)], 0.013, gold, self.head)]
        glasses.append(arc([(-0.085, -0.45, 0.03), (-0.03, -0.475, 0.055), (0.03, -0.475, 0.055), (0.085, -0.45, 0.03)], 0.015, gold, self.head))
        collar = [ring(0.205, 0.036, (1.1, 0.95, 1), (0, -0.01, 0.525), red, self.body), ball((0.125, 0.125, 0.125), (0, -0.245, 0.455), gold, self.body), ball((0.03, 0.03, 0.05), (0, -0.308, 0.435), ink, self.body)]
        bow = []
        for side in (-1, 1):
            wing = cone(0.115, 0.035, 0.19, (side * 0.115, -0.245, 0.475), teal, self.body)
            wing.rotation_euler = (0, math.radians(-90 * side), 0)
            wing.scale = (1, 0.55, 1)
            bow.append(wing)
        bow += [ball((0.085, 0.085, 0.095), (0, -0.265, 0.475), teal, self.body), ring(0.205, 0.022, (1.1, 0.95, 1), (0, -0.01, 0.525), teal, self.body)]
        return {"wizard": hat, "crown": points, "glasses": glasses, "bell": collar, "bow": bow}

    def pose(self, lift=0.0, squash=1.0, lean=0.0, turn=0.0, nod=0.0, left=8.0, right=8.0, eyes=1.0, smile=False, prop=None, type=None, tail=0.0, slide=0.0, look=0.0, chat=0.0, rest=0.0, breath=0.0, snore=None, yaw=0.0, stride=0.0):
        squash = 1 + (squash - 1) * 0.6
        lift *= 0.4
        wide = 1 / math.sqrt(squash)
        bed = guest.smooth(rest * 1.6)
        self.root.location = (slide, 0, FLOOR + lift + 0.09 * bed)
        self.root.rotation_euler = (0, 0, math.radians(yaw))
        self.root.scale = (0.93 * wide, 0.93 * wide, 0.93 * squash)
        self.body.location = (0.20 * rest, 0.08 * rest, -0.03 * rest)
        self.body.scale = (1 + 0.42 * rest, 1 + 0.22 * rest, 1 - 0.10 * rest + 0.05 * breath * rest)
        self.body.rotation_euler = (0, math.radians(lean * 0.5), math.radians(turn * 0.4))
        self.head.location = (-0.26 * rest, -0.02 - 0.22 * rest, 0.86 - 0.47 * rest + 0.010 * breath)
        self.head.rotation_euler = (math.radians(nod + 5 * rest), math.radians(lean - 7 * rest), math.radians(turn))
        self.head.scale = (1 - 0.33 * rest, 1 - 0.22 * rest, 1 + 0.06 * rest)
        for arm, side, raised, beat in zip(self.arms, (-1, 1), (left, right), type or (0, 0)):
            forward = -62 - 9 * beat if type else -70 * rest
            arm.rotation_euler = (math.radians(forward if type or rest else -0.22 * raised), math.radians(-side * (raised if not type else -14)), 0)
            arm.scale = (1, 1, 1 + 0.42 * max(0, min(1, (raised - 40) / 60)) * (1 - rest))
        guest.carry(self.grip, self.cup, self.arms[1].rotation_euler.to_matrix(), 60 if yaw else mix(58, 36, max(0, min(1, right / 100))))
        for foot, side in zip(self.feet, (-1, 1)):
            foot.location = (side * 0.17, -0.10 + 0.15 * side * stride, 0.06 + 0.07 * max(0, side * math.cos(math.asin(max(-1, min(1, stride))))) * bool(stride))
        if stride:
            for arm, side in zip(self.arms, (-1, 1)):
                arm.rotation_euler.x = math.radians(34 * side * stride)
        for part in self.cushion:
            part.hide_render = bed <= 0.02
            part.location.z = {True: 0.0, False: 0.05}[part is self.cushion[0]]
            part.scale.z = max(bed, 0.01) * (0.30 if part is self.cushion[0] else 1)
        shut = eyes <= 0.01
        for eye in self.eyes:
            eye.scale = (1, 1, max(eyes, 0.1))
            eye.location.z = 0.015 + look
            for part in eye.children:
                part.hide_render = smile or shut or (eyes < 0.5 and part.active_material.name == "shine")
        for line in self.smiles:
            line.hide_render = shut or not smile
        for line in self.lids:
            line.hide_render = not shut
        self.mouth.scale = (0.075 * (0.7 + 0.3 * chat), 0.04, max(0.07 * chat, 0.001))
        self.mouth.hide_render = chat < 0.12 and not smile
        if smile:
            self.mouth.scale = (0.085, 0.04, 0.075)
        for name, parts in self.props.items():
            for part in parts:
                part.hide_render = name != prop
        swing = math.sin(TAU * tail)
        up = [(0.05, 0.22, 0.14), (0.26, 0.30, 0.10), (0.52, 0.26, 0.14), (0.68 + 0.03 * swing, 0.22, 0.30), (0.62 + 0.08 * swing, 0.20, 0.47), (0.68 + 0.13 * swing, 0.18, 0.64)]
        curl = [(0.10, 0.22, 0.20), (0.34, 0.22, 0.18), (0.44, 0.02, 0.17), (0.40, -0.20, 0.17), (0.24, -0.33, 0.17), (0.08, -0.36, 0.17)]
        spots = [tuple(mix(a, b, rest) for a, b in zip(p, q)) for p, q in zip(up, curl)]
        along = lambda k: tuple(mix(a, b, k) for a, b in zip(spots[-2], spots[-1]))
        guest.bend(self.tail, [*spots[:-1], along(0.62)])
        guest.bend(self.tip, [along(k) for k in (0.45, 0.75, 1.05, 1.30)])
        guest.drift(self.marks, snore, (0.22, -0.1, 0.92))


if __name__ == "__main__":
    guest.main(Cat, ("fur", "stripe"))

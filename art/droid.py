import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest
from garments import Wardrobe
from claude3d import FLOOR, TAU, arc, ball, box, cone, empty, glow, material, ring

HEIGHT = 0.70


class Droid:
    def __init__(self):
        shell = material("shell", (0.05, 0.50, 0.62), 0.28, 0.05, 0.6)
        white = material("white", (0.90, 0.92, 0.95), 0.30, 0.05, 0.5)
        dark = material("dark", (0.05, 0.06, 0.10), 0.35, 0, 0.4)
        glass = material("glass", (0.012, 0.016, 0.035), 0.08, 0, 1.0)
        light = glow("light", (0.03, 0.62, 0.95), 1.0)
        shine = glow("shine", (1, 1, 1), 2.5)
        blush = glow("blush", (1.0, 0.35, 0.50), 0.9)

        self.root = empty("root", (0, 0, FLOOR))
        self.head = empty("head", (0, 0, HEIGHT), self.root)
        ball((1.16, 1.12, 1.10), (0, 0, 0), shell, self.head).modifiers.new("smooth", "SUBSURF").render_levels = 2
        seam = ring(0.577, 0.007, (1, 0.955, 1), (0, 0.10, 0), dark, self.head)
        seam.rotation_euler = (math.radians(90), 0, 0)
        seam.scale = (0.985, 0.955, 1)
        ball((0.52, 0.52, 0.20), (0, 0, -0.485), white, self.head)
        ring(0.17, 0.035, (1, 1, 1), (0, 0, -0.575), dark, self.head)
        for size, y, mat in (((1.00, 0.52, 0.76), -0.335, white), ((0.90, 0.52, 0.66), -0.365, glass)):
            ball(size, (0, y, 0.02), mat, self.head).modifiers.new("smooth", "SUBSURF").render_levels = 2
        for side in (-1, 1):
            ear = empty("ear", (side * 0.565, 0.02, 0.05), self.head)
            for size, out, mat in ((0.30, 0.0, white), (0.20, 0.035, shell), (0.10, 0.060, light)):
                ball((0.13, size, size), (side * out, 0, 0), mat, ear)
            arc([(side * 0.01, 0.02, 0.10), (side * 0.03, 0.02, 0.24), (side * 0.07, 0.02, 0.36), (side * 0.11, 0.02, 0.44)], 0.018, white, ear)
            ball((0.095, 0.095, 0.095), (side * 0.115, 0.02, 0.46), light, ear)

        self.eyes, self.smiles, self.lids = [], [], []
        for side in (-1, 1):
            eye = empty("eye", (side * 0.165, -0.603, 0.05), self.head)
            eye.rotation_euler = (0, 0, math.radians(side * 12))
            ball((0.165, 0.035, 0.225), (0, 0, 0), light, eye)
            ball((0.055, 0.030, 0.065), (-0.030, -0.016, 0.050), shine, eye)
            self.eyes.append(eye)
            x = side * 0.165
            edge = 0.022
            self.smiles.append(arc([(x - 0.085, -0.612 + edge * (side < 0), 0.015), (x - 0.045, -0.622, 0.115), (x + 0.045, -0.622, 0.115), (x + 0.085, -0.612 + edge * (side > 0), 0.015)], 0.021, light, self.head))
            self.lids.append(arc([(x - 0.080, -0.612 + edge * (side < 0), 0.050), (x - 0.040, -0.622, 0.005), (x + 0.040, -0.622, 0.005), (x + 0.080, -0.612 + edge * (side > 0), 0.050)], 0.017, light, self.head))
            ball((0.095, 0.022, 0.045), (side * 0.285, -0.570, -0.085), blush, self.head).rotation_euler = (0, 0, math.radians(side * 24))
        self.lips = arc([(-0.050, -0.615, -0.085), (-0.022, -0.618, -0.118), (0.022, -0.618, -0.118), (0.050, -0.615, -0.085)], 0.012, light, self.head)
        self.laugh = ball((0.13, 0.03, 0.10), (0, -0.606, -0.105), light, self.head)
        for v in self.laugh.data.vertices:
            v.co.z *= 0.2 if v.co.z > 0 else 1.5
        self.voice = ball((0.10, 0.03, 0.10), (0, -0.606, -0.112), light, self.head)

        self.arms = []
        for side in (-1, 1):
            shoulder = empty("shoulder", (side * 0.60, -0.10, -0.16), self.head)
            ball((0.19, 0.19, 0.23), (0, 0, -0.20), white, shoulder)
            ball((0.155, 0.155, 0.10), (0, 0, -0.115), shell, shoulder)
            self.arms.append(shoulder)

        self.jet = [ring(0.19, 0.020, (1, 1, 1), (0, 0, 0.035), light, self.root), ring(0.09, 0.014, (1, 1, 1), (0, 0, 0.035), light, self.root)]
        steel = material("steel", (0.62, 0.65, 0.70), 0.3, 0, 0.5)
        laptop = empty("laptop", (0, -0.58, 0), self.root)
        lid = box((0.56, 0.03, 0.32), (0, -0.13, 0.18), 0.014, steel, laptop)
        logo = ball((0.09, 0.02, 0.09), (0, -0.152, 0.19), light, laptop)
        for o in (lid, logo):
            o.rotation_euler = (math.radians(14), 0, 0)
        self.props = {
            "laptop": [lid, logo, box((0.56, 0.30, 0.03), (0, 0.04, 0.03), 0.014, steel, laptop)],
            "headset": [
                arc([(-0.62, 0.02, 0.05), (-0.64, 0.02, 0.56), (0, 0.02, 0.78), (0.64, 0.02, 0.56), (0.62, 0.02, 0.05)], 0.036, dark, self.head),
                ball((0.17, 0.33, 0.33), (-0.625, 0.0, 0.05), dark, self.head), ball((0.17, 0.33, 0.33), (0.625, 0.0, 0.05), dark, self.head),
                arc([(-0.62, -0.12, -0.05), (-0.58, -0.45, -0.22), (-0.38, -0.62, -0.26), (-0.22, -0.645, -0.24)], 0.014, dark, self.head), ball((0.085, 0.065, 0.065), (-0.20, -0.65, -0.235), dark, self.head)],
        }
        self.dock = [ball((1.05, 0.95, 0.16), (0, 0, 0.02), dark, self.root), ring(0.43, 0.022, (1.05, 0.95, 1), (0, 0, 0.075), light, self.root)]
        self.marks = guest.letters(self.root)
        self.worn = self.wardrobe(dark, white)
        top, throat, wing = empty("hat", (0, 0.02, 0.475), self.head), empty("throat", (0, 0, -0.375), self.head), empty("wing", (0, 0.40, 0.02), self.head)
        pack = empty("pack", (0, 0.30, -0.30), self.head)
        self.grip = empty("grip", (0, -0.08, -0.20), self.arms[1])
        self.cup = empty("cup", (0.05, -0.09, -0.20), self.arms[1])
        for anchor, size in ((self.cup, 0.25), (top, 0.31), (throat, 0.40), (wing, 0.46), (pack, 0.42), (self.grip, 0.25)):
            anchor.scale = (size,) * 3
        face = dict(head=self.head, x=0.175, y=-0.635, z=0.055, r=0.135, w=0.590, mouth=(-0.640, -0.085))
        self.worn.update(Wardrobe(top, throat, self.grip, wing, face).make("wizard", "crown", "chef", "pirate", "santa", "cowboy", "cap", "patch", "moustache", "wings", "wand", "sword", "spoon", "wrench"))
        self.worn.update(Wardrobe(top, throat, self.cup, wing, face).make("mug"))
        self.worn.update(Wardrobe(top, throat, self.grip, pack, face).make("jetpack"))

    def wardrobe(self, dark, white):
        red = material("red", (0.72, 0.03, 0.05), 0.45, 0, 0.2)
        yellow = material("yellow", (0.95, 0.55, 0.04), 0.45, 0, 0.2)
        gold = material("gold", (1.0, 0.60, 0.10), 0.22, 0, 0.6)
        iron = material("iron", (0.45, 0.48, 0.55), 0.28, 0, 0.5)
        horn = material("horn", (0.88, 0.80, 0.62), 0.5, 0.1)
        wool = material("wool", (0.90, 0.16, 0.10), 0.85, 0.08)
        top = empty("top", (0, 0.03, 0.40), self.head)
        cap = [ball((0.76, 0.76, 0.42), (0, 0, 0.02), red, top), ring(0.365, 0.030, (1, 1, 1), (0, 0, 0.03), yellow, top), cone(0.022, 0.016, 0.12, (0, 0, 0.27), dark, top), ball((0.06, 0.06, 0.05), (0, 0, 0.335), yellow, top)]
        for side in (-1, 1):
            blade = ball((0.27, 0.085, 0.025), (side * 0.145, 0, 0.335), yellow, top)
            blade.rotation_euler = (math.radians(side * 22), 0, 0)
            cap.append(blade)
        helmet = [ball((0.88, 0.88, 0.50), (0, 0, -0.03), iron, top), ring(0.425, 0.038, (1, 1, 1), (0, 0, -0.01), gold, top), ball((0.07, 0.07, 0.07), (0, 0, 0.225), gold, top)]
        for side in (-1, 1):
            tusk = arc([(side * 0.36, 0, 0.08), (side * 0.52, 0, 0.09), (side * 0.60, 0, 0.20), (side * 0.56, 0, 0.36)], 0.062, horn, top)
            for p, size in zip(tusk.data.splines[0].points, (1.15, 1.0, 0.7, 0.08)):
                p.radius = size
            helmet.append(tusk)
        glasses = [arc([(-0.055, -0.655, 0.075), (-0.02, -0.670, 0.095), (0.02, -0.670, 0.095), (0.055, -0.655, 0.075)], 0.018, yellow, self.head)]
        for side in (-1, 1):
            rim = ring(0.145, 0.024, (1, 1, 1), (side * 0.190, -0.640, 0.055), yellow, self.head)
            rim.rotation_euler = (math.radians(90), 0, math.radians(side * 14))
            glasses += [rim, arc([(side * 0.33, -0.60, 0.08), (side * 0.47, -0.46, 0.09), (side * 0.55, -0.28, 0.09), (side * 0.585, -0.10, 0.08)], 0.018, yellow, self.head)]
        bow = []
        for side in (-1, 1):
            wing = cone(0.125, 0.035, 0.20, (side * 0.12, -0.47, -0.40), red, self.head)
            wing.rotation_euler = (0, math.radians(-90 * side), 0)
            wing.scale = (1, 0.55, 1)
            bow.append(wing)
        bow.append(ball((0.09, 0.10, 0.10), (0, -0.49, -0.40), red, self.head))
        scarf = [ring(0.440, 0.075, (1.02, 1.0, 0.95), (0, 0, -0.375), wool, self.head), ball((0.17, 0.13, 0.16), (0.20, -0.455, -0.385), wool, self.head)]
        for x, long, tilt in ((0.17, 0.25, 8), (0.255, 0.20, -12)):
            tail = box((0.115, 0.045, long), (x, -0.505, -0.45 - long / 2), 0.02, wool, self.head)
            tail.rotation_euler = (math.radians(-8), math.radians(tilt), 0)
            scarf.append(tail)
        return {"propeller": cap, "viking": helmet, "glasses": glasses, "bow": bow, "scarf": scarf}

    def pose(self, lift=0.0, squash=1.0, lean=0.0, turn=0.0, nod=0.0, left=8.0, right=8.0, eyes=1.0, smile=False, prop=None, type=None, tail=0.0, slide=0.0, look=0.0, chat=0.0, rest=0.0, breath=0.0, snore=None, yaw=0.0, stride=0.0):
        squash = 1 + (squash - 1) * 0.45
        wide = 1 / math.sqrt(squash)
        size = 0.86
        self.root.location = (slide, 0, FLOOR)
        self.root.rotation_euler = (0, 0, math.radians(yaw))
        self.root.scale = (size,) * 3
        hover = 0.025 * math.sin(TAU * tail) * (1 - rest)
        self.head.location = (0, 0, HEIGHT + 0.06 + 1.1 * lift + hover - 0.13 * rest + 0.008 * breath)
        self.head.scale = (wide, wide, squash)
        self.head.rotation_euler = (math.radians(nod + 5 * rest), math.radians(1.2 * lean), math.radians(turn))
        for arm, side, raised, beat in zip(self.arms, (-1, 1), (left, right), type or (0, 0)):
            forward = -34 - 10 * beat if type else 0
            arm.rotation_euler = (math.radians(forward), math.radians(-side * (raised if not type else -26)), 0)
            arm.location.y = -0.30 if type else -0.10
        guest.carry(self.grip, self.cup, self.arms[1].rotation_euler.to_matrix(), 62 if yaw else guest.mix(30, 46, max(0, min(1, right / 100))))
        if yaw:
            self.head.rotation_euler.x += math.radians(11)
            for arm, side in zip(self.arms, (-1, 1)):
                arm.rotation_euler.x = math.radians(30 + 14 * side * stride)
        for k, part in enumerate(self.jet):
            part.hide_render = rest > 0.5
            part.scale = (1 + 1.5 * lift - 0.10 * math.sin(TAU * tail + k),) * 3
        for part in self.dock:
            part.hide_render = rest <= 0.16
        shut = eyes <= 0.01
        for eye in self.eyes:
            eye.scale = (1, 1, max(eyes, 0.12))
            eye.location.z = 0.05 + look
            for part in eye.children:
                part.hide_render = smile or shut or (eyes < 0.5 and part.active_material.name == "shine")
        for line in self.smiles:
            line.hide_render = shut or not smile
        for line in self.lids:
            line.hide_render = not shut
        self.laugh.hide_render = not smile
        talking = (prop == "headset" or chat > 0) and not smile
        self.voice.hide_render = not talking
        self.voice.scale = (0.125 - 0.035 * chat, 0.03, 0.022 + 0.085 * chat)
        self.lips.hide_render = smile or talking
        for name, parts in self.props.items():
            for part in parts:
                part.hide_render = name != prop
        guest.drift(self.marks, snore, (0.30, -0.1, 1.15))


if __name__ == "__main__":
    guest.main(Droid, ("shell",))

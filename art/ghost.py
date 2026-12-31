import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest
from blob import blob
from garments import Wardrobe
from claude3d import FLOOR, TAU, arc, ball, box, empty, finish, glow, material, mix, ring, smooth

HEIGHT, ROWS, AROUND = 0.66, 72, 120


class Ghost:
    def __init__(self):
        self.root = empty("root", (0, 0, FLOOR))
        self.head = empty("head", (0, 0, HEIGHT), self.root)
        veil = material("veil", (0.78, 0.84, 1.0), 0.40, 0, 0.25)
        nodes, links = veil.node_tree.nodes, veil.node_tree.links
        shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
        shader.inputs["Emission Color"].default_value = (0.42, 0.55, 1.0, 1)
        shader.inputs["Emission Strength"].default_value = 0.15
        place, split, span, self.fade = (nodes.new("ShaderNode" + kind) for kind in ("TexCoord", "SeparateXYZ", "MapRange", "Math"))
        self.fade.operation = "MULTIPLY"
        links.new(place.outputs["Object"], split.inputs[0])
        links.new(split.outputs["Z"], span.inputs["Value"])
        for name, value in (("From Min", -0.60), ("From Max", -0.18), ("To Min", 0.42), ("To Max", 1.0)):
            span.inputs[name].default_value = value
        links.new(span.outputs["Result"], self.fade.inputs[0])
        links.new(self.fade.outputs[0], shader.inputs["Alpha"])
        faces = [(r * AROUND + a, r * AROUND + (a + 1) % AROUND, (r + 1) * AROUND + (a + 1) % AROUND, (r + 1) * AROUND + a) for r in range(ROWS - 1) for a in range(AROUND)]
        mesh = bpy.data.meshes.new("veil")
        mesh.from_pydata([(0.001 * i, 0, 0) for i in range(ROWS * AROUND)], [], faces)
        self.veil = bpy.data.objects.new("veil", mesh)
        bpy.context.collection.objects.link(self.veil)
        finish(self.veil, veil, self.head)
        self.flow(0, 0, 0)

        ink = material("ink", (0.012, 0.010, 0.016), 0.10, 0, 1)
        shine = glow("shine", (1, 1, 1), 1.4)
        blush = material("blush", (0.95, 0.42, 0.58), 0.6, 0.2)
        red = material("tongue", (0.88, 0.22, 0.30), 0.5, 0.2)
        self.arms = []
        for side in (-1, 1):
            shoulder = empty("shoulder", (side * 0.40, -0.12, -0.08), self.head)
            blob([((0.19, 0.18, 0.22), (0, 0, -0.06)), ((0.165, 0.165, 0.20), (0, 0, -0.17))], veil, shoulder, 0.012, 6)
            self.arms.append(shoulder)
        self.eyes, self.smiles, self.lids = [], [], []
        for side in (-1, 1):
            x = side * 0.150
            eye = empty("eye", (x, -0.402, 0.085), self.head)
            eye.rotation_euler = (0, 0, math.radians(side * 18))
            ball((0.118, 0.045, 0.172), (0, 0, 0), ink, eye)
            ball((0.044, 0.024, 0.056), (-0.021, -0.019, 0.038), shine, eye)
            ball((0.020, 0.016, 0.024), (0.024, -0.020, -0.036), shine, eye)
            self.eyes.append(eye)
            near = -0.418
            self.smiles.append(arc([(x - 0.066, near + 0.022 * (side < 0), 0.055), (x - 0.036, near - 0.008, 0.132), (x + 0.036, near - 0.008, 0.132), (x + 0.066, near + 0.022 * (side > 0), 0.055)], 0.017, ink, self.head))
            self.lids.append(arc([(x - 0.064, near + 0.022 * (side < 0), 0.092), (x - 0.034, near - 0.008, 0.050), (x + 0.034, near - 0.008, 0.050), (x + 0.064, near + 0.022 * (side > 0), 0.092)], 0.014, ink, self.head))
            ball((0.095, 0.025, 0.052), (side * 0.262, -0.352, -0.030), blush, self.head).rotation_euler = (0, 0, math.radians(side * 38))
        self.mouth = ball((0.085, 0.035, 0.095), (0, -0.425, -0.050), ink, self.head)
        self.tongue = ball((0.055, 0.030, 0.040), (0, -0.437, -0.074), red, self.head)

        steel = material("steel", (0.62, 0.65, 0.70), 0.3, 0, 0.5)
        dark = material("dark", (0.05, 0.06, 0.10), 0.35, 0, 0.4)
        lamp = glow("lamp", (0.65, 0.82, 1.0), 1.4)
        laptop = empty("laptop", (0, -0.56, 0), self.root)
        lid = box((0.56, 0.03, 0.32), (0, -0.13, 0.18), 0.014, steel, laptop)
        logo = ball((0.08, 0.02, 0.08), (0, -0.152, 0.19), lamp, laptop)
        for o in (lid, logo):
            o.rotation_euler = (math.radians(14), 0, 0)
        self.props = {
            "laptop": [lid, logo, box((0.56, 0.30, 0.03), (0, 0.04, 0.03), 0.014, steel, laptop)],
            "headset": [
                arc([(-0.455, 0, 0.08), (-0.47, 0, 0.42), (0, 0, 0.545), (0.47, 0, 0.42), (0.455, 0, 0.08)], 0.030, dark, self.head),
                ball((0.13, 0.25, 0.25), (-0.455, -0.01, 0.08), dark, self.head), ball((0.13, 0.25, 0.25), (0.455, -0.01, 0.08), dark, self.head),
                arc([(-0.46, -0.10, 0.0), (-0.43, -0.34, -0.10), (-0.28, -0.44, -0.13), (-0.16, -0.455, -0.11)], 0.012, dark, self.head), ball((0.070, 0.055, 0.055), (-0.14, -0.458, -0.105), dark, self.head)],
        }
        fluff = material("cloud", (0.88, 0.91, 1.0), 0.8, 0.2)
        puffs = [((0.52, 0.50, 0.30), (-0.34, -0.02, 0.10)), ((0.60, 0.56, 0.36), (0.02, -0.06, 0.11)), ((0.50, 0.48, 0.30), (0.37, 0.0, 0.10)), ((0.34, 0.36, 0.22), (-0.60, 0.04, 0.08)), ((0.34, 0.36, 0.22), (0.62, 0.05, 0.08)), ((0.44, 0.40, 0.26), (-0.16, -0.24, 0.07)), ((0.42, 0.40, 0.24), (0.22, -0.24, 0.07)), ((0.60, 0.50, 0.28), (0, 0.22, 0.09))]
        self.cloud = [blob(puffs, fluff, self.root, 0.022, 6)]
        self.marks = guest.letters(self.root)
        top, throat, wing = empty("hat", (0, 0.02, 0.400), self.head), empty("throat", (0, 0.01, -0.165), self.head), empty("wing", (0, 0.36, -0.08), self.head)
        loose = empty("loose", (0, -0.015, -0.165), self.head)
        jewel = empty("jewel", (0, -0.015, -0.150), self.head)
        self.grip = empty("grip", (0, -0.06, -0.20), self.arms[1])
        self.cup = empty("cup", (0.05, -0.08, -0.17), self.arms[1])
        for anchor, size in ((self.cup, 0.24), (top, 0.222), (throat, 0.330), (wing, 0.33), (loose, 0.362), (jewel, 0.405), (self.grip, 0.212)):
            anchor.scale = (size,) * 3
        face = dict(head=self.head, x=0.155, y=-0.440, z=0.088, r=0.112, w=0.455, mouth=(-0.458, -0.030))
        self.worn = Wardrobe(top, throat, self.grip, wing, face).make("wizard", "crown", "chef", "pirate", "santa", "cowboy", "cap", "shades", "moustache", "wings", "wand", "sword", "spoon")
        self.worn.update(Wardrobe(top, throat, self.cup, wing, face).make("mug"))
        self.worn.update(Wardrobe(top, loose, self.grip, wing, dict(face, w=0.385)).make("patch", "scarf", "cape"))
        for v in self.worn["cape"][0].data.vertices:
            v.co.x *= 1 + 0.115 * v.co.z
            v.co.z *= 0.78
        self.worn.update(Wardrobe(top, jewel, self.grip, wing, face).make("chain"))
        for o in self.worn["chain"]:
            o.location.z *= 0.6
        for o in self.worn["chain"][-2:]:
            o.scale = o.scale * 0.8
        self.worn.update(self.trinkets())

    def trinkets(self):
        gold, red, teal = material("gold", (1.0, 0.60, 0.10), 0.22, 0, 0.6), material("red", (0.72, 0.03, 0.05), 0.45, 0, 0.2), material("teal", (0.02, 0.38, 0.42), 0.45, 0, 0.2)
        glasses = [arc([(-0.050, -0.452, 0.105), (-0.018, -0.464, 0.122), (0.018, -0.464, 0.122), (0.050, -0.452, 0.105)], 0.012, gold, self.head)]
        for side in (-1, 1):
            rim = ring(0.108, 0.015, (1, 1, 1.05), (side * 0.158, -0.434, 0.088), gold, self.head)
            rim.rotation_euler = (math.radians(90), 0, math.radians(side * 18))
            glasses += [rim, arc([(side * 0.258, -0.395, 0.10), (side * 0.355, -0.30, 0.115), (side * 0.430, -0.17, 0.12), (side * 0.452, -0.04, 0.12)], 0.011, gold, self.head)]
        bow = []
        for side in (-1, 1):
            loop = empty("loop", (side * 0.115, -0.452, -0.180), self.head)
            wing = blob([((0.10, 0.07, 0.09), (-side * 0.045, 0, 0)), ((0.14, 0.09, 0.155), (side * 0.030, 0, 0)), ((0.09, 0.08, 0.175), (side * 0.070, 0, 0))], teal, loop, 0.008, 4)
            bow.append(wing)
        bow.append(ball((0.075, 0.075, 0.085), (0, -0.468, -0.180), teal, self.head))
        halo = ring(0.235, 0.026, (1, 1, 1), (0, 0.02, 0.60), glow("halo", (1.0, 0.80, 0.28), 1.3), self.head)
        halo.rotation_euler = (math.radians(10), 0, 0)
        return {"glasses": glasses, "bow": bow, "halo": [halo]}

    # Le bas du drap ondule tout seul, et traîne derrière quand il avance.
    def flow(self, phase, drag, sway):
        flat = []
        for r in range(ROWS):
            t = r / (ROWS - 1)
            z = 1.04 * (1 - t ** 1.7) - 0.60
            up = min(max(z / 0.44, 0), 1)
            wide = 0.44 * math.sqrt(1 - up * up) if z > 0 else 0.44 + 0.035 * smooth(-z / 0.6)
            low = smooth((-0.14 - z) / 0.42)
            for a in range(AROUND):
                angle = TAU * a / AROUND
                fold = math.cos(6 * angle + 0.5)
                far = wide * (1 + 0.115 * low * fold)
                ripple = 0.026 * low * math.sin(TAU * phase + 2 * angle)
                flat.extend((far * math.cos(angle) + low * low * (sway + 0.030 * math.sin(TAU * phase)) + ripple, 0.92 * far * math.sin(angle) + low * low * drag, z + 0.095 * low * low * math.cos(6 * angle + 0.5 + math.pi)))
        self.veil.data.vertices.foreach_set("co", flat)
        self.veil.data.update()

    def pose_for(self, name, i):
        if name != "play":
            return guest.pose_for(name, i)
        t = i / guest.LENGTHS["play"]
        gone = smooth((t - 0.10) / 0.16) * smooth((0.60 - t) / 0.06)
        boo = smooth((t - 0.56) / 0.06) * smooth((0.88 - t) / 0.14)
        jump = math.sin(math.pi * min(max((t - 0.56) / 0.22, 0), 1))
        return dict(tail=3 * t, gone=gone, boo=boo, lift=0.10 * jump, squash=1 + 0.10 * boo - 0.10 * smooth((t - 0.48) / 0.08) * (t < 0.58), left=8 + 104 * boo, right=8 + 104 * boo, turn=14 * math.sin(TAU * 2 * t) * gone, lean=5 * math.sin(TAU * 6 * t) * boo, eyes=1)

    def pose(self, lift=0.0, squash=1.0, lean=0.0, turn=0.0, nod=0.0, left=8.0, right=8.0, eyes=1.0, smile=False, prop=None, type=None, tail=0.0, slide=0.0, look=0.0, chat=0.0, rest=0.0, breath=0.0, snore=None, yaw=0.0, stride=0.0, gone=0.0, boo=0.0):
        squash = 1 + (squash - 1) * 0.7
        wide = 1 / math.sqrt(squash)
        bed = smooth(rest * 1.6)
        hover = 0.030 * math.sin(TAU * tail) * (1 - rest)
        self.root.location = (slide, 0, FLOOR)
        self.root.rotation_euler = (0, 0, math.radians(yaw))
        self.root.scale = (1.0,) * 3
        self.head.location = (0, 0, HEIGHT + 0.03 + 0.8 * lift + hover + 0.03 * rest + 0.012 * breath)
        self.head.scale = (wide * (1 + 0.05 * rest), wide * (1 + 0.05 * rest), squash * (1 - 0.13 * rest + 0.02 * breath))
        self.head.rotation_euler = (math.radians(nod + 6 * rest), math.radians(1.1 * lean - 6 * rest), math.radians(turn))
        if yaw:
            self.head.rotation_euler.x += math.radians(13)
        self.flow(tail, 0.26 if yaw else 0, -0.010 * lean)
        self.fade.inputs[1].default_value = 1 - 0.90 * gone
        for arm, side, raised, beat in zip(self.arms, (-1, 1), (left, right), type or (0, 0)):
            forward = -46 - 12 * beat if type else -20 * rest
            arm.rotation_euler = (math.radians(forward), math.radians(-side * (34 + raised if not type else -6)), 0)
            arm.location = (side * (0.27 if type else 0.40), -0.32 if type else -0.12, -0.22 if type else -0.08)
        guest.carry(self.grip, self.cup, self.arms[1].rotation_euler.to_matrix(), 62 if yaw else mix(22, 40, min(right / 100, 1)))
        for part in self.cloud:
            part.hide_render = bed <= 0.02
            part.scale = (0.7 + 0.3 * bed, 0.7 + 0.3 * bed, max(bed, 0.05) * (1 + 0.04 * breath))
        shut = eyes <= 0.01
        for eye in self.eyes:
            eye.scale = (1 + 0.18 * boo, 1, max(eyes, 0.12) * (1 + 0.18 * boo))
            eye.location.z = 0.085 + look
            for part in eye.children:
                part.hide_render = smile or shut or (eyes < 0.5 and part.active_material.name == "shine")
        for line in self.smiles:
            line.hide_render = shut or not smile
        for line in self.lids:
            line.hide_render = not shut
        loud = max(chat, boo)
        self.mouth.hide_render = self.tongue.hide_render = shut and rest > 0.5
        self.mouth.scale = (0.075 + 0.035 * loud + 0.040 * smile, 0.035, 0.058 + 0.070 * loud + 0.030 * smile)
        self.tongue.scale = (self.mouth.scale.x * 0.66, 0.030, self.mouth.scale.z * 0.42)
        self.tongue.location.z = -0.050 - self.mouth.scale.z * 0.27
        for name, parts in self.props.items():
            for part in parts:
                part.hide_render = name != prop
        guest.drift(self.marks, snore, (0.30, -0.1, 1.05))


if __name__ == "__main__":
    guest.main(Ghost, ("veil",))

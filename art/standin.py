import math

import bpy
from mathutils import Vector

from claude3d import FLOOR, Character, ball, box, cone, empty, glow, ring

PLACES = {"visage": ("monocle", "beard"), "throat": ("chain",), "collar": ("bow",), "back": ("cape",)}


# Une autre mascotte dans les scènes de Klaybou : son squelette reste, invisible, et porte les objets de la scène.
class StandIn(Character):
    fit = 0.80
    hold = (0.02, -0.13, 0.13)
    visage = throat = front = back = plumes = None

    def __init__(self):
        before = set(bpy.data.objects)
        super().__init__()
        gear = {o for parts in (*self.worn.values(), self.props["shades"]) for o in parts}
        for o in set(bpy.data.objects) - before - gear:
            if o.type in ("MESH", "CURVE", "FONT"):
                bpy.data.objects.remove(o)
        for o in gear:
            o.hide_render = True
        self.smiles, self.eyes = [], []
        known = set(bpy.data.materials)
        self.actor = self.hire()
        self.coat = {m for m in set(bpy.data.materials) - known if m.name.split(".")[0] in self.tinted}
        for parts in self.actor.worn.values():
            for o in parts:
                bpy.data.objects.remove(o)
        self.actor.worn = {}
        self.actor.root.parent = self.root
        spot, size = self.mount
        self.holder = empty("mount", spot, self.actor.head)
        self.holder.scale = (size,) * 3
        self.body.parent = self.holder
        self.body.location = (0, 0, 0)
        self.visage = self.anchor(self.actor.head, *self.face)
        self.throat = self.anchor(self.trunk(), *self.necklace)
        self.collar = self.anchor(self.trunk(), *self.tie)
        self.front = self.anchor(self.trunk(), *self.jewel)
        self.back = self.anchor(self.trunk(), *self.shoulders)
        self.plumes = self.anchor(self.trunk(), *self.blades)
        for place, names in PLACES.items():
            for name in names:
                for o in self.worn[name]:
                    o.parent = getattr(self, place)
        for o in self.props["shades"]:
            o.parent = self.visage
        black, gold = self.worn["belt"][0].active_material, self.worn["belt"][1].active_material
        for o in self.worn["belt"]:
            bpy.data.objects.remove(o)
        spot, wide, deep = self.waist
        buckle = cone(0.085, 0.085, 0.03, (0, spot[1] - deep - 0.035, spot[2]), gold, self.trunk())
        buckle.rotation_euler = (math.radians(90), 0, 0)
        self.worn["belt"] = [ring(1, 0.05, (wide, deep, 1.1), spot, black, self.trunk()), buckle]
        for o in self.worn["belt"]:
            o.hide_render = True
        self.arms = []
        for arm, side in zip(self.actor.arms, (-1, 1)):
            limb = arm.children[0]
            pivot = empty("arm", (0, 0, 0), arm)
            pivot.rotation_euler = (0, math.radians(side * 90), 0)
            pivot.scale = (self.paw / 0.34,) * 3
            limb.parent = pivot
            limb.matrix_parent_inverse = pivot.matrix_basis.inverted()
            self.arms.append(pivot)
        self.torso_mount = empty("chest", self.torso[0], self.trunk())
        self.torso_mount.scale = (self.torso[1],) * 3

    @property
    def chest(self):
        return self.torso_mount

    def anchor(self, parent, spot, size):
        o = empty("anchor", spot, parent)
        o.scale = (size,) * 3
        return o

    def swell(self, wide, deep, tall):
        pass

    def pose(self, left=0.0, right=0.0, tilt=0.0, turn=0.0, eyes=1.0, smile=False, prop=None, recline=0.0, scale=1.0, squash=1.0, lift=0.0, slide=0.0, depth=0.0, spin=0.0, bob=0.0, **rest):
        wide = scale / math.sqrt(squash)
        self.root.location = (slide, depth, FLOOR + lift)
        self.root.rotation_euler = (0, 0, math.radians(spin))
        self.root.scale = (wide, wide, scale * squash)
        self.actor.pose(left=90 + left, right=90 + right, lean=tilt, turn=turn, nod=-recline, eyes=eyes, smile=smile, chat=float(self.roars), prop="headset" if prop == "headphones" else None)
        self.actor.root.location = (0, 0, bob)
        self.actor.root.scale = (self.fit,) * 3
        self.actor.root.rotation_euler = (math.radians(-recline), 0, 0)
        for part in self.props["shades"]:
            part.hide_render = prop != "shades"

    def maw(self):
        bpy.context.view_layer.update()
        return self.actor.head.matrix_world @ Vector(self.lips)

    def step(self, legs):
        pass

    def bare(self):
        for arm in self.actor.arms:
            for o in arm.children_recursive:
                o.hide_render = True

    def fatten(self, wide, deep, tall):
        self.actor.root.scale = (self.fit * (1 + 0.45 * (wide - 1)), self.fit * (1 + 0.45 * (deep - 1)), self.fit * (1 + 0.3 * (tall - 1)))

    def isolate(self, layer):
        for name in [n for n in self.worn if n != layer]:
            if all(part.hide_render for part in self.worn[name]):
                for part in self.worn.pop(name):
                    bpy.data.objects.remove(part)
        mask = glow("mask", (1, 1, 1), 1)
        kept = [o for o in bpy.data.objects if o.type in ("MESH", "CURVE") and o.active_material in self.coat]
        for o in kept:
            o.data.materials[0] = mask
        for o in bpy.data.objects:
            if o.type in ("MESH", "CURVE", "FONT") and o not in kept:
                o.is_holdout = True


class CatStandIn(StandIn):
    fit, paw = 0.80, 0.27
    face, necklace, tie, jewel = ((0, -0.085, -0.045), 0.98), ((0, -0.10, 0.515), 0.50), ((0, -0.09, 0.60), 0.52), ((0, -0.045, 0.475), 0.70)
    waist, shoulders = ((0, 0.01, 0.25), 0.305, 0.265), ((0, -0.05, 0.365), 0.62)
    blades = ((0, -0.04, 0.46), 1.0)
    lips, flare = (0, -0.47, -0.21), (66, 34)
    mount, torso = ((0, -0.03, 0.075), 0.96), ((0, -0.02, 0.43), 0.84)
    tinted = ("fur", "stripe")

    def hire(self):
        from cat import Cat
        return Cat()

    def trunk(self):
        return self.actor.body

    def band(self, mat):
        return ring(1, 0.055, (0.485, 0.400, 0.75), (0, 0.005, 0.175), mat, self.actor.head)

    def smock(self, white, dark):
        ball((0.67, 0.57, 0.50), (0, 0.01, 0.29), white, self.actor.body)
        box((0.045, 0.03, 0.26), (0, -0.268, 0.31), 0.01, dark, self.actor.body)

    def step(self, legs):
        for foot, side, angle in zip(self.actor.feet, (-1, 1), ((legs[0] + legs[1]) / 2 if legs[0] == legs[1] else legs[0], legs[3])):
            swing = math.sin(math.radians(angle))
            foot.location = (side * 0.17, -0.10 + 0.24 * swing, 0.06 + 0.10 * abs(swing))
            foot.rotation_euler = (math.radians(0.5 * angle), 0, 0)


class DroidStandIn(StandIn):
    fit, paw = 0.80, 0.24
    face, necklace, tie, jewel = ((0, -0.395, 0), 0.78), ((0, -0.10, -0.08), 1.22), ((0, -0.20, -0.23), 0.90), ((0, -0.17, -0.28), 0.90)
    waist, shoulders = ((0, 0, -0.27), 0.525, 0.545), ((0, 0.02, -0.10), 1.15)
    blades = ((0, 0, 0.13), 1.2)
    lips, flare = (0, -0.65, -0.12), (34, 20)
    mount, torso = ((0, 0, 0.130), 1.26), ((0, 0, -0.16), 1.05)
    tinted = ("shell",)

    def hire(self):
        from droid import Droid
        return Droid()

    def trunk(self):
        return self.actor.head

    def band(self, mat):
        return ring(1, 0.065, (0.470, 0.455, 0.8), (0, 0, 0.345), mat, self.actor.head)

    def smock(self, white, dark):
        shell = ball((1.195, 1.155, 1.135), (0, 0, 0), white, self.actor.head)
        for v in shell.data.vertices:
            v.co.z = min(v.co.z, -0.12)
        box((0.05, 0.03, 0.12), (0, -0.40, -0.44), 0.01, dark, self.actor.head)


class GhostStandIn(StandIn):
    fit, paw = 0.92, 0.24
    face, necklace, tie, jewel = ((0, -0.205, 0.030), 0.84), ((0, -0.06, -0.04), 1.02), ((0, -0.15, -0.12), 0.80), ((0, -0.12, -0.16), 0.86)
    waist, shoulders = ((0, 0, -0.27), 0.475, 0.440), ((0, 0.02, -0.12), 1.00)
    blades = ((0, 0, 0.10), 1.1)
    lips, flare = (0, -0.46, -0.06), (34, 20)
    mount, torso = ((0, 0, 0.060), 1.02), ((0, 0, -0.17), 0.90)
    tinted = ("veil",)

    def hire(self):
        from ghost import Ghost
        return Ghost()

    def trunk(self):
        return self.actor.head

    def band(self, mat):
        return ring(1, 0.060, (0.400, 0.372, 0.8), (0, 0, 0.225), mat, self.actor.head)

    def smock(self, white, dark):
        ball((1.02, 0.94, 0.62), (0, 0, -0.27), white, self.actor.head)
        box((0.05, 0.03, 0.14), (0, -0.462, -0.30), 0.01, dark, self.actor.head)


class MonkeyStandIn(CatStandIn):
    fit, paw = 0.86, 0.44
    face, necklace, tie, jewel = ((0, -0.180, -0.010), 0.76), ((0, -0.07, 0.525), 0.47), ((0, -0.055, 0.60), 0.50), ((0, -0.025, 0.480), 0.66)
    waist, shoulders = ((0, 0.02, 0.25), 0.285, 0.250), ((0, -0.03, 0.385), 0.58)
    lips = (0, -0.50, -0.17)
    blades = ((0, -0.04, 0.50), 1.35)
    mount = ((0, 0, 0.045), 0.88)
    tinted = ("fur",)

    def hire(self):
        from monkey import Monkey
        return Monkey()

    def step(self, legs):
        super().step(legs)
        self.actor.walkers()

    def band(self, mat):
        return ring(1, 0.052, (0.375, 0.345, 0.75), (0, 0.005, 0.232), mat, self.actor.head)

    def smock(self, white, dark):
        ball((0.61, 0.53, 0.50), (0, 0.02, 0.29), white, self.actor.body)
        box((0.045, 0.03, 0.26), (0, -0.240, 0.31), 0.01, dark, self.actor.body)


STANDINS = {"caramel": CatStandIn, "bip": DroidStandIn, "ghost": GhostStandIn, "monkey": MonkeyStandIn}

import math
import os
import sys

import bpy
from mathutils import Euler, Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest
from claude3d import FLOOR, TAU, arc, ball, blink, box, cone, empty, glow, material, mix, ring, smooth

RINGS, AROUND = 44, 36
BREED = os.environ.get("BREED", "ginger")
HAIRS = int(os.environ.get("HAIRS", 8))


def step(a, b, x):
    return smooth((x - a) / (b - a))


def blend(a, b, k):
    return tuple(mix(x, y, k) for x, y in zip(a, b))


def stripes(x, wide=0.5):
    return step(1 - wide, 1 - wide * 0.45, 0.5 + 0.5 * math.sin(x))


# Chaque robe donne la couleur d'un poil selon l'endroit : u de la hanche à la tête (ou du corps au bout), v de 0 au dos à 1 au ventre.
def tabby(base, dark, light, white):
    def coat(part, u, v, p):
        if part == "torso":
            c = blend(base, dark, stripes(u * 44 + 1.4 * math.sin(v * 5), 0.7) * step(0.92, 0.5, v) * 0.85)
            c = blend(c, dark, 0.6 * step(0.13, 0.05, v))
            return blend(c, white, step(0.60, 0.78, v))
        if part == "tail":
            return blend(blend(base, dark, stripes(u * 40, 0.8) * 0.85), dark, step(0.88, 0.96, u))
        if part in ("front", "hind"):
            c = blend(base, dark, stripes(u * 26, 0.6) * step(0.2, 0.4, u) * 0.7)
            return blend(c, white, step(0.72, 0.84, u))
        if part == "ear":
            return blend(base, dark, 0.35)
        x, y, z = p
        c = blend(base, light, step(0.55, 0.9, -y) * 0.5)
        brow = stripes(abs(x) * 58 + 1.5, 0.75) * step(0.30, 0.55, z) * step(0.62, 0.35, abs(x))
        side = stripes(z * 26 + abs(x) * 5, 0.7) * step(0.62, 0.82, abs(x)) * step(0.7, 0.3, z)
        c = blend(c, dark, 0.85 * max(brow, side))
        return blend(c, white, max(step(-0.18, -0.42, z + 0.30 * abs(x)) * step(0.1, 0.5, -y), 0))
    return coat


def plain(base, light):
    def coat(part, u, v, p):
        return blend(base, light, 0.35 * step(0.6, 1.0, v) if part == "torso" else 0)
    return coat


def points(cream, dark):
    def coat(part, u, v, p):
        if part == "torso":
            return blend(cream, dark, 0.18 * step(0.5, 0.0, v))
        if part == "tail":
            return blend(cream, dark, step(0.0, 0.35, u))
        if part in ("front", "hind"):
            return blend(cream, dark, step(0.45, 0.85, u))
        if part == "ear":
            return dark
        x, y, z = p
        return blend(cream, dark, step(0.95, 0.35, math.sqrt((x * 1.05) ** 2 + ((z + 0.12) * 0.95) ** 2)) * step(-0.1, 0.45, -y))
    return coat


def tuxedo(black, white):
    def coat(part, u, v, p):
        if part == "torso":
            return blend(black, white, step(0.55, 0.66, v) * step(0.15, 0.4, u))
        if part in ("front", "hind"):
            return blend(black, white, step(0.70, 0.78, u))
        if part != "head":
            return black
        x, y, z = p
        return blend(black, white, step(0.02, -0.14, z + 1.25 * abs(x) - 0.05) * step(0.2, 0.5, -y))
    return coat


BREEDS = {
    "ginger": dict(coat=tabby((0.86, 0.40, 0.12), (0.50, 0.150, 0.030), (0.95, 0.60, 0.27), (0.95, 0.90, 0.82)), iris=(0.50, 0.36, 0.05), nose=(0.72, 0.30, 0.26)),
    "tabby": dict(coat=tabby((0.235, 0.190, 0.145), (0.035, 0.028, 0.022), (0.40, 0.33, 0.26), (0.85, 0.82, 0.77)), iris=(0.25, 0.42, 0.10), nose=(0.52, 0.20, 0.17)),
    "black": dict(coat=plain((0.034, 0.033, 0.040), (0.050, 0.048, 0.055)), iris=(0.62, 0.50, 0.04), nose=(0.06, 0.05, 0.055), line=(0.30, 0.29, 0.32)),
    "siamese": dict(coat=points((0.80, 0.69, 0.54), (0.055, 0.032, 0.024)), iris=(0.06, 0.30, 0.85), nose=(0.06, 0.035, 0.03), line=(0.24, 0.17, 0.14)),
    "grey": dict(coat=plain((0.200, 0.228, 0.285), (0.27, 0.30, 0.355)), iris=(0.70, 0.30, 0.03), nose=(0.14, 0.13, 0.15), line=(0.045, 0.045, 0.06)),
    "tuxedo": dict(coat=tuxedo((0.034, 0.033, 0.040), (0.90, 0.88, 0.85)), iris=(0.35, 0.50, 0.08), nose=(0.66, 0.30, 0.28), line=(0.30, 0.29, 0.32)),
}

SIT = dict(
    yaw=-10, side=(-1, 0, 0), bed=0,
    spine=[(0, 0.33, 0.14), (0, 0.33, 0.30), (0, 0.27, 0.47), (0, 0.16, 0.62), (0, 0.05, 0.74), (0, -0.04, 0.86)],
    head=(0, -0.12, 1.03), tilt=(4, 0, 0),
    front=[[(0.12, 0.00, 0.62), (0.135, 0.02, 0.42), (0.115, -0.09, 0.20), (0.115, -0.14, 0.065)]] * 2,
    hind=[[(0.17, 0.25, 0.26), (0.25, 0.02, 0.24), (0.235, 0.10, 0.09), (0.245, -0.13, 0.060)]] * 2,
    tail=[(0, 0.50, 0.09), (0.22, 0.60, 0.07), (0.46, 0.46, 0.07), (0.56, 0.18, 0.07), (0.50, -0.08, 0.07), (0.36, -0.22, 0.08)])


def around(angle, far, z):
    return (far * math.cos(math.radians(angle)), far * math.sin(math.radians(angle)), z)


CURL = dict(
    yaw=0, side=(0.87, -0.5, 0), bed=1,
    spine=[around(-38, 0.30, 0.20), around(12, 0.31, 0.24), around(62, 0.30, 0.26), around(112, 0.30, 0.25), around(160, 0.31, 0.22), around(200, 0.33, 0.19)],
    head=(-0.13, -0.36, 0.25), tilt=(10, 24, 6),
    front=[[(-0.24, -0.02, 0.18), (-0.15, -0.06, 0.12), (-0.06, -0.14, 0.09), (0.02, -0.24, 0.08)], [(-0.24, -0.02, 0.16), (-0.12, -0.02, 0.11), (0.00, -0.10, 0.08), (0.10, -0.22, 0.08)]],
    hind=[[(0.20, -0.10, 0.20), (0.05, -0.02, 0.17), (0.12, -0.18, 0.09), (0.02, -0.30, 0.08)], [(0.22, -0.06, 0.18), (0.05, 0.04, 0.15), (0.12, -0.12, 0.09), (0.04, -0.24, 0.08)]],
    tail=[around(-42, 0.34, 0.14), around(-62, 0.47, 0.11), around(-82, 0.52, 0.10), around(-102, 0.53, 0.10), around(-122, 0.54, 0.10), around(-140, 0.55, 0.11)])

STRETCH = dict(
    yaw=58, side=(-1, 0, 0), bed=0,
    spine=[(0, 0.42, 0.60), (0, 0.32, 0.66), (0, 0.16, 0.56), (0, 0.00, 0.41), (0, -0.14, 0.31), (0, -0.26, 0.31)],
    head=(0, -0.38, 0.42), tilt=(-12, 0, 0),
    front=[[(0.11, -0.12, 0.28), (0.13, -0.26, 0.15), (0.13, -0.44, 0.08), (0.13, -0.58, 0.065)]] * 2,
    hind=[[(0.14, 0.38, 0.55), (0.16, 0.26, 0.34), (0.14, 0.44, 0.20), (0.14, 0.34, 0.065)]] * 2,
    tail=[(0, 0.52, 0.68), (0, 0.63, 0.82), (0, 0.66, 0.98), (0.01, 0.61, 1.12), (0.03, 0.52, 1.20), (0.05, 0.44, 1.21)])


STAND = dict(
    yaw=62, side=(-1, 0, 0), bed=0,
    spine=[(0, 0.42, 0.47), (0, 0.32, 0.53), (0, 0.14, 0.53), (0, -0.05, 0.52), (0, -0.21, 0.56), (0, -0.32, 0.68)],
    head=(0, -0.42, 0.83), tilt=(4, 0, -34),
    front=[[(0.10, -0.17, 0.48), (0.12, -0.15, 0.32), (0.11, -0.18, 0.17), (0.11, -0.22, 0.062)]] * 2,
    hind=[[(0.13, 0.33, 0.43), (0.15, 0.24, 0.29), (0.13, 0.41, 0.17), (0.13, 0.33, 0.060)]] * 2,
    tail=[(0, 0.52, 0.52), (0, 0.64, 0.62), (0, 0.70, 0.78), (0.01, 0.69, 0.95), (0.03, 0.63, 1.08), (0.05, 0.55, 1.13)])


def lerp(a, b, k):
    if isinstance(a, (int, float)):
        return mix(a, b, k)
    return [lerp(x, y, k) for x, y in zip(a, b)]


def between(one, other, k):
    return {key: lerp(one[key], other[key], k) for key in one}


def lifted(high, wag=0.0, near=0.0):
    up = [(0.12, -0.02, 0.63), (0.25 - 0.11 * near, -0.10 - 0.07 * near, 0.60), (0.34 + 0.05 * wag - 0.26 * near, -0.17 - 0.12 * near, 0.72 + 0.04 * near), (0.42 + 0.10 * wag - 0.375 * near, -0.22 - 0.17 * near, 0.93 - 0.035 * near)]
    return lerp(SIT["front"][0], up, high)


class RealCat:
    neck = ("bell", "bow", "bandana")

    def __init__(self):
        look = BREEDS[BREED]
        self.coat = look["coat"]
        self.fur = self.hairy()
        pink = material("nose", look["nose"], 0.45, 0.2, 0.2)
        flesh = material("flesh", (0.62, 0.25, 0.22), 0.6, 0.25)
        ink = material("ink", (0.008, 0.007, 0.007), 0.15, 0, 0.8)
        line = material("line", look.get("line", (0.05, 0.03, 0.03)), 0.6)
        shine = glow("shine", (1, 1, 1), 1.6)
        self.root = empty("root", (0, 0, FLOOR))
        self.parts = {}
        self.tube("torso", 0.038, 6500)
        self.tube("tail", 0.044, 3000)
        for name in ("front", "hind"):
            for k in (0, 1):
                self.tube(name + str(k), 0.017 if name == "front" else 0.024, 3000)

        self.head = empty("head", (0, 0, 0), self.root)
        self.skull()
        self.ears = [self.ear(side, flesh) for side in (-1, 1)]
        self.eyes, self.closed, self.smiles, self.low = [], [], [], []
        thread = material("whisker", (0.9, 0.9, 0.88), 0.4)
        for side in (-1, 1):
            eye = empty("eye", (side * 0.092, -0.176, 0.030), self.head)
            eye.rotation_euler = (0, 0, math.radians(side * 20))
            globe = ball((0.108, 0.085, 0.108), (0, 0, 0), self.iris(look["iris"]), eye)
            slit = ball((0.066, 0.020, 0.090), (0, -0.0385, 0), ink, eye)
            glint = ball((0.022, 0.010, 0.024), (-0.018, -0.049, 0.024), shine, eye)
            self.eyes.append((eye, globe, slit, glint))
            rim = ring(0.054, 0.0065, (1, 1, 1), (0, -0.016, 0), line, eye)
            rim.rotation_euler = (math.radians(90), 0, 0)
            self.closed.append(arc([(side * 0.050, -0.246, 0.030), (side * 0.080, -0.249, 0.006), (side * 0.120, -0.236, 0.008), (side * 0.152, -0.205, 0.040)], 0.0075, line, self.head))
            self.smiles.append(arc([(side * 0.048, -0.246, 0.008), (side * 0.076, -0.252, 0.048), (side * 0.122, -0.240, 0.050), (side * 0.152, -0.205, 0.012)], 0.0085, line, self.head))
            for k, (dz, up) in enumerate(((0.012, 0.055), (0, 0.012), (-0.012, -0.035))):
                hair = arc([(side * 0.045, -0.268, -0.062 + dz), (side * 0.13, -0.292, -0.058 + dz + up * 0.4), (side * 0.18, -0.28, -0.062 + dz + up), (side * 0.225, -0.25, -0.075 + dz + up * 1.5)], 0.0017, thread, self.head)
                if k:
                    self.low.append(hair)
        ball((0.050, 0.034, 0.032), (0, -0.283, -0.028), pink, self.head)
        self.lips = [arc([(0, -0.287, -0.040), (side * 0.004, -0.290, -0.066), (side * 0.028, -0.283, -0.078), (side * 0.048, -0.268, -0.066)], 0.0045, line, self.head) for side in (-1, 1)]
        self.mouth = ball((0.058, 0.03, 0.05), (0, -0.262, -0.090), material("mouth", (0.35, 0.04, 0.05), 0.5), self.head)
        self.tongue = ball((0.036, 0.05, 0.016), (0, -0.285, -0.092), flesh, self.head)

        steel = material("steel", (0.62, 0.65, 0.70), 0.3, 0, 0.5)
        lamp = glow("lamp", (0.65, 0.82, 1.0), 1.4)
        laptop = empty("laptop", (0, -0.36, 0), self.root)
        lid = box((0.56, 0.025, 0.32), (0, -0.15, 0.17), 0.012, steel, laptop)
        logo = ball((0.08, 0.02, 0.08), (0, -0.170, 0.18), lamp, laptop)
        for o in (lid, logo):
            o.rotation_euler = (math.radians(14), 0, 0)
        self.laptop = [lid, logo, box((0.56, 0.30, 0.025), (0, 0.02, 0.025), 0.012, steel, laptop)]
        navy = material("navy", (0.05, 0.10, 0.36), 0.8, 0.05)
        self.cushion = [ball((1.40, 1.20, 0.16), (0, -0.10, 0.02), navy, self.root), ring(0.62, 0.050, (1.10, 0.95, 1), (0, -0.10, 0.045), material("trim", (0.09, 0.18, 0.55), 0.8), self.root)]
        self.marks = guest.letters(self.root)
        self.throat = empty("throat", (0, 0, 0), self.root)
        self.worn = self.wardrobe(line)

    def wardrobe(self, line):
        gold = material("gold", (1.0, 0.60, 0.10), 0.22, 0, 0.6)
        red = material("red", (0.72, 0.03, 0.05), 0.45, 0, 0.2)
        plum = material("plum", (0.17, 0.05, 0.42), 0.55, 0.05, 0.1)
        teal = material("teal", (0.02, 0.38, 0.42), 0.45, 0, 0.2)
        star = glow("star", (1.0, 0.80, 0.25), 1.1)
        brow = empty("brow", (0, 0.0, 0.172), self.head)
        brow.rotation_euler = (math.radians(10), math.radians(5), 0)
        peak = cone(0.040, 0.004, 0.09, (0.018, 0, 0.170), plum, brow)
        peak.rotation_euler = (0, math.radians(24), 0)
        wizard = [ball((0.30, 0.28, 0.034), (0, 0, 0.008), plum, brow), cone(0.090, 0.062, 0.075, (0, 0, 0.045), plum, brow), cone(0.062, 0.038, 0.065, (0.004, 0, 0.112), plum, brow), peak, ring(0.089, 0.011, (1, 1, 1), (0, 0, 0.022), gold, brow), ball((0.034, 0.014, 0.034), (-0.015, -0.080, 0.068), star, brow)]
        crown = [ring(0.082, 0.014, (1, 1, 1), (0, 0, 0.012), gold, brow)]
        for k in range(7):
            a = TAU * k / 7 - math.pi / 2
            x, y = 0.082 * math.cos(a), 0.082 * math.sin(a)
            crown += [cone(0.026, 0.004, 0.066, (x, y, 0.045), gold, brow), ball((0.020, 0.020, 0.020), (x, y, 0.080), red, brow)]
        glasses = [arc([(-0.036, -0.268, 0.040), (-0.012, -0.278, 0.052), (0.012, -0.278, 0.052), (0.036, -0.268, 0.040)], 0.0065, gold, self.head)]
        for side in (-1, 1):
            rim = ring(0.070, 0.0085, (1, 1, 1), (side * 0.098, -0.245, 0.030), gold, self.head)
            rim.rotation_euler = (math.radians(90), 0, math.radians(side * 20))
            glasses += [rim, arc([(side * 0.163, -0.215, 0.040), (side * 0.215, -0.150, 0.050), (side * 0.240, -0.06, 0.055), (side * 0.235, 0.02, 0.055)], 0.0065, gold, self.head)]
        band = lambda mat, thick: ring(0.200, thick, (1.0, 1.06, 1), (0, 0, 0), mat, self.throat)
        bell = [band(red, 0.022), ball((0.085, 0.085, 0.085), (0, -0.250, -0.040), gold, self.throat), ball((0.018, 0.018, 0.032), (0, -0.293, -0.051), line, self.throat)]
        bow = [band(teal, 0.014), ball((0.060, 0.060, 0.066), (0, -0.262, -0.025), teal, self.throat)]
        for side in (-1, 1):
            wing = cone(0.078, 0.022, 0.13, (side * 0.082, -0.250, -0.025), teal, self.throat)
            wing.rotation_euler = (0, math.radians(-90 * side), 0)
            wing.scale = (1, 0.55, 1)
            bow.append(wing)
        flap = cone(0.004, 0.150, 0.17, (0, -0.245, -0.090), red, self.throat)
        flap.scale = (1, 0.34, 1)
        flap.rotation_euler = (math.radians(-14), 0, 0)
        bandana = [band(red, 0.030), flap]
        return {"wizard": wizard, "crown": crown, "glasses": glasses, "bell": bell, "bow": bow, "bandana": bandana}

    def hairy(self):
        m = bpy.data.materials.new("fur")
        m.use_nodes = True
        nodes, links = m.node_tree.nodes, m.node_tree.links
        shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
        paint, hair, vary = nodes.new("ShaderNodeVertexColor"), nodes.new("ShaderNodeHairInfo"), nodes.new("ShaderNodeHueSaturation")
        paint.layer_name = "coat"
        span = nodes.new("ShaderNodeMapRange")
        span.inputs["To Min"].default_value, span.inputs["To Max"].default_value = 0.72, 1.30
        links.new(hair.outputs["Random"], span.inputs["Value"])
        links.new(span.outputs["Result"], vary.inputs["Value"])
        links.new(paint.outputs["Color"], vary.inputs["Color"])
        links.new(vary.outputs["Color"], shader.inputs["Base Color"])
        shader.inputs["Roughness"].default_value = 0.55
        shader.inputs["Specular IOR Level"].default_value = 0.25
        return m

    def iris(self, color):
        m = material("iris", color, 0.08, 0, 1.0)
        shader = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        shader.inputs["Emission Color"].default_value = (*color, 1)
        shader.inputs["Emission Strength"].default_value = 0.55
        return m

    def grow(self, o, long, count, comb=(0, 0, 0), shorter=None):
        mod = o.modifiers.new("fur", "PARTICLE_SYSTEM")
        system = mod.particle_system
        s = system.settings
        s.type = "HAIR"
        s.count = count
        s.hair_length = long
        s.hair_step = 4
        s.use_even_distribution = False
        s.normal_factor = 0.016
        s.object_align_factor = comb
        s.brownian_factor = 0.006
        s.child_type = "INTERPOLATED"
        s.rendered_child_count = HAIRS
        s.child_length = 1
        s.clump_factor = 0.25
        s.roughness_2 = 0.012
        s.root_radius, s.tip_radius, s.radius_scale = 1.0, 0.15, 0.0034 * math.sqrt(20 / HAIRS)
        s.render_step = 3
        if shorter:
            group = o.vertex_groups.new(name="long")
            for v in o.data.vertices:
                group.add([v.index], shorter(v.co), "REPLACE")
            system.vertex_group_length = "long"
        return mod

    def paint(self, mesh, colors):
        layer = mesh.color_attributes.new("coat", "BYTE_COLOR", "CORNER")
        for loop, spot in zip(mesh.loops, layer.data):
            spot.color = (*colors[loop.vertex_index], 1)

    def tube(self, name, long, count):
        verts = [(0, 0, 0)] * (RINGS * AROUND + 2)
        faces = [((r + 1) * AROUND + a, (r + 1) * AROUND + (a + 1) % AROUND, r * AROUND + (a + 1) % AROUND, r * AROUND + a) for r in range(RINGS - 1) for a in range(AROUND)]
        last = RINGS * AROUND
        faces += [(a, (a + 1) % AROUND, last) for a in range(AROUND)] + [((RINGS - 1) * AROUND + (a + 1) % AROUND, (RINGS - 1) * AROUND + a, last + 1) for a in range(AROUND)]
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([(0.001 * i, 0, 0) for i in range(len(verts))], [], faces)
        o = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(o)
        o.parent = self.root
        mesh.materials.append(self.fur)
        for p in mesh.polygons:
            p.use_smooth = True
        part = name.rstrip("01")
        spots = [(r / (RINGS - 1), 1 - abs(2 * a / AROUND - 1)) for r in range(RINGS) for a in range(AROUND)] + [(0, 0.5), (1, 0.5)]
        self.paint(mesh, [self.coat(part, u, 1 - v if part == "torso" else v, None) for u, v in spots])
        self.parts[name] = (o, long, count)

    WIDTH = {
        "torso": [(0.185, 0.185), (0.235, 0.225), (0.215, 0.215), (0.180, 0.195), (0.155, 0.170), (0.125, 0.130)],
        "tail": [(0.050, 0.050), (0.046, 0.046), (0.043, 0.043), (0.040, 0.040), (0.036, 0.036), (0.026, 0.026)],
        "front": [(0.080, 0.100), (0.062, 0.070), (0.046, 0.050), (0.060, 0.068)],
        "hind": [(0.150, 0.170), (0.110, 0.125), (0.050, 0.055), (0.060, 0.062)],
    }

    def shape(self, name, path, side):
        o = self.parts[name][0]
        widths = self.WIDTH[name.rstrip("01")]
        points = [Vector(p) for p in path]

        def at(list_, t):
            x = t * (len(list_) - 1)
            i = min(int(x), len(list_) - 2)
            f = x - i
            a, b, c, d = list_[max(i - 1, 0)], list_[i], list_[i + 1], list_[min(i + 2, len(list_) - 1)]
            return 0.5 * ((2 * b) + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3)

        plump = 0 if any(m.type == "PARTICLE_SYSTEM" for m in o.modifiers) or not getattr(self, "grown", False) else 0.026
        wide = [Vector(w) + Vector((plump, plump)) for w in widths]
        spots = [at(points, r / (RINGS - 1)) for r in range(RINGS)]
        flat = []
        lateral = Vector(side)
        length = sum((b - a).length for a, b in zip(spots, spots[1:])) or 1
        walked = 0
        for r in range(RINGS):
            along = (spots[min(r + 1, RINGS - 1)] - spots[max(r - 1, 0)]).normalized()
            lateral = (lateral - along * lateral.dot(along)).normalized()
            up = lateral.cross(along)
            if r:
                walked += (spots[r] - spots[r - 1]).length
            w = at(wide, r / (RINGS - 1))
            start, end = walked / (0.8 * w.x), (length - walked) / (0.8 * w.x)
            round_ = min(math.sqrt(max(1 - (1 - min(start, 1)) ** 2, 0)), math.sqrt(max(1 - (1 - min(end, 1)) ** 2, 0)))
            round_ = max(round_, 0.05)
            for a in range(AROUND):
                t = TAU * a / AROUND
                flat.extend(spots[r] + lateral * (math.sin(t) * w.x * round_) - up * (math.cos(t) * w.y * round_))
        flat.extend(spots[0])
        flat.extend(spots[-1])
        o.data.vertices.foreach_set("co", flat)
        o.data.update()

    @staticmethod
    def sculpt(d):
        x, y, z = d
        r = 0.215
        p = Vector((x * r * 1.10, y * r * 1.0, z * r * 0.94))
        front = max(-y, 0)
        muzzle = math.exp(-((x / 0.34) ** 2 + ((z + 0.30) / 0.30) ** 2)) * front ** 2
        p.y -= 0.075 * muzzle
        p.x += 0.012 * muzzle * (1 if x > 0 else -1) * step(0, 0.15, abs(x))
        bridge = math.exp(-((x / 0.20) ** 2 + ((z - 0.10) / 0.34) ** 2)) * front ** 2
        p.y -= 0.018 * bridge
        for side in (-1, 1):
            socket = math.exp(-(((x - side * 0.44) / 0.20) ** 2 + ((z - 0.14) / 0.20) ** 2)) * front
            p.y += 0.020 * socket
        cheek = math.exp(-(((abs(x) - 0.80) / 0.30) ** 2 + ((z + 0.28) / 0.30) ** 2))
        p.x *= 1 + 0.10 * cheek
        p.z *= 1 - 0.10 * step(0.5, 1.0, z)
        return p

    def skull(self):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=96, ring_count=64, radius=1)
        o = bpy.context.object
        o.parent = self.head
        o.data.materials.append(self.fur)
        rest = [v.co.copy() for v in o.data.vertices]
        self.paint(o.data, [self.coat("head", 0, 0, tuple(d)) for d in rest])
        for v, d in zip(o.data.vertices, rest):
            v.co = self.sculpt(d)
        for p in o.data.polygons:
            p.use_smooth = True

        def shorter(co):
            back = step(-0.20, 0.02, co.y)
            low = step(0.02, -0.14, co.z) * step(0.10, 0.20, abs(co.x))
            socket = min(math.hypot(abs(co.x) - 0.100, co.z - 0.030) / 0.062, 1) if co.y < -0.1 else 1
            nose = min(math.hypot(co.x, co.z + 0.030) / 0.040, 1) if co.y < -0.2 else 1
            return max(0.02, min(1, 0.30 + 0.35 * back + 0.55 * low)) * (0.22 + 0.78 * step(0.72, 1.0, socket)) * (0.03 + 0.97 * step(0.6, 1.0, nose))
        self.grow(o, 0.033, 10000, (0, 0.010, -0.004), shorter)

    def ear(self, side, flesh):
        pivot = empty("ear", (side * 0.120, 0.020, 0.135), self.head)
        pivot.rotation_euler = (math.radians(4), math.radians(side * 20), math.radians(side * 16))
        rows, across = 14, 13
        for inner in (False, True):
            verts, faces = [], []
            for r in range(rows):
                t = r / (rows - 1)
                half = 0.094 * (1 - t) ** 0.72 * (0.84 if inner else 1)
                for a in range(across):
                    s = 2 * a / (across - 1) - 1
                    verts.append((s * half, (0.045 * (s * s) * -(1 - 0.5 * t) + 0.02) - (0.008 if inner else 0), 0.150 * t * (0.90 if inner else 1)))
            for r in range(rows - 1):
                for a in range(across - 1):
                    i = r * across + a
                    faces.append((i, i + 1, i + across + 1, i + across) if inner else (i + 1, i, i + across, i + across + 1))
            mesh = bpy.data.meshes.new("ear")
            mesh.from_pydata(verts, [], faces)
            o = bpy.data.objects.new("ear", mesh)
            bpy.context.collection.objects.link(o)
            o.parent = pivot
            mesh.materials.append(flesh if inner else self.fur)
            for p in mesh.polygons:
                p.use_smooth = True
            if not inner:
                self.paint(mesh, [self.coat("ear", 0, 0, None)] * len(verts))
                self.grow(o, 0.011, 1400, (0, 0.004, 0.012))
        return pivot

    def pose_for(self, name, i):
        n = guest.LENGTHS[name]
        t = i / n
        wave = lambda k, late=0.0: math.sin(TAU * k * t + late)
        pose, more = dict(SIT), dict(eyes=max(blink(i, n // 2), 0.05))
        tail = [list(p) for p in SIT["tail"]]
        flick = 0.5 + 0.5 * wave(1)
        tail[-1][2] += 0.13 * flick
        tail[-2][2] += 0.03 * flick
        pose["tail"] = tail
        if name == "work":
            pose["front"] = [[(0.12, -0.02, 0.60), (0.14, -0.06, 0.40), (0.12, -0.22, 0.24 + 0.02 * max(beat, 0)), (0.115, -0.33, 0.125 + 0.075 * max(beat, 0))] for beat in (wave(4), wave(4, math.pi))]
            pose["tilt"] = (12 + 1.5 * wave(2), 0, 3 * wave(1))
            more["laptop"] = True
        elif name in ("wave", "raise"):
            high = 1 if name == "wave" else guest.spring(t, 5, 7)
            pose["front"] = [lifted(high, 0.5 * wave(2) if name == "wave" else 0), SIT["front"][1]]
            pose["tilt"] = (0, (5 + 2 * wave(1)) * high, 0)
        elif name == "talk":
            pose["tilt"] = (-3 + 3 * wave(2), 5 * wave(1), 8 * wave(1, 1))
            more["meow"] = max(0, wave(2, 0.4)) ** 0.7
        elif name == "happy":
            k = min(max((i - 4) / 18, 0), 1)
            up = math.sin(math.pi * k)
            pose["front"] = [lifted(up, 0.4 * wave(3)), lifted(up, -0.4 * wave(3))]
            pose["lift"] = 0.06 * abs(math.sin(TAU * k)) if 0 < k < 1 else 0
            pose["tilt"] = (-6 * up, 4 * wave(2) * up, 0)
            more["smile"] = 2 < i < 26
        elif name == "dance":
            pose["front"] = [[(0.12, 0, 0.62), (0.135, 0.0, 0.42), (0.115, -0.12, 0.22 + 0.07 * max(b, 0)), (0.115, -0.18, 0.065 + 0.12 * max(b, 0))] for b in (wave(4), wave(4, math.pi))]
            pose["tilt"] = (5 * abs(wave(2)), 11 * wave(2), 9 * wave(2))
            pose["sway"] = 0.035 * wave(2)
            more["smile"] = True
        elif name == "sleep":
            pose = dict(CURL)
            more = dict(eyes=0, breath=0.5 - 0.5 * math.cos(TAU * t), snore=2 * t % 1)
        elif name == "wake":
            if i < 11:
                k = smooth(i / 11)
                pose = between(CURL, STRETCH, k)
                more["eyes"] = 0
            elif i < 15:
                pose = dict(STRETCH)
                more.update(eyes=0, meow=0.8)
            else:
                pose = between(STRETCH, SIT, smooth((i - 14) / 9))
        elif name == "walk":
            pose = dict(STAND)

            def leg(rest, late):
                p = (t + late) % 1
                along, up = (0.13 * (1 - 4 * p), 0) if p < 0.5 else (-0.13 + 0.26 * smooth(2 * p - 1), 0.11 * math.sin(math.pi * (2 * p - 1)))
                return [(x, y - along * k * k, z + up * k * (1.25 - 0.25 * k)) for (x, y, z), k in zip(rest, (0, 0.45, 0.75, 1))]
            pose["front"] = [leg(STAND["front"][0], 0.25), leg(STAND["front"][0], 0.75)]
            pose["hind"] = [leg(STAND["hind"][0], 0), leg(STAND["hind"][0], 0.5)]
            pose["spine"] = [(x + 0.012 * wave(1, k), y, z + 0.012 * wave(2, 0.6 * k)) for k, (x, y, z) in enumerate(STAND["spine"])]
            pose["head"] = (0, -0.42, 0.83 + 0.014 * wave(2, 2))
            pose["tail"] = [(x + 0.012 * k * k * wave(1, -0.5 * k), y, z) for k, (x, y, z) in enumerate(STAND["tail"])]
        elif name == "play":
            k = min(smooth(t / 0.12), smooth((1 - t) / 0.12))
            rub = smooth((t - 0.5) / 0.08) * smooth((0.90 - t) / 0.06)
            lick = wave(10)
            pose["front"] = [lerp(SIT["front"][0], lerp(lifted(1, 0, 0.85), [(0.12, -0.02, 0.66), (0.22, -0.14, 0.80), (0.21, -0.32, 0.94), (0.17, -0.38, 1.08 - 0.07 * wave(6))], rub), k), SIT["front"][1]]
            pose["tilt"] = ((16 + 5 * lick * (1 - rub)) * k, (-10 + 6 * rub * wave(6)) * k * (0.4 + rub), 10 * k)
            more.update(eyes=mix(1, 0, step(0.3, 0.6, k)), tongue=k * (1 - rub) * (0.5 + 0.5 * lick))
        pose.update(more)
        return pose

    def pose(self, yaw, side, bed, spine, head, tilt, front, hind, tail, eyes=1.0, smile=False, meow=0.0, tongue=0.0, breath=0.0, snore=None, laptop=False, lift=0.0, sway=0.0):
        size = 0.94
        self.root.scale = (size,) * 3
        self.root.rotation_euler = (0, 0, math.radians(yaw))
        self.root.location = (sway * 0.6, 0, FLOOR + lift + 0.05 * bed)
        swell = 1 + 0.045 * breath
        rise = 0.030 * breath
        self.shape("torso", [(x * swell + sway * k / 5, y * swell, z + rise) for k, (x, y, z) in enumerate(spine)], side)
        self.shape("tail", tail, (0, 0, 1) if bed > 0.5 else (1, 0, 0.3))
        for name, legs in (("front", front), ("hind", hind)):
            for k, leg in enumerate(legs):
                flip = -1 if k == 0 else 1
                path = [(flip * x + sway * 0.4 * (3 - j) / 3, y, z) for j, (x, y, z) in enumerate(leg)]
                self.shape(name + str(k), path, (-1, 0, 0))
        low, high = Vector(spine[-2]), Vector(spine[-1])
        self.throat.location = low.lerp(high, 0.10) + Vector((sway * 0.9, 0, rise))
        self.throat.rotation_euler = (high - low).to_track_quat("Z", "Y").to_euler() if bed > 0.3 else (math.atan2(-(high.y - low.y), high.z - low.z), 0, 0)
        self.head.location = (head[0] + sway * 1.3, head[1], head[2] + 0.5 * rise)
        self.head.rotation_euler = Euler([math.radians(a) for a in tilt])
        self.head.scale = (1.38,) * 3
        shut = eyes <= 0.03 or smile
        for eye, globe, slit, glint in self.eyes:
            eye.scale = (1, 1, 0.001 if shut else max(eyes, 0.15))
            for o in eye.children:
                o.hide_render = shut
        for lid in self.closed:
            lid.hide_render = not shut or smile
        for line in self.smiles:
            line.hide_render = not smile
        self.mouth.hide_render = meow < 0.1
        self.mouth.scale = (0.052, 0.03, 0.012 + 0.055 * meow)
        self.tongue.hide_render = tongue < 0.1
        self.tongue.location.y = -0.262 - 0.035 * tongue
        for o in self.low:
            o.hide_render = bed > 0.35
        for o in self.laptop:
            o.hide_render = not laptop
        for o in self.cushion:
            o.hide_render = bed < 0.35
        guest.drift(self.marks, snore, (0.05, -0.1, 0.62))
        if not getattr(self, "grown", False):
            self.grown = True
            for name, (o, long, count) in self.parts.items():
                self.grow(o, long, count, (0, 0.004, -0.012))


if __name__ == "__main__":
    guest.main(RealCat, ())

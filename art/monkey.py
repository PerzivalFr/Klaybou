import math
import os
import sys

from mathutils import Euler, Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest
from blob import blob
from garments import Wardrobe
from claude3d import FLOOR, TAU, arc, ball, blink, box, empty, glow, material, mix, ring, smooth


def rope(points, widths, mat, parent):
    o = arc(points, 1, mat, parent)
    for p, w in zip(o.data.splines[0].points, widths):
        p.radius = w
    return o


SHOULDER, HIP, BONE, KNEE, STAND = Vector((0.205, -0.03, 0.50)), Vector((0.125, 0.02, 0.17)), 0.255, 0.130, 0.085


def mirror(side, x, y, z):
    return Vector((side * x, y, z))


# Le coude ou le genou part du côté voulu, et le membre se plie quand la main ou le pied se rapproche.
def limb(curve, start, end, toward, bone):
    way = end - start
    long = min(way.length, 2 * bone * 0.995)
    end = start + way.normalized() * long
    out = toward - way.normalized() * toward.dot(way.normalized())
    bend = out.normalized() * math.sqrt(max(bone * bone - long * long / 4, 0))
    at = lambda k, b: tuple(start.lerp(end, k) + bend * b)
    guest.bend(curve, [tuple(start), at(0.25, 0.80), at(0.5, 1.25), at(0.75, 0.80), tuple(end)])
    return end, (end - (start.lerp(end, 0.5) + bend)).normalized()


class Monkey:
    neck = ("bow", "scarf", "chain", "cape", "wings")

    def __init__(self):
        fur = material("fur", (0.41, 0.180, 0.066), 0.60, 0.10, 0.10)
        skin = material("skin", (0.93, 0.63, 0.42), 0.48, 0.25, 0.15)
        pink = material("pink", (0.90, 0.40, 0.32), 0.5, 0.25)
        ink = material("ink", (0.012, 0.010, 0.012), 0.10, 0, 1)
        shine = glow("shine", (1, 1, 1), 1.3)
        self.root = empty("root", (0, 0, FLOOR))
        self.body = empty("body", (0, 0, 0), self.root)
        blob([((0.54, 0.46, 0.56), (0, 0.03, 0.29)), ((0.40, 0.36, 0.34), (0, 0.01, 0.48))], fur, self.body)
        ball((0.36, 0.20, 0.42), (0, -0.140, 0.300), skin, self.body)
        self.feet, self.legs = [], []
        for side in (-1, 1):
            foot = empty("foot", (side * 0.17, -0.10, 0.06), self.root)
            blob([((0.20, 0.30, 0.125), (0, 0, 0)), ((0.080, 0.12, 0.080), (-side * 0.105, -0.050, 0.008))], skin, foot, 0.011, 6)
            self.feet.append(foot)
            self.legs.append(rope([(0, 0, 0)] * 5, (0.092, 0.088, 0.080, 0.072, 0.066), fur, self.root))
        self.arms, self.tubes, self.hands, self.opened, self.closed = [], [], [], [], []
        for side in (-1, 1):
            shoulder = empty("shoulder", mirror(side, *SHOULDER), self.body)
            self.tubes.append(rope([(0, 0, 0)] * 5, (0.070, 0.066, 0.060, 0.056, 0.054), fur, shoulder))
            hand = empty("hand", (0, 0, -0.40), shoulder)
            thumb = -side
            self.opened.append(blob([((0.140, 0.095, 0.130), (0, 0, -0.045)), *(((0.046, 0.050, 0.110), (x, -0.004, -0.128 + abs(x) * 0.28), (0, -x * 330, 0)) for x in (-0.050, -0.017, 0.017, 0.050)), ((0.050, 0.050, 0.095), (thumb * 0.078, -0.012, -0.050), (0, thumb * -52, 0))], skin, hand, 0.0075, 5))
            self.closed.append(blob([((0.135, 0.125, 0.135), (0, 0, -0.050)), *(((0.046, 0.075, 0.060), (x, -0.042, -0.086), (30, 0, 0)) for x in (-0.045, -0.015, 0.015, 0.045)), ((0.048, 0.070, 0.050), (thumb * 0.055, -0.048, -0.042))], skin, hand, 0.0075, 5))
            self.arms.append(shoulder)
            self.hands.append(hand)

        self.head = empty("head", (0, -0.02, 0.86), self.body)
        blob([((0.84, 0.76, 0.74), (0, 0, 0)), ((0.17, 0.17, 0.20), (0.01, -0.05, 0.360), (0, 18, 0)), ((0.11, 0.11, 0.17), (0.075, -0.06, 0.425), (0, 50, 0))], fur, self.head)
        blob([((0.36, 0.18, 0.37), (-0.145, -0.305, 0.040)), ((0.36, 0.18, 0.37), (0.145, -0.305, 0.040)), ((0.58, 0.37, 0.34), (0, -0.280, -0.145))], skin, self.head, 0.011, 10)
        for side in (-1, 1):
            ball((0.27, 0.13, 0.29), (side * 0.450, 0.03, 0.0), fur, self.head)
            ball((0.18, 0.10, 0.20), (side * 0.462, -0.020, 0.0), skin, self.head)
            ball((0.030, 0.020, 0.022), (side * 0.032, -0.472, -0.085), ink, self.head)
            ball((0.095, 0.030, 0.052), (side * 0.240, -0.395, -0.120), pink, self.head).rotation_euler = (0, 0, math.radians(side * 34))
        self.eyes, self.smiles, self.lids = [], [], []
        for side in (-1, 1):
            x = side * 0.140
            eye = empty("eye", (x, -0.395, 0.045), self.head)
            eye.rotation_euler = (0, 0, math.radians(side * 13))
            ball((0.122, 0.045, 0.166), (0, 0, 0), ink, eye)
            ball((0.045, 0.024, 0.054), (-0.021, -0.019, 0.037), shine, eye)
            ball((0.020, 0.016, 0.023), (0.024, -0.020, -0.036), shine, eye)
            self.eyes.append(eye)
            near = -0.408
            self.smiles.append(arc([(x - 0.066, near + 0.016 * (side < 0), 0.018), (x - 0.036, near - 0.006, 0.092), (x + 0.036, near - 0.006, 0.092), (x + 0.066, near + 0.016 * (side > 0), 0.018)], 0.017, ink, self.head))
            self.lids.append(arc([(x - 0.064, near + 0.016 * (side < 0), 0.052), (x - 0.034, near - 0.006, 0.010), (x + 0.034, near - 0.006, 0.010), (x + 0.064, near + 0.016 * (side > 0), 0.052)], 0.014, ink, self.head))
        self.lips = arc([(-0.105, -0.440, -0.150), (-0.050, -0.476, -0.192), (0.050, -0.476, -0.192), (0.105, -0.440, -0.150)], 0.0095, ink, self.head)
        self.mouth = ball((0.17, 0.05, 0.12), (0, -0.452, -0.170), ink, self.head)
        for v in self.mouth.data.vertices:
            v.co.z *= 0.15 if v.co.z > 0 else 1
        self.tongue = ball((0.10, 0.05, 0.045), (0, -0.462, -0.205), pink, self.head)
        self.tail = rope([(0, 0.2, 0.14)] * 8, (0.056, 0.054, 0.051, 0.048, 0.045, 0.042, 0.037, 0.030), fur, self.body)

        steel = material("steel", (0.62, 0.65, 0.70), 0.3, 0, 0.5)
        shell = material("shell", (0.86, 0.84, 0.78), 0.3, 0, 0.5)
        yellow, pale = material("banana", (1.0, 0.70, 0.05), 0.40, 0.1, 0.2), material("pale", (0.98, 0.90, 0.62), 0.5, 0.2)
        laptop = empty("laptop", (0, -0.50, 0), self.root)
        lid, logo = box((0.60, 0.03, 0.36), (0, -0.13, 0.20), 0.014, steel, laptop), rope([(-0.055, -0.150, 0.225), (-0.030, -0.156, 0.180), (0.025, -0.156, 0.175), (0.060, -0.150, 0.215)], (0.008, 0.020, 0.020, 0.008), yellow, laptop)
        for o in (lid, logo):
            o.rotation_euler = (math.radians(14), 0, 0)
        self.props = {
            "laptop": [lid, logo, box((0.60, 0.32, 0.03), (0, 0.04, 0.03), 0.014, steel, laptop)],
            "headset": [
                arc([(-0.50, 0, 0.0), (-0.53, 0, 0.40), (0, -0.02, 0.55), (0.53, 0, 0.40), (0.50, 0, 0.0)], 0.030, shell, self.head),
                ball((0.13, 0.27, 0.27), (-0.520, -0.02, 0.0), shell, self.head), ball((0.13, 0.27, 0.27), (0.520, -0.02, 0.0), shell, self.head),
                arc([(-0.52, -0.10, -0.08), (-0.50, -0.36, -0.22), (-0.32, -0.47, -0.25), (-0.19, -0.49, -0.225)], 0.013, shell, self.head), ball((0.08, 0.06, 0.06), (-0.165, -0.492, -0.220), ink, self.head)],
        }
        navy = material("navy", (0.06, 0.12, 0.42), 0.7, 0.05)
        self.cushion = [ball((1.50, 1.10, 0.30), (0, 0, 0.10), navy, self.root), ring(0.60, 0.085, (1.18, 0.88, 1), (0, 0, 0.14), material("trim", (0.10, 0.20, 0.62), 0.7), self.root)]
        self.marks = guest.letters(self.root)
        green, leaf = material("vine", (0.10, 0.36, 0.05), 0.6, 0.05), material("leaf", (0.20, 0.62, 0.10), 0.5, 0.15)
        self.vine = empty("vine", (0, 0, 0))
        self.liana = [rope([(0.012 * math.sin(2.1 * k), 0.012 * math.cos(1.7 * k), 0.16 * k) for k in range(22)], [0.012] + [0.026] * 21, green, self.vine)]
        for k in range(11):
            a = 2.4 * k
            blade = ball((0.17, 0.085, 0.022), (0.085 * math.cos(a), 0.085 * math.sin(a), 0.14 + 0.30 * k), leaf, self.vine)
            blade.rotation_euler = (0.5 * math.sin(a), 0.5, a)
            self.liana.append(blade)
        self.grip = empty("grip", (0, -0.030, -0.055), self.hands[1])
        self.cup = empty("cup", (0.02, -0.050, -0.055), self.hands[1])
        self.grip.scale = self.cup.scale = (0.25,) * 3
        self.fruit = empty("fruit", (0, -0.030, -0.055), self.hands[1])
        self.whole = rope([(0.012, 0, -0.105), (-0.022, 0, 0.0), (-0.022, 0, 0.10), (0.006, 0, 0.19), (0.040, 0, 0.255)], (0.026, 0.060, 0.064, 0.056, 0.016), yellow, self.fruit)
        self.stub = rope([(0.012, 0, -0.105), (-0.014, 0, -0.04), (-0.022, 0, 0.03), (-0.022, 0, 0.062)], (0.026, 0.056, 0.062, 0.060), yellow, self.fruit)
        self.flesh = rope([(-0.022, 0, 0.02), (-0.022, 0, 0.10), (0.004, 0, 0.18), (0.034, 0, 0.240)], (0.050, 0.052, 0.046, 0.020), pale, self.fruit)
        self.peels = [rope([(0, 0, 0)] * 4, (0.036, 0.040, 0.032, 0.007), yellow, self.fruit) for _ in range(3)]
        self.bulge = ball((0.17, 0.12, 0.15), (0.150, -0.385, -0.165), skin, self.head)
        top, throat, wing = empty("top", (0, 0.03, 0.330), self.head), empty("throat", (0, -0.005, 0.535), self.body), empty("wing", (0, 0.24, 0.42), self.body)
        top.rotation_euler = (math.radians(4), math.radians(4), 0)
        for anchor, size in ((top, 0.225), (throat, 0.198), (wing, 0.47)):
            anchor.scale = (size,) * 3
        face = dict(head=self.head, x=0.145, y=-0.432, z=0.042, r=0.112, w=0.440, mouth=(-0.488, -0.125))
        self.worn = Wardrobe(top, throat, self.grip, wing, face).make("wizard", "crown", "chef", "pirate", "santa", "cowboy", "cap", "shades", "moustache", "scarf", "chain", "cape", "wings", "jetpack", "wand", "sword", "spoon")
        self.worn.update(Wardrobe(top, throat, self.cup, wing, face).make("mug"))
        self.worn.update(Wardrobe(top, throat, self.grip, wing, dict(face, w=0.375)).make("patch"))
        self.worn.update(self.trinkets())

    def trinkets(self):
        gold, teal = material("gold", (1.0, 0.60, 0.10), 0.22, 0, 0.6), material("teal", (0.02, 0.38, 0.42), 0.45, 0, 0.2)
        glasses = [arc([(-0.040, -0.446, 0.060), (-0.015, -0.456, 0.075), (0.015, -0.456, 0.075), (0.040, -0.446, 0.060)], 0.012, gold, self.head)]
        for side in (-1, 1):
            rim = ring(0.106, 0.015, (1, 1, 1.03), (side * 0.146, -0.430, 0.042), gold, self.head)
            rim.rotation_euler = (math.radians(90), 0, math.radians(side * 13))
            glasses += [rim, arc([(side * 0.248, -0.400, 0.055), (side * 0.345, -0.30, 0.070), (side * 0.420, -0.17, 0.075), (side * 0.440, -0.06, 0.075)], 0.011, gold, self.head)]
        bow = [ball((0.075, 0.075, 0.085), (0, -0.245, 0.495), teal, self.body), ring(0.190, 0.018, (1.05, 1.0, 1), (0, -0.01, 0.525), teal, self.body)]
        for side in (-1, 1):
            loop = empty("loop", (side * 0.115, -0.232, 0.495), self.body)
            bow.append(blob([((0.10, 0.07, 0.09), (-side * 0.045, 0, 0)), ((0.14, 0.09, 0.155), (side * 0.030, 0, 0)), ((0.09, 0.08, 0.175), (side * 0.070, 0, 0))], teal, loop, 0.008, 4))
        return {"glasses": glasses, "bow": bow}

    IDLE = (0.300, -0.075, 0.150)

    def pose_for(self, name, i):
        n = guest.LENGTHS[name]
        t = i / n
        wave = lambda k, late=0.0: math.sin(TAU * k * t + late)
        idle = lambda side, drop=0.0: (side * self.IDLE[0], self.IDLE[1], self.IDLE[2] + 0.010 * wave(1) - drop)
        pose = dict(tail=t, eyes=blink(i, n // 2), reach=[idle(-1), idle(1)], open=[False, False], turned=[None, None], sink=0.012 * (0.5 - 0.5 * math.cos(TAU * t)))
        if name in ("wave", "raise"):
            up = 1 if name == "wave" else guest.spring(t, 5, 7)
            beat = wave(2) if name == "wave" else 0
            high = Vector((-0.560 - 0.075 * beat, -0.170, 0.700 + 0.020 * abs(beat)))
            pose.update(reach=[tuple(Vector(idle(-1)).lerp(high, up)), idle(1)], open=[up > 0.35, False], turned=[(180, -26 * beat, 0) if up > 0.35 else None, None], lean=(5 + 1.5 * beat) * up, smile=name == "wave" and 7 < i < 25, chat=0.6 if name == "wave" else 0, sway=-0.02 * up, tail=2 * t)
        elif name == "work":
            taps = [max(0, wave(4)), max(0, wave(4, math.pi))]
            pose.update(prop="laptop", seat=1, reach=[(side * (0.125 + 0.03 * wave(1, side)), -0.400, 0.150 + 0.060 * k) for side, k in zip((-1, 1), taps)], turned=[(62, 0, 0), (62, 0, 0)], open=[True, True], bow=11, nod=5 + 2.5 * wave(2), turn=5 * wave(1), look=-0.012, tail=t)
        elif name == "talk":
            pose.update(prop="headset", chat=0.5 + 0.5 * wave(5), nod=-2 + 3 * wave(2), turn=8 * wave(1, 1), lean=3 * wave(1),
                        reach=[(-0.250, -0.215, 0.285 + 0.01 * wave(2)), (0.400 + 0.045 * wave(2), -0.300 + 0.03 * wave(2, 1.5), 0.440 + 0.060 * wave(2, 1.5))], open=[False, True], turned=[None, (112, 18 * wave(2), 34)])
        elif name == "happy":
            if i < 7:
                k = math.sin(math.pi / 2 * i / 6)
                pose.update(sink=0.115 * k, reach=[(side * (0.34 + 0.05 * k), -0.02 + 0.15 * k, 0.17 + 0.03 * k) for side in (-1, 1)], bow=9 * k, smile=i > 2, chat=0.4)
            elif i < 20:
                k = (i - 7) / 13
                up, shake = 4 * k * (1 - k), math.sin(TAU * 2.5 * k)
                tall = smooth(k / 0.25)
                pose.update(lift=0.075 * up, sink=mix(0.115, 0, tall) + 0.05 * smooth((k - 0.8) / 0.2), tuck=0.13 * up, reach=[tuple(Vector((side * 0.38, 0.12, 0.20)).lerp(Vector((side * (0.50 + 0.05 * shake * side), -0.10, 0.81)), smooth(k / 0.28) * smooth((1.12 - k) / 0.30))) for side in (-1, 1)], open=[True, True], turned=[(180, -20 - 12 * shake, 0), (180, 20 - 12 * shake, 0)], smile=True, chat=1, lean=3 * shake, tail=t + 0.5 * k)
            else:
                k = (i - 20) / 10
                give = math.exp(-3.2 * k) * math.cos(6.5 * k) * (1 - smooth((k - 0.7) / 0.3))
                pose.update(sink=0.105 * max(give, -0.2) + pose["sink"], reach=[tuple(Vector((side * 0.46, -0.05, 0.34)).lerp(Vector(idle(side)), smooth(k / 0.8))) for side in (-1, 1)], smile=k < 0.8, chat=0.5 * (1 - k))
        elif name == "dance":
            beat, hop = wave(2), abs(wave(2, math.pi / 2))
            high = [0.5 - 0.5 * beat, 0.5 + 0.5 * beat]
            pose.update(prop="headset", smile=True, chat=0.45, sway=0.075 * beat, sink=0.055 * hop, lean=9 * beat, turn=10 * beat, nod=4 * hop, tail=2 * t, step=[0.075 * max(0, beat) ** 0.7, 0.075 * max(0, -beat) ** 0.7],
                        reach=[tuple(Vector((side * 0.330, -0.230, 0.300)).lerp(Vector((side * 0.520, -0.130, 0.790)), smooth(k))) for side, k in zip((-1, 1), high)], open=[k > 0.5 for k in high], turned=[(180, -side * -14, 0) if k > 0.5 else None for side, k in zip((-1, 1), high)])
        elif name == "sleep":
            pose = dict(rest=1, breath=0.5 - 0.5 * math.cos(TAU * t), snore=2 * t % 1, eyes=0)
        elif name == "wake":
            k = smooth((i - 5) / 9)
            reach = math.sin(math.pi * min(max((i - 9) / 13, 0), 1))
            pose.update(rest=1 - k, eyes=0 if i < 5 or 12 < i < 18 else 1, chat=0.95 * reach * (i > 10), reach=[tuple(Vector(idle(side)).lerp(Vector((side * 0.40, -0.02, 0.86)), reach)) for side in (-1, 1)], open=[reach > 0.4] * 2, turned=[(180, 12 * side, 0) if reach > 0.4 else None for side in (-1, 1)], nod=-9 * reach, sink=-0.02 * reach)
        elif name == "walk":
            pose = dict(yaw=42, tail=2 * t, eyes=blink(i, 16), nod=2 * wave(2), lean=2.5 * wave(1), sink=0.030 * (0.5 + 0.5 * math.cos(TAU * 2 * t)), bow=5, feet=[], reach=[], open=[False, False], turned=[None, None], turn=-10)
            for side, late in ((-1, 0.0), (1, 0.5)):
                p = (t + late) % 1
                pose["feet"].append((side * 0.115, mix(-0.235, 0.165, p / 0.55), 0.06, 0) if p < 0.55 else (side * 0.115, mix(0.165, -0.235, smooth((p - 0.55) / 0.45)), 0.06 + 0.115 * math.sin(math.pi * (p - 0.55) / 0.45), 34 * math.sin(math.pi * 2 * (p - 0.55) / 0.45)))
                swing = math.cos(TAU * p)
                pose["reach"].append((side * 0.285, 0.02 + 0.215 * swing, 0.155 + 0.085 * abs(swing)))
        elif name == "play":
            pose.update(self.meal(i, idle), tail=2 * t, busy=True)
        elif name == "climb":
            pose.update(self.ascent(i, idle), busy=True)
        return pose

    # Il sort la banane, l'épluche en trois gestes, croque deux fois, mâche, puis se frotte le ventre.
    def meal(self, i, idle):
        within = lambda a, b: smooth((i - a) / (b - a))
        there = lambda a, b, c, d: within(a, b) * (1 - within(c, d))
        shown = there(2, 8, 63, 68)
        bites = [there(28, 33, 35, 39), there(44, 48, 50, 54)]
        bite = max(bites)
        peeled = [within(at, at + 4) for at in (11, 16, 21)]
        pull = max(there(at - 3, at, at + 3, at + 5) for at in (11, 16, 21))
        down = max((within(at, at + 4) for at in (11, 16, 21) if at - 3 <= i <= at + 5), default=0)
        chew = max(there(36, 38, 43, 45), there(51, 53, 60, 62))
        rub = there(54, 58, 66, 70)
        chest = Vector((0.215, -0.365, 0.400))
        left = Vector(idle(-1)).lerp(Vector((0.02, -0.40, 0.600 - 0.170 * down)), pull).lerp(Vector((-0.02 + 0.055 * math.sin(i * 1.15), -0.330, 0.300 + 0.045 * math.cos(i * 1.15))), rub)
        return dict(banana=shown, peeled=peeled, eaten=(i >= 34) * 0.42 + (i >= 49) * 0.38, bite=bite, held=tuple(Vector(idle(1)).lerp(chest, shown)), reach=[tuple(left), tuple(Vector(idle(1)).lerp(chest, shown))], open=[rub > 0.4, False], turned=[(80, 0, -60) if rub > 0.4 else None, None],
                    turn=30 * bite + 9 * pull, nod=7 * pull + 3 * chew * math.sin(i * 1.6) - 3 * bite, lean=2 * math.sin(i * 1.6) * chew, chat=max(1.0 * bite * (i < 34 or 44 <= i < 49), 0), munch=chew * math.sin(i * 1.6), full=chew, smile=57 <= i <= 67, eyes=1 if not 39 <= i <= 42 else 0, look=-0.012 * pull)

    # La liane tombe, il grimpe une main après l'autre jusqu'à sortir du cadre, puis redescend en glissant.
    def ascent(self, i, idle):
        within = lambda a, b: smooth((i - a) / (b - a))
        face = within(7, 15) * (1 - within(80, 89))
        hold = within(13, 19) * (1 - within(78, 83))
        beat = 11
        pulls = min(max((i - 20) / beat, 0), 4)
        climbed = 0.44 * (math.floor(pulls * 2) + smooth(pulls * 2 % 1)) / 2
        slide = min(max((i - 69) / 10, 0), 1)
        lift = climbed * (1 - slide ** 1.6)
        reach, feet = [], []
        for side in (-1, 1):
            half = 0 if side < 0 else 0.5
            p = (pulls + half) % 1 if 20 <= i < 66 else 0.35
            grip = mix(0.79, 0.57, p / 0.6) if p < 0.6 else mix(0.57, 0.79, smooth((p - 0.6) / 0.4))
            away = 0.10 * math.sin(math.pi * (p - 0.6) / 0.4) if p > 0.6 and 20 <= i < 66 else 0
            reach.append(tuple(Vector(idle(side)).lerp(Vector((side * (0.022 + away), -0.440 + 0.3 * away, grip)), hold)))
            q = (p + 0.5) % 1
            tread = mix(0.165, 0.060, q / 0.6) if q < 0.6 else mix(0.060, 0.165, smooth((q - 0.6) / 0.4))
            feet.append((side * mix(0.165, 0.062, hold), mix(-0.10, -0.330, hold), mix(0.06, tread, hold), 52 * hold))
        land = i - 79
        dip = 0.10 * math.exp(-0.42 * land) * math.cos(0.75 * land) if land >= 0 else 0
        fall = 1 - within(0, 8)
        drop = 1.75 * (1 - min(i / 7, 1) ** 2) + 0.07 * math.sin(math.pi * min(max((i - 7) / 5, 0), 1)) + 1.75 * max((i - 83) / 9, 0) ** 2
        return dict(yaw=58 * face, scale=mix(0.94, 0.80, face), slide=-0.13 * face, lift=lift * 0.94, reach=reach, feet=feet, open=[False, False], turned=[None, None], sink=max(dip, -0.02) * (1 - within(88, 95)) + 0.012 * (1 - hold), turn=mix(16 * within(1, 5), -44, face), nod=-15 * within(0, 4) * (1 - within(9, 15)) - 7 * hold, bow=-3 * hold, lean=3 * math.sin(TAU * pulls) * hold,
                    chat=0.6 * within(1, 4) * (1 - within(9, 13)) + (1.0 if 67 < i < 80 else 0), smile=20 < i < 92, eyes=1, vine=drop, swing=(0.035 * math.sin(i * 1.3) * hold if 60 < i < 72 else 0), tail=i / 24)

    def put(self, k, spot, wanted, opened, aim=None):
        side = (-1, 1)[k]
        arm, hand = self.arms[k], self.hands[k]
        shoulder = mirror(side, *SHOULDER)
        spot = Vector(spot)
        way = spot - shoulder
        aim = aim or way.to_track_quat("-Z", "Y").to_matrix()
        arm.rotation_euler = aim.to_euler()
        back = aim.inverted()
        end, along = limb(self.tubes[k], Vector((0, 0, 0)), Vector((0, 0, -way.length)), back @ Vector((side * 0.9, 0.35, -0.55)), BONE)
        hand.location = end
        if wanted is None:
            turn = (aim @ along).to_track_quat("-Z", "Y").to_matrix()
        else:
            turn = Euler([math.radians(a) for a in wanted]).to_matrix()
        hand.rotation_euler = (back @ turn).to_euler()
        self.opened[k].hide_render, self.closed[k].hide_render = not opened, opened
        return turn

    def walkers(self):
        base = self.body.location
        for leg, foot, side in zip(self.legs, self.feet, (-1, 1)):
            limb(leg, Vector(base) + mirror(side, *HIP), foot.location + Vector((0, 0.045, 0.030)), Vector((side * 0.25, -1, 0)), KNEE)

    def pose(self, lift=0.0, squash=1.0, lean=0.0, turn=0.0, nod=0.0, left=8.0, right=8.0, eyes=1.0, smile=False, prop=None, type=None, tail=0.0, slide=0.0, look=0.0, chat=0.0, rest=0.0, breath=0.0, snore=None, yaw=0.0, stride=0.0, reach=None, open=(False, False), turned=(None, None), sink=0.0, tuck=0.0, step=(0, 0), feet=None, seat=0, bow=0.0, sway=0.0, banana=0.0, peeled=(0, 0, 0), eaten=0.0, bite=0.0, held=None, munch=0.0, full=0.0, busy=False, vine=None, swing=0.0, scale=None):
        squash = 1 + (squash - 1) * 0.6
        wide = 1 / math.sqrt(squash)
        bed = smooth(rest * 1.6)
        size = scale or 0.94
        self.root.location = (slide, 0, FLOOR + lift + 0.09 * bed)
        self.root.rotation_euler = (0, 0, math.radians(yaw))
        self.root.scale = (size * wide, size * wide, size * squash)
        self.body.location = (0.20 * rest + sway, 0.08 * rest, mix(STAND - sink - 0.115 * seat, -0.03, rest))
        self.body.scale = (1 + 0.42 * rest, 1 + 0.22 * rest, 1 - 0.10 * rest + 0.05 * breath * rest)
        self.body.rotation_euler = (math.radians(bow), math.radians(lean * 0.5), math.radians(turn * 0.25))
        self.head.location = (-0.26 * rest, -0.02 - 0.22 * rest, 0.86 - 0.47 * rest + 0.010 * breath)
        self.head.rotation_euler = (math.radians(nod - 0.6 * bow + 5 * rest), math.radians(lean - 7 * rest), math.radians(turn))
        self.head.scale = (1 - 0.30 * rest, 1 - 0.18 * rest, 1 + 0.06 * rest)
        for k, (foot, side) in enumerate(zip(self.feet, (-1, 1))):
            foot.rotation_euler = (0, 0, math.radians(side * 9))
            if feet:
                x, y, z, roll = feet[k]
                foot.location, foot.rotation_euler = (x, y, z), (math.radians(roll), 0, 0)
            elif seat:
                foot.location, foot.rotation_euler = (side * 0.330, -0.340, 0.085), (math.radians(-28), 0, math.radians(side * 14))
            else:
                foot.location = (side * 0.165, -0.10, 0.06 + step[k] + tuck)
                foot.rotation_euler.x = math.radians(26 * tuck / 0.10 if tuck else 12 * step[k] / 0.075)
        self.walkers()
        for leg in self.legs:
            leg.hide_render = rest > 0.55
        for foot in self.feet:
            for part in foot.children:
                part.hide_render = rest > 0.55
        for tube in self.tubes:
            tube.hide_render = rest > 0.55

        spots, aims = list(reach) if reach else [], [None, None]
        if not reach:
            for k, (side, raised) in enumerate(((-1, left), (1, right))):
                if raised <= 30:
                    spots.append((side * self.IDLE[0], self.IDLE[1], self.IDLE[2]))
                    continue
                # Les objets des trophées se règlent sur un bras tendu qui tourne sans vriller.
                aims[k] = Euler((math.radians(-0.18 * raised), math.radians(-side * raised), 0)).to_matrix()
                spots.append(tuple(mirror(side, *SHOULDER) + aims[k] @ Vector((0, 0, -0.44))))
        if rest:
            low = [(-0.10, -0.34, 0.12), (0.10, -0.40, 0.13)]
            spots = [tuple(Vector(a).lerp(Vector(b), rest)) for a, b in zip(spots, low)]
        # La main se place pour que le bout de la banane arrive dans la bouche, là où est la tête à cette image.
        axis = Vector((-0.12, -0.10, 1)).normalized()
        if banana:
            face = Matrix.Translation(self.head.location) @ self.head.rotation_euler.to_matrix().to_4x4()
            lips = face @ Vector((0, -0.455, -0.185))
            into = Vector((-0.62, 0.30, 0.72)).normalized()
            axis = axis.lerp(into, bite).normalized()
            spots[1] = tuple(Vector(held).lerp(lips - into * (0.262 - 0.20 * eaten), bite))
        turns = [self.put(k, spots[k], turned[k], bool(open[k]), aims[k]) for k in (0, 1)]
        if banana:
            grasp = axis.to_track_quat("Z", "Y").to_matrix() @ Matrix.Rotation(math.radians(-90), 3, "Z")
            self.hands[1].rotation_euler = (self.arms[1].rotation_euler.to_matrix().inverted() @ (grasp @ Euler((math.radians(90), 0, 0)).to_matrix())).to_euler()
            turns[1] = grasp @ Euler((math.radians(90), 0, 0)).to_matrix()
            self.fruit.rotation_euler = (turns[1].inverted() @ grasp).to_euler()
        if rest > 0.55:
            for part in (*self.opened, *self.closed):
                part.hide_render = True
        self.fruit.scale = (max(banana, 0.001) * 1.12,) * 3
        guest.carry(self.grip, self.cup, turns[1], mix(56, 30, smooth((spots[1][2] - 0.45) / 0.3)))
        for part in self.liana:
            part.hide_render = vine is None
        if vine is not None:
            ahead = math.radians(58)
            self.vine.location = (-0.13 + 0.80 * 0.44 * math.sin(ahead) + swing, -0.80 * 0.44 * math.cos(ahead), FLOOR + 0.10 + vine)
        started = banana > 0.03 and peeled[0] > 0.01
        self.whole.hide_render = banana <= 0.03 or started
        self.stub.hide_render = not started
        self.flesh.hide_render = not started or eaten > 0.75
        top = 1 - eaten
        guest.bend(self.flesh, [(-0.022, 0, 0.02), (mix(-0.022, -0.022, top), 0, 0.02 + 0.08 * top), (mix(-0.022, 0.004, top), 0, 0.02 + 0.16 * top), (mix(-0.022, 0.034, top), 0, 0.02 + 0.22 * top)])
        self.flesh.data.splines[0].points[3].radius = mix(0.050, 0.020, smooth((top - 0.6) / 0.4))
        for k, (strip, fold) in enumerate(zip(self.peels, peeled)):
            strip.hide_render = not started
            a = TAU * k / 3 + 2.4
            x, y = math.cos(a), math.sin(a)
            shut = [(-0.022 + 0.034 * x, 0.034 * y, 0.05), (-0.018 + 0.036 * x, 0.036 * y, 0.12), (0.006 + 0.030 * x, 0.030 * y, 0.195), (0.038 + 0.008 * x, 0.008 * y, 0.255)]
            loose = [(-0.022 + 0.040 * x, 0.040 * y, 0.05), (-0.022 + 0.115 * x, 0.115 * y, 0.095), (-0.022 + 0.165 * x, 0.165 * y, 0.020), (-0.022 + 0.165 * x, 0.165 * y, -0.085)]
            guest.bend(strip, [tuple(mix(p, q, fold) for p, q in zip(one, other)) for one, other in zip(shut, loose)])
        self.bulge.hide_render = full < 0.1
        self.bulge.scale = (0.17 + 0.05 * full, 0.12 + 0.045 * full, 0.15 + 0.04 * full * (1 + 0.5 * munch))

        for part in self.cushion:
            part.hide_render = bed <= 0.02
            part.location.z = {True: 0.0, False: 0.05}[part is self.cushion[0]]
            grown = smooth(bed / 0.6)
            part.scale = (max(1.50 * grown, 0.01), max(1.10 * grown, 0.01), 0.30 * max(bed, 0.01)) if part is self.cushion[0] else (max(1.18 * grown, 0.01), max(0.88 * grown, 0.01), max(bed, 0.01))
        shut = eyes <= 0.01
        for eye in self.eyes:
            eye.scale = (1, 1, max(eyes, 0.1))
            eye.location.z = 0.045 + look
            for part in eye.children:
                part.hide_render = smile or shut or (eyes < 0.5 and part.active_material.name == "shine")
        for line in self.smiles:
            line.hide_render = shut or not smile
        for line in self.lids:
            line.hide_render = not shut
        loud = max(chat, 0.55 * smile) * (1 - full)
        self.mouth.hide_render = self.tongue.hide_render = loud < 0.12
        self.lips.hide_render = loud >= 0.12
        self.lips.location = (0.014 * munch, 0, 0.012 * abs(munch))
        self.mouth.scale = (0.15 + 0.03 * loud, 0.05, 0.045 + 0.125 * loud)
        self.tongue.scale = (0.095, 0.05, 0.020 + 0.030 * loud)
        self.tongue.location.z = -0.168 - 0.040 * loud
        for name, parts in self.props.items():
            for part in parts:
                part.hide_render = name != prop
        wag = math.sin(TAU * tail)
        up = [(0.04, 0.18, 0.14), (0.34, 0.34, 0.05), (0.64, 0.27, 0.12), (0.74 + 0.03 * wag, 0.20, 0.40), (0.73 + 0.07 * wag, 0.18, 0.70), (0.55 + 0.09 * wag, 0.18, 0.76), (0.51 + 0.08 * wag, 0.18, 0.61), (0.63 + 0.08 * wag, 0.18, 0.59)]
        if yaw:
            behind = [(0, 0.18, 0.14), (0.02 * wag, 0.40, 0.08), (0.05 * wag, 0.62, 0.16), (0.08 * wag, 0.70, 0.42), (0.09 * wag, 0.64, 0.68), (0.09 * wag, 0.48, 0.72), (0.09 * wag, 0.46, 0.58), (0.09 * wag, 0.57, 0.56)]
            up = [tuple(mix(a, b, min(yaw / 40, 1)) for a, b in zip(p, q)) for p, q in zip(up, behind)]
        curl = [(0.10, 0.22, 0.20), (0.34, 0.24, 0.18), (0.46, 0.08, 0.17), (0.44, -0.12, 0.17), (0.34, -0.27, 0.17), (0.20, -0.34, 0.17), (0.08, -0.36, 0.17), (0.00, -0.34, 0.18)]
        guest.bend(self.tail, [tuple(mix(a, b, rest) for a, b in zip(p, q)) for p, q in zip(up, curl)])
        guest.drift(self.marks, snore, (0.22, -0.1, 0.92))


if __name__ == "__main__":
    guest.main(Monkey, ("fur",))

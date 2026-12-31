import math
import os
import sys

import bpy
from mathutils import Euler, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from garments import HELD
from claude3d import TAU, arc, ball, blink, box, cone, empty, finish, glow, material, mix, ring, setup, smooth, spring

LENGTHS = {"work": 24, "wave": 32, "raise": 9, "talk": 40, "happy": 30, "sleep": 48, "wake": 24, "dance": 48, "play": 72, "climb": 96, "walk": 24}


FLAT = {"flat-walk": ("walk", 6, 18), "flat-work": ("work", 1, 4), "flat-wave": ("wave", 4, 12), "flat-talk": ("talk", 2, 6), "flat-happy": ("happy", 13), "flat-sleep": ("sleep", 10)}


def bend(curve, points):
    for p, co in zip(curve.data.splines[0].points, points):
        p.co = (*co, 1)


def pose_for(name, i):
    n = LENGTHS[name]
    t = i / n
    two = math.sin(TAU * 2 * t)
    if name == "work":
        return dict(prop="laptop", type=(math.sin(TAU * 4 * t), math.sin(TAU * 4 * t + math.pi)), nod=2 + 2 * two, eyes=blink(i, 14), tail=t, look=-0.02)
    if name == "walk":
        stride = math.sin(TAU * t)
        return dict(yaw=34, stride=stride, lift=0.10 * abs(math.cos(TAU * t)), lean=3 * stride, tail=2 * t, left=14, right=14, eyes=blink(i, 16))
    if name == "wave":
        return dict(left=104 + 24 * two, lean=4 + 2 * two, tail=2 * t, eyes=blink(i, 20))
    if name == "raise":
        return dict(left=104 * spring(t, 5, 7), lean=4 * smooth(t), tail=0)
    if name == "talk":
        return dict(prop="headset", lean=4 * math.sin(TAU * t), turn=7 * math.sin(TAU * t + 1), right=30 + 26 * math.sin(TAU * 2 * t), left=12 + 8 * math.sin(TAU * t), tail=t, eyes=blink(i, 27), chat=0.5 + 0.5 * math.sin(TAU * 5 * t))
    if name == "happy":
        if i < 6:
            return dict(squash=1 - 0.18 * math.sin(math.pi / 2 * i / 6), smile=True, tail=t)
        if i < 20:
            k = (i - 6) / 14
            up = 4 * k * (1 - k)
            return dict(lift=0.09 * up, squash=0.82 + 0.22 * smooth(k * 4) - 0.10 * smooth((k - 0.7) / 0.3), left=112 * math.sin(math.pi * k), right=112 * math.sin(math.pi * k), smile=True, tail=t)
        k = (i - 20) / 10
        settle = math.exp(-3.8 * k) * (1 - smooth((k - 0.7) / 0.3))
        return dict(squash=1 - 0.18 * settle * math.cos(7 * k), smile=True, tail=t)
    if name == "dance":
        up = abs(math.sin(math.pi * 4 * t))
        sway = math.sin(TAU * 2 * t)
        return dict(prop="headset", smile=True, lean=11 * sway, turn=8 * sway, squash=0.90 + 0.12 * up, slide=0.08 * sway, left=62 + 58 * sway, right=62 - 58 * sway, tail=2 * t)
    if name == "sleep":
        return dict(rest=1, breath=0.5 - 0.5 * math.cos(TAU * t), snore=2 * t % 1, eyes=0)
    k = smooth((i - 6) / 10)
    stretch = math.sin(math.pi * min(max((i - 8) / 13, 0), 1))
    return dict(rest=1 - k, eyes=0 if i < 5 else 1, left=112 * stretch, right=112 * stretch, squash=1 + 0.08 * stretch, smile=10 < i < 19, tail=t)


# Un objet tenu droit traverserait la tête : il penche vers l'extérieur. La tasse, elle, reste droite.
def carry(grip, cup, held, away):
    back = held.inverted()
    grip.rotation_euler = (back @ Euler((math.radians(15), math.radians(away), 0)).to_matrix()).to_euler()
    cup.rotation_euler = back.to_euler()


def letters(parent):
    mat = glow("snore", (0.62, 0.72, 1.0), 0.9)
    made = []
    for _ in range(3):
        bpy.ops.object.text_add()
        o = bpy.context.object
        o.data.body = "z"
        o.data.extrude = 0.03
        o.data.bevel_depth = 0.012
        o.data.align_x = "CENTER"
        o.data.materials.append(mat)
        o.parent = parent
        made.append(o)
    return made


def drift(marks, snore, start):
    for k, letter in enumerate(marks):
        letter.hide_render = snore is None
        if snore is None:
            continue
        life = (snore + k / 3) % 1
        letter.location = (start[0] + 0.26 * life + 0.05 * math.sin(TAU * life), start[1], start[2] + 0.34 * life)
        size = 0.36 * math.sin(math.pi * life) ** 0.6 * (0.6 + 0.6 * life)
        letter.scale = (max(size, 0.001),) * 3
        letter.rotation_euler = (math.radians(80), math.radians(12 * math.sin(TAU * life)), math.radians(-16))


# Une couche ne garde qu'elle-même : tout le reste cache sans se voir, pour se poser juste au bon endroit.
def isolate(kept):
    for o in bpy.data.objects:
        if o.type in ("MESH", "CURVE", "FONT") and o not in kept:
            o.is_holdout = True


# Le style léger : chaque couleur en deux tons unis, vue de face, comme un dessin.
def flatten(actor, scene):
    actor.grown = True
    for o in bpy.data.objects:
        for m in [m for m in o.modifiers if m.type == "PARTICLE_SYSTEM"]:
            o.modifiers.remove(m)
    for m in bpy.data.materials:
        nodes, links = m.node_tree.nodes, m.node_tree.links
        old = next((n for n in nodes if n.type == "BSDF_PRINCIPLED"), None)
        if not old:
            continue
        paint = next((n for n in nodes if n.type == "VERTEX_COLOR"), None)
        shine = old.inputs["Emission Strength"].default_value > 0.5
        spot, dot, edge, tone, light = (nodes.new("ShaderNode" + kind) for kind in ("NewGeometry", "VectorMath", "Math", "Mix", "Emission"))
        dot.operation = "DOT_PRODUCT"
        dot.inputs[1].default_value = (-0.42, -0.45, 0.79)
        edge.operation = "GREATER_THAN"
        edge.inputs[1].default_value = -1 if shine else -0.05
        tone.data_type = "RGBA"
        links.new(spot.outputs["Normal"], dot.inputs[0])
        links.new(dot.outputs["Value"], edge.inputs[0])
        links.new(edge.outputs[0], tone.inputs["Factor"])
        for name, k in (("A", 0.62), ("B", 1.12)):
            side = next(i for i in tone.inputs if i.name == name and i.type == "RGBA")
            if paint:
                dim = nodes.new("ShaderNodeVectorMath")
                dim.operation = "SCALE"
                dim.inputs["Scale"].default_value = k
                links.new(paint.outputs["Color"], dim.inputs[0])
                links.new(dim.outputs[0], side)
            else:
                side.default_value = (*(c * k for c in old.inputs["Base Color"].default_value[:3]), 1)
        links.new(next(o for o in tone.outputs if o.type == "RGBA"), light.inputs["Color"])
        links.new(light.outputs[0], next(n for n in nodes if n.type == "OUTPUT_MATERIAL").inputs["Surface"])
    target = Vector((0, 0, 0.12))
    scene.camera.location = target + Vector((0, -4.9, 0.45))
    scene.camera.rotation_euler = (target - scene.camera.location).to_track_quat("-Z", "Y").to_euler()


def main(character, tinted):
    out, size, *jobs = sys.argv[sys.argv.index("--") + 1:]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.preferences.addon_enable(module="cycles")
    scene = setup(int(size))
    actor = character()
    layer = jobs.pop(0)[1:] if jobs[0].startswith("+") else None
    if jobs[0] in FLAT:
        flatten(actor, scene)
    scene.cycles.samples = 24 if layer == "tint" else 64 if layer else 96
    if layer == "tint":
        mask = glow("mask", (1, 1, 1), 1)
        kept = [o for o in bpy.data.objects if o.type in ("MESH", "CURVE") and o.active_material and o.active_material.name in tinted]
        for o in kept:
            o.data.materials[0] = mask
        isolate(kept)
    elif layer:
        isolate(actor.worn[layer])
    for name, parts in actor.worn.items():
        for o in parts:
            if name == layer:
                o.hide_render = False
            else:
                bpy.data.objects.remove(o)
    neck = actor.worn[layer] if layer in getattr(character, "neck", ()) else []
    held = actor.worn[layer] if layer in HELD else []
    actor.worn = {}
    for job in jobs:
        name, _, only = job.partition(":")
        clip, *chosen = FLAT.get(name, (name,))
        for k, i in enumerate(chosen or ([int(k) for k in only.split(",")] if only else range(LENGTHS[name]))):
            path = os.path.join(out, f"{name}_{k if chosen else i:02}.png")
            if os.path.exists(path):
                continue
            pose = getattr(actor, "pose_for", pose_for)(clip, i)
            actor.pose(**pose)
            for o in held:
                o.hide_render = pose.get("prop") == "laptop" or pose.get("rest", 0) > 0.3 or pose.get("busy", False)
            for o in neck:
                o.hide_render = pose.get("rest", pose.get("bed", 0)) > 0.3
            scene.render.filepath = path
            bpy.ops.render.render(write_still=True)

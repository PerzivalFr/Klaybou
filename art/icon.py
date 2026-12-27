import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
from claude3d import Character, setup

out, size = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.preferences.addon_enable(module="cycles")
scene = setup(int(size))
scene.cycles.samples = 128
hero = Character()
hero.pose(left=34, right=34, tilt=-4, squash=1.12)
for arm in hero.arms:
    arm.scale = (0.72, 1.15, 1.15)
for eye in hero.eyes:
    eye.scale = (1.25, 1, 1.25)
camera = scene.camera
target = Vector((0.0, 0, 0.02))
camera.location = target + Vector((-0.75, -4.7, 0.75))
camera.rotation_euler = (target - camera.location).to_track_quat("-Z", "Y").to_euler()
camera.data.lens = 112
scene.render.filepath = out
bpy.ops.render.render(write_still=True)

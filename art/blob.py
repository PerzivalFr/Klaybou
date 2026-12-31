import math

import bpy
from mathutils import Matrix

from claude3d import ball, finish


# Des boules fondues en une seule forme lisse : (taille, place, rotation).
def merge(balls, voxel, soft):
    verts, faces = [], []
    for b in balls:
        o = ball(b[0], b[1], None, None)
        if len(b) > 2:
            o.rotation_euler = [math.radians(a) for a in b[2]]
        turn = Matrix.LocRotScale(o.location, o.rotation_euler, o.scale)
        base = len(verts)
        verts += [tuple(turn @ v.co) for v in o.data.vertices]
        faces += [tuple(base + i for i in p.vertices) for p in o.data.polygons]
        bpy.data.objects.remove(o)
    mesh = bpy.data.meshes.new("blob")
    mesh.from_pydata(verts, [], faces)
    o = bpy.data.objects.new("blob", mesh)
    bpy.context.collection.objects.link(o)
    whole = o.modifiers.new("whole", "REMESH")
    whole.mode, whole.voxel_size = "VOXEL", voxel
    calm = o.modifiers.new("calm", "SMOOTH")
    calm.factor, calm.iterations = 0.5, soft
    bpy.context.view_layer.update()
    done = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(o)
    return done


def blob(balls, mat, parent, voxel=0.013, soft=10):
    o = bpy.data.objects.new("blob", merge(balls, voxel, soft))
    bpy.context.collection.objects.link(o)
    o.data.materials.clear()
    return finish(o, mat, parent)

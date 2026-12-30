"""Renderiza en Blender el stream de vértices preparado por el motor."""
from pathlib import Path
import struct
import sys

import bpy
from mathutils import Vector


def linear(sample):
    return sample / 12.92 if sample <= .04045 else ((sample + .055) / 1.055) ** 2.4


def render(root, revision, pose):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    folder = root / revision
    atlas = (folder / "skin.rgb").read_bytes()
    rows = list(struct.iter_unpack("<12f", (folder / f"{pose}.bin").read_bytes()))
    mesh = bpy.data.meshes.new(f"{revision} {pose}")
    mesh.from_pydata([(v[0], v[2], -v[1]) for v in rows], [],
                     [(i, i + 1, i + 2) for i in range(0, len(rows), 3)])
    mesh.update()
    colors = mesh.color_attributes.new(name="Color", type="FLOAT_COLOR", domain="POINT")
    for color, v in zip(colors.data, rows):
        if v[8] == 9:
            rgb = v[5:8]
        else:
            u, t = (min(511, max(0, int(c * 512))) for c in v[3:5])
            index = (512 * t + u) * 3
            rgb = tuple(component * v[5] / 255 for component in atlas[index:index + 3])
        color.color = (*map(linear, rgb), 1)
    obj = bpy.data.objects.new(mesh.name, mesh)
    bpy.context.collection.objects.link(obj)
    bpy.ops.object.camera_add(location=(0, 0, 0))
    camera = bpy.context.object
    camera.rotation_euler = Vector((0, 1, 0)).to_track_quat("-Z", "Y").to_euler()
    camera.data.lens = 36 * 1.68 * 540 / (2 * 960)
    camera.data.clip_start = .15
    camera.data.clip_end = 8
    scene = bpy.context.scene
    scene.camera = camera
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "VERTEX"
    scene.render.resolution_x = 960
    scene.render.resolution_y = 540
    scene.render.resolution_percentage = 100
    scene.render.filepath = str(root / f"composicion-{revision}-{pose}.png")
    bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    root = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
    for revision in ("antes", "despues"):
        for pose in ("reposo", "ads", "recarga"):
            render(root, revision, pose)

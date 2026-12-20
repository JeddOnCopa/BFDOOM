"""Construye y mide la escena editable AAP-B/C desde el rig aprobado."""
import json
import math
from pathlib import Path
import re
import sys

import bpy
from mathutils import Euler, Matrix, Vector
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
SOURCE = ROOT / "assets/source/viewmodels/founder-hand-rig.blend"
CAMERA_AXES = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]])
FACES = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1),
         (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]


def pistol_parts():
    source = (ROOT / "bfsdl/src/viewmodel.rs").read_text(encoding="utf-8")
    body = source.split("const PISTOL: [BoxPart; 12] = [", 1)[1].split("    ];", 1)[0]
    pattern = r"(part|tapered)\(\s*(\[[^\]]+\]),\s*(\[[^\]]+\]),\s*(\[[^\]]+\]|[A-Z_]+)(?:,\s*([\d.]+))?\s*,?\s*\)"
    for kind, center, half, color, taper in re.findall(pattern, body):
        if not color.startswith("["):
            color = re.search(rf"const {color}: \[u8; 3\] = (\[[^\]]+\])", source)[1]
        center, half, color = map(json.loads, (center, half, color))
        points = np.array([
            [center[axis] + half[axis] * (float(taper) if taper and axis < 2 and i & 4 else 1)
             * (1 if i & (1 << axis) else -1) for axis in range(3)]
            for i in range(8)
        ])
        yield points, color


def planes(points):
    origin = points[np.array(FACES)[:, 0]]
    side_a = points[np.array(FACES)[:, 1]] - origin
    side_b = points[np.array(FACES)[:, 2]] - origin
    normals = np.cross(side_a, side_b)
    normals /= np.linalg.norm(normals, axis=1)[:, None]
    normals *= np.where(np.sum(normals * (points.mean(axis=0) - origin), axis=1) > 0, -1, 1)[:, None]
    return normals, np.sum(origin * normals, axis=1)


def distances(points, solids):
    return np.stack([(offset - points @ normal.T).min(axis=1) for normal, offset in solids], axis=1)


def metrics(points, solids):
    result = []
    for part, penetration in enumerate(distances(points, solids).T):
        result.append({
            "pieza": part,
            "contactos_hasta_0_002": int((abs(penetration) <= .002).sum()),
            "interiores_mas_0_002": int((penetration > .002).sum()),
            "profundos_mas_0_01": int((penetration > .01).sum()),
            "profundidad_maxima": round(max(0., float(penetration.max())), 6),
        })
    return result


def collection(name):
    result = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(result)
    return result


def attach(obj, target):
    for old in list(obj.users_collection):
        old.objects.unlink(obj)
    target.objects.link(obj)


def empty(name, target):
    result = bpy.data.objects.new(name, None)
    target.objects.link(result)
    result.empty_display_size = .07
    return result


def material(name, color):
    result = bpy.data.materials.new(name)
    result.diffuse_color = (*[v / 255 for v in color], 1)
    result.use_nodes = True
    shader = result.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = result.diffuse_color
    shader.inputs["Roughness"].default_value = .61
    return result


def make_pistol(parts):
    target = collection("01 | Pistola original")
    for index, (points, color) in enumerate(parts):
        mesh = bpy.data.meshes.new(f"Pistola pieza {index:02}")
        # Rust uses X right, Y down and Z forward. Blender scene uses X right, Y forward and Z up.
        mesh.from_pydata((points @ CAMERA_AXES.T).tolist(), [], [tuple(reversed(f)) for f in FACES])
        obj = bpy.data.objects.new(mesh.name, mesh)
        target.objects.link(obj)
        mesh.materials.append(material(mesh.name, color))


def curl(rig, amount):
    rig.animation_data_clear()
    weight = amount * amount * (3 - 2 * amount)
    for index, bone in enumerate(rig.pose.bones):
        bone.matrix_basis = Matrix.Identity(4)
        bone.rotation_mode = "XYZ"
        if index >= 3:
            segment = index - 3
            bone.rotation_euler.x = -[.90, 1.06, .57][segment % 3] * weight * (.47 if segment < 3 else 1)


def hand_copy(mesh_source, rig_source, target, label, amount):
    rig = rig_source.copy()
    rig.data = rig_source.data.copy()
    rig.name = f"Rig | {label}"
    target.objects.link(rig)
    rig.parent = None
    rig.matrix_world = Matrix.Identity(4)
    rig.show_in_front = True
    curl(rig, amount)
    mesh = mesh_source.copy()
    mesh.data = mesh_source.data.copy()
    mesh.name = f"Malla | {label}"
    target.objects.link(mesh)
    mesh.parent = None
    mesh.matrix_world = Matrix.Identity(4)
    mesh.hide_set(False)
    mesh.hide_render = False
    for modifier in mesh.modifiers:
        if modifier.type == "ARMATURE":
            modifier.object = rig
            modifier.show_viewport = modifier.show_render = True
    return mesh, rig


def local_points(mesh, world=False):
    bpy.context.view_layer.update()
    deps = bpy.context.evaluated_depsgraph_get()
    evaluated = mesh.evaluated_get(deps)
    temporary = evaluated.to_mesh()
    try:
        return np.asarray([tuple(evaluated.matrix_world @ v.co if world else v.co) for v in temporary.vertices])
    finally:
        evaluated.to_mesh_clear()


def position_rig(mesh, rig, target, label, axis_map, rotation, anchor):
    # Split the existing affine mapping across two Blender objects to preserve its shear.
    parent = empty(f"Anclaje | {label}", target)
    parent.location = CAMERA_AXES @ anchor
    parent.rotation_euler = (Matrix(CAMERA_AXES) @ Matrix(rotation) @ Matrix(CAMERA_AXES).transposed()).to_euler()
    scaled = empty(f"Conversión | {label}", target)
    scaled.parent = parent
    axes = empty(f"Ejes anatómicos | {label}", target)
    axes.parent = scaled
    left, scales, right = np.linalg.svd(CAMERA_AXES @ axis_map)
    if np.linalg.det(left) < 0:
        left[:, -1] *= -1
        scales[-1] *= -1
    if np.linalg.det(right) < 0:
        right[-1, :] *= -1
        scales[-1] *= -1
    scaled.rotation_euler = Matrix(left).to_euler()
    scaled.scale = scales
    axes.rotation_euler = Matrix(right).to_euler()
    rig.parent = axes
    mesh.parent = axes


def candidate(points, axis_map, side, solids):
    # Seed a pose around the side of the grip and minimize intrusion into the
    # original convex pieces while keeping palm and forearm near reference marks.
    base = points @ axis_map.T
    sample = base[::3]
    palm = base[np.argmin(np.linalg.norm(points - [0., .17, 0.], axis=1))]
    wrist = base[np.argmin(np.linalg.norm(points - [0., -.18, 0.], axis=1))]
    fingertips = base[np.argsort(points[:, 1])[-12:]]
    tip_goal = np.array([.075, .33, 1.45] if side > 0 else [-.085, .352, 1.46])
    palm_goal = np.array([.15, .29, 1.30] if side > 0 else [-.145, .31, 1.38])
    wrist_goal = np.array([.19, .40, 1.13] if side > 0 else [-.195, .43, 1.18])
    params = np.array([-.55, 0., 0., *palm_goal])
    rng = np.random.default_rng(85 if side > 0 else 97)

    def score(values):
        rotation = np.asarray(Euler(tuple(values[:3])).to_matrix())
        offset = values[3:]
        posed = sample @ rotation.T + offset
        intrusion = np.maximum(distances(posed, solids).max(axis=1) - .002, 0)
        return (40 * (intrusion**2).mean() + 12 * intrusion.max()**2
                + .35 * np.sum((palm @ rotation.T + offset - palm_goal)**2)
                + .2 * np.sum((wrist @ rotation.T + offset - wrist_goal)**2)
                + .4 * np.sum((fingertips.mean(axis=0) @ rotation.T + offset - tip_goal)**2))

    best = score(params)
    for step in np.linspace(1., .07, 700):
        test = params + rng.normal(size=6) * np.array([.25, .25, .25, .047, .047, .047]) * step
        value = score(test)
        if value < best:
            params, best = test, value
    return np.asarray(Euler(tuple(params[:3])).to_matrix()), params[3:]


def camera(name, location, target, stereoscopic=False):
    data = bpy.data.cameras.new(name)
    obj = bpy.data.objects.new(name, data)
    cameras.objects.link(obj)
    obj.location = CAMERA_AXES @ location
    obj.rotation_euler = (Vector(CAMERA_AXES @ target) - obj.location).to_track_quat("-Z", "Y").to_euler()
    if stereoscopic:
        data.sensor_fit = "VERTICAL"
        data.lens = .84 * data.sensor_height
    else:
        data.type = "ORTHO"
        data.ortho_scale = 1.75
    data.clip_start = .15
    return obj


def inspect_saved_scene(path):
    bpy.ops.wm.open_mainfile(filepath=str(path))
    pieces = bpy.data.collections["01 | Pistola original"]
    solids = [planes(local_points(obj, world=True) @ CAMERA_AXES) for obj in sorted(pieces.objects, key=lambda obj: obj.name)]
    result = {}
    for label in ("Dominante", "Apoyo"):
        mesh = bpy.data.objects[f"Malla | {label}"]
        points = local_points(mesh, world=True) @ CAMERA_AXES
        result[label] = metrics(points, solids)
    (OUT / "inspeccion-editada.json").write_text(json.dumps(result, indent=2), encoding="utf-8")


if len(sys.argv) > sys.argv.index("--") + 2:
    inspect_saved_scene(Path(sys.argv[sys.argv.index("--") + 2]).resolve())
    raise SystemExit(0)


bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
scene = bpy.context.scene
hand = bpy.data.objects["Founder hand | editable cage"]
rig = bpy.data.objects["Founder rig"]
for obj in list(scene.objects):
    if obj not in (rig, hand):
        bpy.data.objects.remove(obj, do_unlink=True)
original = collection("00 | Original conservado")
attach(hand, original)
attach(rig, original)
original.hide_viewport = original.hide_render = True
# The cage uses its existing procedural surface. Retain the exact runtime bake
# as a packed review image without assigning its UV islands to the cage.
skin = bpy.data.images.new("Piel | horneado runtime sRGB", width=512, height=512, alpha=False)
skin.colorspace_settings.name = "sRGB"
pixels = np.ones((512 * 512, 4), dtype=np.float32)
pixels[:, :3] = np.frombuffer((ROOT / "bfsdl/assets/founder-skin.rgb").read_bytes(), dtype=np.uint8).reshape(-1, 3) / 255
skin.pixels.foreach_set(pixels.ravel())
skin.pack()
skin.use_fake_user = True
parts = list(pistol_parts())
assert len(parts) == 12
solids = [planes(points) for points, _ in parts]
make_pistol(parts)
before = collection("02 | Referencia AW-GPU-BUG-005")
after = collection("03 | Pose candidata editable")
cameras = collection("04 | Cámaras de revisión")
report = {}
for label, side, old, amount in [
    ("Dominante", 1., [.083, .307, 1.23], .73),
    ("Apoyo", -1., [-.105, .303, 1.48], .59),
]:
    axes = np.array([[side*.27, -side*.14, side*.27], [0, -.34, -.30], [.08, .42, 0]])
    base_mesh, base_rig = hand_copy(hand, rig, before, f"{label} referencia", amount)
    old_points = local_points(base_mesh)
    position_rig(base_mesh, base_rig, before, f"{label} referencia", axes, np.eye(3), old)
    mesh, pose_rig = hand_copy(hand, rig, after, label, .64 if side > 0 else .55)
    points = local_points(mesh)
    rotation, anchor = candidate(points, axes, side, solids)
    position_rig(mesh, pose_rig, after, label, axes, rotation, anchor)
    report[label] = {"vertices": len(points),
                     "referencia": metrics(old_points @ axes.T + old, solids),
                     "candidata": metrics(points @ axes.T @ rotation.T + anchor, solids)}
    print(label, report[label], flush=True)

# Invert the runtime root in weapon space to reproduce its idle first-person camera.
yaw = -.18
cy, sy = math.cos(yaw), math.sin(yaw)
root = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
pivot = np.array([0, 0, 1.3])
eye = pivot + root.T @ (-pivot - np.array([.36, .16, 0]))
fps = camera("FPS | reposo", eye, eye + root.T @ [0, 0, 1], True)
ads = camera("FPS | ADS", np.array([0., 0., 0.]), np.array([0., 0., 1.]), True)
side = camera("Inspección | lateral", np.array([2.7, -.6, .3]), np.array([0., .29, 1.5]))
top = camera("Inspección | superior", np.array([-.55, -2.2, .85]), np.array([0., .25, 1.5]))
scene.camera = fps
scene.render.engine = "BLENDER_EEVEE_NEXT"
scene.eevee.taa_samples = 12
lights = collection("05 | Luz neutra")
for name, position, energy, size in [
    ("Principal", (0.8, -.7, 2.1), 110., 1.7),
    ("Relleno", (-1.2, 1.1, .7), 70., 2.),
    ("Contorno", (.3, 2.8, 1.4), 65., 1.3),
]:
    data = bpy.data.lights.new(name, "AREA")
    data.energy, data.shape, data.size = energy, "DISK", size
    obj = bpy.data.objects.new(name, data)
    lights.objects.link(obj)
    obj.location = position
    obj.rotation_euler = (Vector((0., 1.3, -.2)) - obj.location).to_track_quat("-Z", "Y").to_euler()
scene.display.shading.light = "STUDIO"
scene.display.shading.color_type = "MATERIAL"
scene.display.shading.show_shadows = True
scene.display.shading.show_cavity = True
scene.display.shading.background_type = "WORLD"
scene.world.color = (.12, .12, .12)
scene.render.resolution_x = 960
scene.render.resolution_y = 540
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"
scene.view_settings.view_transform = "Standard"
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type == "VIEW_3D":
            area.spaces.active.region_3d.view_perspective = "CAMERA"
before.hide_render = before.hide_viewport = True
bpy.context.preferences.filepaths.save_version = 0
scene.camera = fps
bpy.ops.wm.save_as_mainfile(filepath=str(OUT / "pistol-anatomical-studio.blend"))
for name, view, baseline in [
    ("antes-fps", fps, True), ("despues-fps", fps, False),
    ("antes-lateral", side, True), ("despues-lateral", side, False),
    ("despues-superior", top, False), ("despues-ads", ads, False),
]:
    before.hide_render = not baseline
    after.hide_render = baseline
    scene.camera = view
    scene.render.filepath = str(OUT / f"{name}.png")
    bpy.ops.render.render(write_still=True)
(OUT / "penetraciones.json").write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")

"""AV-C: dos composiciones estáticas editables sobre el recurso Umbral aprobado."""
import hashlib
import json
from pathlib import Path
import re
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
SOURCE = ROOT / "assets/source/viewmodels/umbral-material-evolution.blend"
HAND = ("Dominante", "Apoyo")

# Todas las coordenadas pertenecen al viewmodel ficticio.
PROPOSALS = {
    "A": ("Envolvente", [
        ((.278,1.247,-.357), (-.20,.94,.28), (.94,.16,.18), .350, [.50,.68,.64,.54]),
        ((-.294,1.290,-.337), (.30,.87,.39), (-.91,.19,.17), .340, [.50,.63,.63,.52]),
    ]),
    "B": ("Apoyo bajo", [
        ((.298,1.245,-.315), (-.21,.94,.28), (.94,.15,.18), .348, [.49,.67,.62,.53]),
        ((-.033,1.394,-.508), (.51,.65,.56), (-.20,.70,-.68), .340, [.54,.65,.62,.51]),
    ]),
}


def collection(scene, name):
    item = bpy.data.collections.new(name)
    scene.collection.children.link(item)
    return item


def posed_points(obj, world=False):
    """Muestrea la malla evaluada, como la inspección de Anatomical Animation Studio."""
    deps = bpy.context.evaluated_depsgraph_get()
    posed = obj.evaluated_get(deps)
    mesh = posed.to_mesh()
    try:
        return np.asarray([tuple(posed.matrix_world @ v.co if world else v.co)
                           for v in mesh.vertices])
    finally:
        posed.to_mesh_clear()


def weapon_surfaces(asset):
    deps = bpy.context.evaluated_depsgraph_get()
    surfaces = []
    for obj in asset.all_objects:
        evaluated = obj.evaluated_get(deps)
        mesh = evaluated.to_mesh()
        try:
            points = [evaluated.matrix_world @ v.co for v in mesh.vertices]
            if not points:
                continue
            faces = [tuple(p.vertices) for p in mesh.polygons]
            positions = np.asarray([tuple(v) for v in points])
            surfaces.append((obj.name, BVHTree.FromPolygons(points, faces),
                             positions.min(0), positions.max(0)))
        finally:
            evaluated.to_mesh_clear()
    return surfaces


def signed_distances(points, surfaces, margin=.012):
    """Mismas categorías de profundidad de AAP-C, sobre superficies evaluadas."""
    result = {}
    for name, bvh, low, high in surfaces:
        nearby = points[((points >= low-margin) & (points <= high+margin)).all(axis=1)]
        values = []
        for point in nearby:
            p = Vector(point)
            hit, normal, _, distance = bvh.find_nearest(p)
            if hit is not None and distance:
                values.append((hit-p).dot(normal))
        result[name] = np.asarray(values)
    return result


def hand_copy(group, code, side, data):
    source = bpy.data.objects["Malla | Candidata | neutral"]
    source_rig = bpy.data.objects["Rig | Candidata | neutral"]
    obj, rig = source.copy(), source_rig.copy()
    obj.data, rig.data = source.data.copy(), source_rig.data.copy()
    obj.name, rig.name = f"Malla | {code} {side}", f"Rig | {code} {side}"
    for item in (obj, rig):
        group.objects.link(item)
        item.parent = None
        item.matrix_world = Matrix.Identity(4)
        item.hide_set(False)
        item.hide_render = False
        item.animation_data_clear()
    rig.show_in_front = True
    for modifier in obj.modifiers:
        if modifier.type == "ARMATURE":
            modifier.object = rig
    origin, forward, dorsal, scale, bends = data
    for bone in rig.pose.bones:
        bone.rotation_mode = "XYZ"
        bone.rotation_euler = (0., 0., 0.)
        if "." not in bone.name:
            continue
        finger, level = bone.name.split(".")
        joint = int(level)
        if finger == "thumb":
            bone.rotation_euler.x = -[.29,.34,.22][joint]
            if joint == 0:
                bone.rotation_euler.z = -.27
        else:
            index = ("index","middle","ring","little").index(finger)
            bone.rotation_euler.x = -bends[index] * [.88,1.22,.62][joint]
    bpy.context.view_layer.update()

    # The forearm grows into the cropped lower part of the FPS frame.
    # This edit affects a visual shape key of this copy, away from the wrist.
    obj.shape_key_add(name="Base AV-A")
    profile = obj.shape_key_add(name="Continuidad de antebrazo AV-C")
    for vertex, point in zip(obj.data.vertices, profile.data):
        t = min(1., max(0., (-vertex.co.y-.44)/.54))
        point.co.y -= .35*t*t
    profile.value = 1.
    bpy.context.view_layer.update()
    points = posed_points(obj)
    y = Vector(forward).normalized()
    z = (Vector(dorsal) - y * y.dot(Vector(dorsal))).normalized()
    x = y.cross(z).normalized()
    mirror = side == "Apoyo"
    if mirror:
        x.negate()
    basis = Matrix((x,y,z)).transposed() * scale
    world = basis.to_4x4()
    world.translation = Vector(origin)

    anchor = bpy.data.objects.new(f"Anclaje | {code} {side}", None)
    group.objects.link(anchor)
    anchor.empty_display_size = .045
    anchor.matrix_world = world
    obj.parent = rig.parent = anchor
    bpy.context.view_layer.update()
    np.testing.assert_allclose(posed_points(obj, world=True), points @ np.asarray(basis).T + world.translation, atol=1e-5)
    return obj


def camera(group, name, position, focus, scale):
    data = bpy.data.cameras.new(name)
    data.type = "ORTHO"
    data.ortho_scale = scale
    item = bpy.data.objects.new(name, data)
    group.objects.link(item)
    item.location = position
    item.rotation_euler = (Vector(focus)-item.location).to_track_quat("-Z","Y").to_euler()
    return item


def summarize(obj, surfaces):
    points = posed_points(obj, world=True)
    report = {}
    for name, values in signed_distances(points, surfaces).items():
        if not values.size:
            continue
        inside = int((values > .002).sum())
        contact = int((abs(values) <= .002).sum())
        if inside or contact:
            report[name] = {
                "contactos_hasta_0_002": contact,
                "interiores_mas_0_002": inside,
                "profundos_mas_0_01": int((values>.01).sum()),
                "máximo": round(max(0.,float(values.max())), 6),
            }
    return report


def catalog():
    rows = []
    for name, label in (("fps","Primera persona"), ("ads","ADS"), ("lateral","Lateral"),
                        ("inferior","Inferior oblicua")):
        imgs = "".join(f'<td><a href="avc-{code}-{name}.png"><img src="avc-{code}-{name}.png" '
                       f'alt="{code} · {label}"></a></td>' for code in PROPOSALS)
        rows.append(f"<tr><th>{label}</th>{imgs}</tr>")
    return ('<section id="av-c"><h2>AV-C · Composición anatómica</h2>'
            '<p>Dos poses estáticas sobre el mismo Umbral, iluminación y cámaras.</p>'
            '<table><tr><th>Vista</th><th>A · Envolvente</th><th>B · Apoyo bajo</th></tr>'
            + "".join(rows) + '</table>'
            '<p><a href="anatomia-original.png">Anatomía original</a> · '
            '<a href="anatomia-candidata.png">Candidata AV-A</a> · '
            '<a href="munecas-original.png">Muñecas originales</a> · '
            '<a href="munecas-candidata.png">Muñecas candidatas</a> · '
            '<a href="avc-inspeccion.json">Informe geométrico</a></p></section>')


def main():
    index = OUT/"index.html"
    if not index.exists():
        raise ValueError("Usar el directorio del catálogo AV-A/B")
    digest = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
    scene = bpy.context.scene
    pistol = bpy.data.collections["02 | Pistola candidata - Umbral"]
    meshes = weapon_surfaces(pistol)
    assert len(meshes) == 20
    groups = {}
    report = {}
    for code, (name, data) in PROPOSALS.items():
        group = collection(scene, f"AV-C {code} | {name}")
        groups[code] = group
        report[code] = {}
        for side, params in zip(HAND, data):
            obj = hand_copy(group, code, side, params)
            report[code][side] = summarize(obj, meshes)
        group.hide_viewport = group.hide_render = True

    cameras = collection(scene, "AV-C | Cámaras comparables")
    fps = bpy.data.objects["FPS | reposo"].copy()
    fps.name = "AV-C | Primera persona"
    cameras.objects.link(fps)
    fps.location.y += .19
    ads = bpy.data.objects["AV-A.7 | ADS de revisión"].copy()
    ads.name = "AV-C | ADS"
    cameras.objects.link(ads)
    ads.location.y += .19
    views = {"fps": fps, "ads": ads,
             "lateral": camera(cameras, "AV-C | Lateral", (2.8,1.24,.19), (0,1.56,-.26), 1.85),
             "inferior": camera(cameras, "AV-C | Inferior oblicua", (1.28,.67,-1.96), (0,1.45,-.22), 1.7)}

    def show(code):
        for name, group in groups.items():
            group.hide_viewport = group.hide_render = name != code
        bpy.context.view_layer.update()

    show("A")
    scene.camera = fps
    scene.render.filepath = "//"
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"umbral-anatomical-composition.blend"))
    (OUT/"avc-inspeccion.json").write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
    if "--solo-escena" in sys.argv:
        return
    for code in groups:
        show(code)
        for name, view in views.items():
            scene.camera = view
            scene.render.filepath = str(OUT/f"avc-{code}-{name}.png")
            bpy.ops.render.render(write_still=True)
    page = re.sub(r'<section id="av-c">.*?</section>', "", index.read_text(encoding="utf-8"), flags=re.S)
    index.write_text(page.removesuffix("</html>")+catalog()+"</html>", encoding="utf-8")
    assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == digest


if __name__ == "__main__":
    main()

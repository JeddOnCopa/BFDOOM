"""Estudio artístico AV-A. Todos los volúmenes son decorado virtual exterior."""
import html
import json
from pathlib import Path
import sys

import bpy
import bmesh
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
SOURCE = ROOT / "assets/source/viewmodels/pistol-anatomical-studio.blend"
OUT.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
scene = bpy.context.scene


def collection(name):
    group = bpy.data.collections.new(name)
    scene.collection.children.link(group)
    return group


def material(name, color, metal, roughness, noise_scale):
    item = bpy.data.materials.new(name)
    item.diffuse_color = (*color, 1)
    item.use_nodes = True
    nodes, links = item.node_tree.nodes, item.node_tree.links
    shader = nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = (*color, 1)
    shader.inputs["Metallic"].default_value = metal
    texture = nodes.new("ShaderNodeTexNoise")
    texture.inputs["Scale"].default_value = noise_scale
    texture.inputs["Detail"].default_value = 2
    ramp = nodes.new("ShaderNodeMapRange")
    ramp.inputs["To Min"].default_value = roughness - .045
    ramp.inputs["To Max"].default_value = roughness + .045
    links.new(texture.outputs["Fac"], ramp.inputs["Value"])
    links.new(ramp.outputs["Result"], shader.inputs["Roughness"])
    return item


provisional = bpy.data.collections["01 | Pistola original"]
provisional.name = "01 | Pistola provisional"
candidate = collection("02 | Pistola candidata - Umbral")
original = collection("06 | Anatomía original aislada")
review = collection("07 | Anatomía candidata aislada")
materials = collection("08 | Muestras de materiales")
cameras = collection("09 | Cámaras AV-A")
dark = material("AV-A | Grafito pavonado", (.045, .062, .070), .62, .36, 43)
satin = material("AV-A | Acero satinado", (.16, .23, .24), .75, .32, 36)
matte = material("AV-A | Negro mate", (.022, .029, .032), .2, .55, 45)
polymer = material("AV-A | Polímero óxido", (.29, .108, .055), .05, .53, 60)
accent = material("AV-A | Esmalte mineral", (.21, .48, .43), .25, .4, 52)


def profile(name, yz, half, surface, bevel, offset=0., group=candidate):
    """Cáscara exterior decorativa extruida en el eje transversal."""
    vertices = [(offset + side * half, y, z) for side in (-1, 1) for y, z in yz]
    n = len(yz)
    faces = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))]
    faces.extend((i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.update()
    editable = bmesh.new()
    editable.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(editable, faces=list(editable.faces))
    editable.to_mesh(mesh)
    editable.free()
    obj = bpy.data.objects.new(name, mesh)
    group.objects.link(obj)
    mesh.materials.append(surface)
    modifier = obj.modifiers.new("Bisel selectivo", "BEVEL")
    modifier.width = bevel
    modifier.segments = 2
    modifier.harden_normals = True
    obj.modifiers.new("Normales ponderadas", "WEIGHTED_NORMAL")
    return obj


profile("Umbral | cuerpo superior", [(1.12,-.107),(1.12,-.046),(1.20,-.009),
        (2.15,-.009),(2.29,-.043),(2.29,-.096),(2.19,-.124),(1.40,-.137)], .111, dark, .015)
profile("Umbral | cubierta satinada", [(1.22,-.021),(1.32,.011),(2.14,.011),
        (2.24,-.014),(2.11,-.031),(1.38,-.035)], .096, satin, .009)
profile("Umbral | armazón", [(1.14,-.111),(2.14,-.111),(2.21,-.134),(2.10,-.174),
        (1.55,-.172),(1.47,-.214),(1.26,-.223),(1.16,-.187)], .121, matte, .018)
profile("Umbral | empuñadura esculpida", [(1.18,-.157),(1.49,-.178),(1.49,-.238),
        (1.42,-.284),(1.39,-.405),(1.32,-.455),(1.18,-.438),(1.115,-.381),
        (1.12,-.275)], .093, polymer, .038)
profile("Umbral | talón facetado", [(1.12,-.378),(1.19,-.427),(1.32,-.445),(1.38,-.417),
        (1.36,-.461),(1.28,-.477),(1.15,-.459)], .09, matte, .010)
def lower_frame():
    # El vano es parte de la silueta exterior de la escultura.
    outer = [(1.44,-.177),(1.79,-.174),(1.84,-.217),(1.76,-.311),(1.55,-.321),(1.46,-.267)]
    inner = [(1.49,-.197),(1.76,-.196),(1.775,-.220),(1.73,-.278),(1.57,-.288),(1.51,-.255)]
    vertices = [(x,y,z) for x in (-.061,.061) for outline in (outer, inner) for y,z in outline]
    faces = []
    for index in range(6):
        nxt = (index+1)%6
        faces.extend([(index,nxt,nxt+6,index+6), (index+12,index+18,nxt+18,nxt+12),
                      (index,index+12,nxt+12,nxt), (index+6,nxt+6,nxt+18,index+18)])
    mesh = bpy.data.meshes.new("Umbral | marco inferior abierto")
    mesh.from_pydata(vertices, [], faces)
    editable = bmesh.new()
    editable.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(editable, faces=list(editable.faces))
    editable.to_mesh(mesh)
    editable.free()
    obj = bpy.data.objects.new(mesh.name, mesh)
    candidate.objects.link(obj)
    mesh.materials.append(matte)
    bevel = obj.modifiers.new("Bisel selectivo", "BEVEL")
    bevel.width, bevel.segments = .008, 2
    obj.modifiers.new("Normales ponderadas", "WEIGHTED_NORMAL")


lower_frame()
for side in (-1, 1):
    profile(f"Umbral | placa lateral {side}", [(1.46,-.048),(1.88,-.046),(1.98,-.067),
            (1.92,-.100),(1.53,-.102),(1.45,-.084)], .005, satin, .005, side*.112)
    profile(f"Umbral | inserto mineral {side}", [(1.84,-.061),(1.94,-.061),(1.96,-.072),
            (1.92,-.086),(1.84,-.086)], .002, accent, .002, side*.119)
    for notch in range(4):
        y = 1.22 + notch*.049
        profile(f"Umbral | relieve {side} {notch}", [(y,-.05),(y+.022,-.054),
                (y+.006,-.102),(y-.014,-.098)], .005, matte, .003, side*.113)
for i, surface in enumerate((dark, satin, matte, polymer, accent)):
    y = 1.31 + .16*i
    profile(f"Muestra | {surface.name}", [(y,-.06),(y+.11,-.06),(y+.12,-.11),
            (y+.01,-.11)], .055, surface, .012, group=materials)

source = bpy.data.objects["Founder hand | editable cage"]
source_rig = bpy.data.objects["Founder rig"]


def anatomy(group, label, refined):
    for flex in (False, True):
        suffix = f"{label} | {'flexión' if flex else 'neutral'}"
        rig, obj = source_rig.copy(), source.copy()
        rig.data, obj.data = source_rig.data.copy(), source.data.copy()
        rig.name, obj.name = f"Rig | {suffix}", f"Malla | {suffix}"
        for block in (rig, obj):
            group.objects.link(block)
            block.parent = None
            block.animation_data_clear()
            block.rotation_euler = (1.57079632679, 0, 0)
            block.location = (.40 if flex else -.40, 0, 0)
            block.hide_set(False)
            block.hide_render = False
        rig.show_in_front = True
        for modifier in obj.modifiers:
            if modifier.type == "ARMATURE":
                modifier.object = rig
                modifier.show_render = modifier.show_viewport = True
        for index, bone in enumerate(rig.pose.bones):
            bone.rotation_mode = "XYZ"
            bone.rotation_euler = (0, 0, 0)
            if flex and index >= 3:
                index -= 3
                bend = ([.48,.54,.22] if refined else [.64,.76,.41])[index % 3]
                bone.rotation_euler.x = -bend * (.48 if index < 3 else 1)
        if refined:
            # Volumen gradual, con la palma y los dedos fuera de la zona editada.
            for vertex in obj.data.vertices:
                t = min(1., max(0., (-vertex.co.y - .11) / .70))
                envelope = t*t*(3.-2.*t)
                vertex.co.x *= 1 + .24*envelope
                vertex.co.z *= 1 + .32*envelope


anatomy(original, "Original", False)
anatomy(review, "Candidata", True)
for name in ("02 | Referencia AW-GPU-BUG-005", "03 | Pose candidata editable", "00 | Original conservado"):
    group = bpy.data.collections.get(name)
    if group:
        group.hide_viewport = group.hide_render = True


def camera(name, position, focus, size):
    data = bpy.data.cameras.new(name)
    data.type, data.ortho_scale = "ORTHO", size
    obj = bpy.data.objects.new(name, data)
    cameras.objects.link(obj)
    obj.location = position
    obj.rotation_euler = (Vector(focus) - obj.location).to_track_quat("-Z", "Y").to_euler()
    return obj


weapon_focus = (0, 1.71, -.21)
views = {
    "general": camera("AV-A | general", (2.6, .28, 1.2), weapon_focus, 1.65),
    "lateral": camera("AV-A | lateral", (3, 1.71, -.17), weapon_focus, 1.57),
    "superior": camera("AV-A | superior", (.035, 1.71, 3), weapon_focus, 1.63),
    "fps": bpy.data.objects["FPS | reposo"],
    "detalle": camera("AV-A | acabados", (1.5, 1.2, .7), (.02, 1.60, -.10), .89),
    "anatomia": camera("AV-A | neutral y flexión", (0, -3.0, .46), (0, 0, .04), 3.95),
    "munecas": camera("AV-A | muñecas y antebrazos", (1.55, -2.3, -.95), (0, 0, -.46), 1.75),
    "materiales": camera("AV-A | materiales", (1.2, 1.1, .9), (0, 1.68, -.08), 1.04),
}
lights = collection("10 | Iluminación neutra AV-A")
old_lights = bpy.data.collections.get("05 | Luz neutra")
if old_lights:
    old_lights.hide_viewport = old_lights.hide_render = True
for name, location, energy, size, target in [
    ("Principal", (2,-.1,3.3), 145, 3., (0,1.,0)),
    ("Relleno", (-2,1.6,2), 110, 2.7, (0,1.,0)),
    ("Relleno anatómico", (0,-2.1,.7), 85, 2.5, (0,0,.1)),
    ("Contorno", (.7,3.7,1.45), 85, 2., (0,1.3,0)),
]:
    data = bpy.data.lights.new(f"AV-A | {name}", "AREA")
    data.energy, data.size = energy, size
    obj = bpy.data.objects.new(data.name, data)
    lights.objects.link(obj)
    obj.location = location
    obj.rotation_euler = (Vector(target) - obj.location).to_track_quat("-Z", "Y").to_euler()

scene.render.resolution_x, scene.render.resolution_y = 960, 540
scene.render.resolution_percentage = 100
scene.view_settings.view_transform = "AgX"
scene.render.image_settings.file_format = "PNG"
if hasattr(scene.eevee, "taa_render_samples"):
    scene.eevee.taa_render_samples = 24
bpy.context.preferences.filepaths.save_version = 0
groups = (provisional, candidate, original, review, materials)


def show(group, view):
    for item in groups:
        item.hide_viewport = item.hide_render = item != group
    scene.camera = views[view]
    bpy.context.view_layer.update()


def inventory(group):
    evaluated = bpy.context.evaluated_depsgraph_get()
    total = {"vértices": 0, "triángulos": 0, "materiales": 0}
    used = set()
    for obj in group.objects:
        if obj.type != "MESH":
            continue
        posed = obj.evaluated_get(evaluated)
        mesh = posed.to_mesh()
        try:
            mesh.calc_loop_triangles()
            total["vértices"] += len(mesh.vertices)
            total["triángulos"] += len(mesh.loop_triangles)
            used.update(material.name for material in mesh.materials if material)
        finally:
            posed.to_mesh_clear()
    total["materiales"] = len(used)
    return total


report = {}
for label, group in (("provisional", provisional), ("umbral", candidate),
                     ("anatomía original", original), ("anatomía candidata", review)):
    show(group, "general")
    report[label] = inventory(group)
pistol = report["umbral"]
pistol["estimación bytes geometría, antes de costuras"] = pistol["vértices"]*32 + pistol["triángulos"]*6
report["texturas"] = {"umbral actuales": "procedurales",
                      "propuesta futura": "atlas 512 × 512, RGBA8, 1.048.576 bytes sin mip",
                      "anatomía histórica": "piel 512 × 512"}

comparisons = [
    ("general", "Perspectiva general"), ("lateral", "Lateral"), ("superior", "Superior"),
    ("fps", "Primera persona · arma aislada"),
]
shots = [(f"{label}-{view}", group, view)
         for view, _ in comparisons for label, group in (("antes", provisional), ("umbral", candidate))]
shots.extend([
    ("umbral-detalle", candidate, "detalle"), ("materiales", materials, "materiales"),
    ("anatomia-original", original, "anatomia"), ("anatomia-candidata", review, "anatomia"),
    ("munecas-original", original, "munecas"), ("munecas-candidata", review, "munecas"),
])
show(candidate, "general")
scene.render.filepath = "//"
bpy.ops.wm.save_as_mainfile(filepath=str(OUT / "arsenal-art-foundation.blend"))
(OUT / "inventario.json").write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
for filename, group, view in shots:
    show(group, view)
    scene.render.filepath = str(OUT / f"{filename}.png")
    bpy.ops.render.render(write_still=True)


def thumbnail(name):
    return f'<a href="{name}.png"><img src="{name}.png" alt="{html.escape(name)}"></a>'


rows = [(title, f"antes-{view}", f"umbral-{view}") for view, title in comparisons]
rows.extend([
    ("Acabados y muestras", "umbral-detalle", "materiales"),
    ("Anatomía · neutral y flexión", "anatomia-original", "anatomia-candidata"),
    ("Muñecas y antebrazos", "munecas-original", "munecas-candidata"),
])
content = "".join(f"<tr><th>{title}</th><td>{thumbnail(a)}</td><td>{thumbnail(b)}</td></tr>"
                  for title, a, b in rows)
(OUT / "index.html").write_text(
    "<!doctype html><html lang='es'><meta charset='utf-8'><title>AV-A · Revisión artística</title>"
    "<style>body{background:#131b22;color:#eee;font:16px system-ui;margin:2rem}"
    "a{color:#a7ccea}table{width:100%;border-collapse:collapse}td,th{padding:8px;border:1px solid #566}"
    "td{width:43%}img{width:100%;display:block}</style>"
    "<h1>AV-A · Umbral y revisión anatómica</h1>"
    "<p>Estudio Blender de recursos ficticios. La anatomía se revisa aparte del arma.</p>"
    f"<table><tr><th>Vista</th><th>Referencia / detalle</th><th>Candidata / muestras</th></tr>{content}</table>"
    "<p><a href='inventario.json'>Inventario técnico</a></p></html>",
    encoding="utf-8",
)

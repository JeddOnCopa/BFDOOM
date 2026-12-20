"""Añade las dos miras decorativas de Umbral y actualiza la galería AV-A."""
import hashlib
import json
from pathlib import Path
import re
import sys

import bmesh
import bpy

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
SOURCE = ROOT / "assets/source/viewmodels/arsenal-art-foundation.blend"
DESTINATION = OUT / "umbral-iron-sights.blend"
VIEWS = (
    ("general", "Perspectiva general", "AV-A | general"),
    ("lateral", "Lateral", "AV-A | lateral"),
    ("fps", "Primera persona", "FPS | reposo"),
    ("ads", "ADS", "AV-A.7 | ADS de revisión"),
)


def marker(group, name, shape, near, far, finish, enamel_face=None):
    """Extrusión facetada en el espacio virtual de Blender."""
    points = [(x, y, z) for y in (near, far) for x, z in shape]
    n = len(shape)
    faces = [tuple(range(n)), tuple(range(2*n-1, n-1, -1))]
    faces.extend((i, i+n, (i+1)%n+n, (i+1)%n) for i in range(n))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(points, [], faces)
    mesh.materials.append(bpy.data.materials[finish])
    if enamel_face is not None:
        mesh.materials.append(bpy.data.materials["AV-A | Esmalte mineral"])
        mesh.polygons[2 + enamel_face].material_index = 1
    editable = bmesh.new()
    editable.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(editable, faces=list(editable.faces))
    editable.to_mesh(mesh)
    editable.free()
    obj = bpy.data.objects.new(name, mesh)
    group.objects.link(obj)
    bevel = obj.modifiers.new("Bisel de silueta", "BEVEL")
    bevel.width, bevel.segments = .0025, 1
    if enamel_face is not None:
        bevel.affect = "EDGES"
    obj.modifiers.new("Normales ponderadas", "WEIGHTED_NORMAL")
    return obj


def budget(objects):
    deps = bpy.context.evaluated_depsgraph_get()
    vertices = triangles = 0
    for obj in objects:
        evaluated = obj.evaluated_get(deps)
        mesh = evaluated.to_mesh()
        try:
            mesh.calc_loop_triangles()
            vertices += len(mesh.vertices)
            triangles += len(mesh.loop_triangles)
        finally:
            evaluated.to_mesh_clear()
    return {"vértices": vertices, "triángulos": triangles}


def update_catalogue(path, delta):
    page = path.read_text(encoding="utf-8")
    cells = "".join(
        f'<td><a href="mira-{key}.png"><img src="mira-{key}.png" alt="{title}"></a>'
        f"<br>{title}</td>" for key, title, _ in VIEWS
    )
    section = (
        '<section id="av-a-7"><h2>AV-A.7 · Mira de hierro</h2>'
        '<p>Comparación sobre Umbral. El encuadre ADS usa una cámara artística independiente.</p>'
        f"<table><tr>{cells}</tr></table>"
        f"<p>Incremento evaluado: {delta['vértices']} vértices y {delta['triángulos']} triángulos. "
        '<a href="inventario-mira.json">Inventario de la mira</a></p></section>'
    )
    page = re.sub(r'<section id="av-a-7">.*?</section>', "", page, flags=re.S)
    path.write_text(page.removesuffix("</html>") + section + "</html>", encoding="utf-8")


def main():
    if not (OUT / "index.html").exists():
        raise ValueError("Usar el directorio del catálogo AV-A")
    checksum = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
    scene = bpy.context.scene
    approved = bpy.data.collections["02 | Pistola candidata - Umbral"]
    baseline = budget(approved.objects)
    details = bpy.data.collections.new("02A | Mira decorativa de Umbral")
    approved.children.link(details)

    marker(details, "Umbral | mira trasera", [
        (-.066,.009), (.066,.009), (.063,.043), (.049,.064),
        (.027,.064), (.017,.030), (-.017,.030), (-.027,.064),
        (-.049,.064), (-.063,.043),
    ], 1.345, 1.403, "AV-A | Grafito pavonado")
    marker(details, "Umbral | mira delantera", [
        (-.028,.009), (.028,.009), (.022,.023), (.011,.044),
        (-.011,.044), (-.022,.023),
    ], 2.035, 2.084, "AV-A | Acero satinado", enamel_face=3)

    reference = bpy.data.objects["FPS | ADS"]
    ads = reference.copy()
    ads.data = reference.data.copy()
    ads.name = "AV-A.7 | ADS de revisión"
    bpy.data.collections["09 | Cámaras AV-A"].objects.link(ads)
    ads.location.z += .037
    bpy.context.view_layer.update()

    delta = budget(details.objects)
    assert len(details.objects) == 2
    assert budget(approved.objects) == baseline
    assert delta["triángulos"] <= 300
    total = {key: baseline[key] + delta[key] for key in delta}
    result = {"Umbral base": baseline, "miras nuevas": delta, "Umbral con miras": total}
    (OUT / "inventario-mira.json").write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")

    bpy.context.preferences.filepaths.save_version = 0
    scene.render.filepath = "//"
    scene.camera = bpy.data.objects[VIEWS[0][2]]
    bpy.ops.wm.save_as_mainfile(filepath=str(DESTINATION))
    for key, _, camera in VIEWS:
        scene.camera = bpy.data.objects[camera]
        scene.render.filepath = str(OUT / f"mira-{key}.png")
        bpy.ops.render.render(write_still=True)
    update_catalogue(OUT / "index.html", delta)
    assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == checksum


if __name__ == "__main__":
    main()

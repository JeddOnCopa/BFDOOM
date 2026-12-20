"""Renderiza y mide AAP-C.1 desde una copia del estudio anatómico."""
import hashlib
import html
import json
from pathlib import Path
import sys

import bpy
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
SOURCE = ROOT / "assets/source/viewmodels/pistol-anatomical-studio.blend"
DESTINATION = OUT / "pistol-proportion-experiment.blend"
VARIANTS = (
    ("A", "Original", 1.00, 1.00),
    ("B", "Extended", 1.20, 1.00),
    ("C", "Extended Wide", 1.30, 1.10),
)
VIEWS = (
    ("fps", "Primera persona", "FPS | reposo"),
    ("ads", "ADS", "FPS | ADS"),
    ("lateral", "Lateral", "Inspección | lateral"),
    ("superior", "Superior", "Inspección | superior"),
)
GRIP_PARTS = {"Pistola pieza 03", "Pistola pieza 04"}
REFERENCE_NAME = "01 | Pistola original"
CONTACT = .002
DEEP = .010


def variant_copy(scene, original, code, label, length, width):
    collection = bpy.data.collections.new(f"01{code} | {label}")
    scene.collection.children.link(collection)
    collection["Longitud visual"] = length
    collection["Anchura visual"] = width
    pieces = {}
    grip_top = max(v.co.z for obj in original.objects if obj.name in GRIP_PARTS for v in obj.data.vertices)
    for source in original.objects:
        copy = source.copy()
        collection.objects.link(copy)
        copy.name = f"{code} | {source.name}"
        if source.name in GRIP_PARTS:
            copy.data = source.data.copy()
            for vertex in copy.data.vertices:
                vertex.co.x *= width
                vertex.co.z = grip_top + (vertex.co.z - grip_top) * length
            copy.data.update()
        pieces[source.name] = copy
    return collection, pieces


def geometry(obj, evaluated=False):
    if not evaluated:
        return np.asarray([tuple(obj.matrix_world @ vertex.co) for vertex in obj.data.vertices])
    deps = bpy.context.evaluated_depsgraph_get()
    obj = obj.evaluated_get(deps)
    mesh = obj.to_mesh()
    try:
        return np.asarray([tuple(obj.matrix_world @ vertex.co) for vertex in mesh.vertices])
    finally:
        obj.to_mesh_clear()


def interior_depths(hand, solid):
    points = geometry(solid)
    faces = np.asarray([list(face.vertices)[:3] for face in solid.data.polygons])
    origin, a, b = (points[faces[:, i]] for i in range(3))
    normals = np.cross(a - origin, b - origin)
    normals /= np.linalg.norm(normals, axis=1)[:, None]
    normals *= np.where(np.sum(normals * (points.mean(axis=0) - origin), axis=1) > 0, -1, 1)[:, None]
    return (np.sum(origin * normals, axis=1) - hand @ normals.T).min(axis=1)


def measure(hands, pieces):
    scores = {}
    for label, hand in hands.items():
        scores[label] = {}
        for name, piece in sorted(pieces.items()):
            d = interior_depths(hand, piece)
            scores[label][name] = {
                "contactos": int((abs(d) <= CONTACT).sum()),
                "interiores": int((d > CONTACT).sum()),
                "profundos": int((d > DEEP).sum()),
                "máximo": round(max(0., float(d.max())), 6),
            }
    return scores


def validate_geometry(original, pieces, length, width):
    def bounds(objects):
        vertices = np.concatenate([geometry(obj) for obj in objects])
        return vertices.max(axis=0) - vertices.min(axis=0)
    base = bounds([original[n] for n in GRIP_PARTS])
    changed = bounds([pieces[n] for n in GRIP_PARTS])
    np.testing.assert_allclose(changed / base, [width, 1., length], atol=2e-6)
    for name in original.keys() - GRIP_PARTS:
        np.testing.assert_array_equal(geometry(original[name]), geometry(pieces[name]))
        assert pieces[name].data == original[name].data
    return {"longitud": round(float(changed[2] / base[2]), 6),
            "anchura": round(float(changed[0] / base[0]), 6)}


def catalogue(results):
    rows = []
    for view, title, _ in VIEWS:
        images = "".join(
            f'<td><a href="{code}-{view}.png"><img src="{code}-{view}.png" '
            f'alt="{html.escape(label)} · {html.escape(title)}"></a></td>'
            for code, label, *_ in VARIANTS
        )
        rows.append(f"<tr><th scope='row'>{title}</th>{images}</tr>")
    summary = []
    for code, label, *_ in VARIANTS:
        scores = results[code]["penetraciones"]
        for hand, parts in scores.items():
            maximum = max(part["máximo"] for part in parts.values())
            count = sum(part["profundos"] for part in parts.values())
            summary.append(f"<tr><td>{code} · {label}</td><td>{hand}</td><td>{maximum:.6f}</td><td>{count}</td></tr>")
    return ("<!doctype html><html lang='es'><meta charset='utf-8'><title>AAP-C.1 · Proporciones</title>"
            "<style>body{background:#101820;color:#ebedf1;font:16px system-ui;margin:2rem}"
            "a{color:#a5c8ee}table{border-collapse:collapse;width:100%;margin:1.5rem 0}"
            "th,td{padding:.65rem;border:1px solid #47535c;vertical-align:middle}"
            ".vistas td{width:30%}img{width:100%;display:block}</style>"
            "<h1>AAP-C.1 · Proporciones del mango</h1>"
            "<p>Comparación controlada a 960 × 540. Abre una imagen para verla a tamaño completo.</p>"
            "<table class='vistas'><thead><tr><th>Vista</th><th>A · Original<br>100 % × 100 %</th>"
            "<th>B · Extended<br>120 % × 100 %</th><th>C · Extended Wide<br>130 % × 110 %</th>"
            f"</tr></thead><tbody>{''.join(rows)}</tbody></table>"
            "<h2>Penetración geométrica</h2><p>Profundidad en unidades virtuales. "
            "Los vértices se cuentan por pieza. El umbral profundo es 0,010.</p>"
            "<table><thead><tr><th>Variante</th><th>Mano</th><th>Máximo</th><th>Vértices profundos</th></tr>"
            f"</thead><tbody>{''.join(summary)}</tbody></table>"
            "<p><a href='mediciones.json'>Mediciones por pieza</a></p></html>")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    checksum = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
    scene = bpy.context.scene
    original = bpy.data.collections[REFERENCE_NAME]
    original_objects = {obj.name: obj for obj in original.objects}
    hands = {label: geometry(bpy.data.objects[f"Malla | {label}"], evaluated=True)
             for label in ("Dominante", "Apoyo")}
    assert all(len(points) == 2094 for points in hands.values())
    results = {
        "A": {"dimensiones": {"longitud": 1., "anchura": 1.},
              "penetraciones": measure(hands, original_objects)}
    }
    original["Longitud visual"] = original["Anchura visual"] = 1.
    groups = {"A": original}
    for code, label, length, width in VARIANTS[1:]:
        collection, objects = variant_copy(scene, original, code, label, length, width)
        bpy.context.view_layer.update()
        groups[code] = collection
        results[code] = {"dimensiones": validate_geometry(original_objects, objects, length, width),
                         "penetraciones": measure(hands, objects)}
    original.name = "01A | Original"

    def show(code):
        for key, group in groups.items():
            group.hide_viewport = group.hide_render = key != code

    show("A")
    scene.camera = bpy.data.objects[VIEWS[0][2]]
    scene.render.filepath = "//"
    bpy.context.preferences.filepaths.save_version = 0
    if "--solo-escena" not in sys.argv:
        for code, *_ in VARIANTS:
            show(code)
            for view, _, camera in VIEWS:
                scene.camera = bpy.data.objects[camera]
                scene.render.filepath = str(OUT / f"{code}-{view}.png")
                bpy.ops.render.render(write_still=True)
        (OUT / "index.html").write_text(catalogue(results), encoding="utf-8")
    show("A")
    scene.camera = bpy.data.objects[VIEWS[0][2]]
    scene.render.filepath = "//"
    bpy.ops.wm.save_as_mainfile(filepath=str(DESTINATION))
    (OUT / "mediciones.json").write_text(json.dumps(results, ensure_ascii=False, indent=2), encoding="utf-8")
    assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == checksum


main()

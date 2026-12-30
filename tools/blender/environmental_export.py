"""Export a bounded Blender collection to standard Z-up triangle OBJ for EA-I."""
from collections import Counter
from math import isfinite
from pathlib import Path
import re

import bpy


def export_obj(objects, path):
    evaluated = bpy.context.evaluated_depsgraph_get()
    header, faces = [], []
    materials = Counter()
    ids = set()
    vertices = corners = triangles = 0
    for obj in sorted(objects, key=lambda item: item.name):
        if not re.fullmatch(r"[A-Za-z0-9_-]+", obj.name) or obj.name in ids:
            raise ValueError(f"Identificador no válido: {obj.name}")
        ids.add(obj.name)
        placed = obj.evaluated_get(evaluated)
        matrix = placed.matrix_world
        if not all(isfinite(c) for row in matrix for c in row) or matrix.determinant() <= 0:
            raise ValueError(f"Transformación inválida: {obj.name}")
        if any(not .01 <= scale <= 100 for scale in matrix.to_scale()):
            raise ValueError(f"Escala incompatible: {obj.name}")
        mesh = placed.to_mesh()
        try:
            mesh.calc_loop_triangles()
            if not mesh.loop_triangles or not mesh.materials:
                raise ValueError(f"Geometría o material ausente: {obj.name}")
            uv = mesh.uv_layers.active
            if uv is None:
                raise ValueError(f"UV ausentes: {obj.name}")
            points = [matrix @ vertex.co for vertex in mesh.vertices]
            if any(not isfinite(c) or abs(c) > 4096 for point in points for c in point):
                raise ValueError(f"Coordenada fuera de límites: {obj.name}")
            header.extend("v {:.7f} {:.7f} {:.7f}".format(*point) for point in points)
            faces.append(f"o {obj.name}")
            current = None
            for tri in mesh.loop_triangles:
                material = mesh.materials[tri.material_index]
                if material is None or "aw_surface" not in material:
                    raise ValueError(f"Material sin equivalencia GPU: {obj.name}")
                for node in material.node_tree.nodes:
                    if node.type == "TEX_IMAGE" and (
                        node.image is None or (
                            not node.image.packed_file
                            and not Path(bpy.path.abspath(node.image.filepath)).is_file()
                        )
                    ):
                        raise ValueError(f"Textura ausente en {material.name}")
                surface = material["aw_surface"]
                if surface != current:
                    faces.append(f"usemtl {surface}")
                    current = surface
                a, b, c = (points[i] for i in tri.vertices)
                normal = (b - a).cross(c - a)
                if normal.length_squared <= 1e-14:
                    raise ValueError(f"Cara degenerada: {obj.name}")
                normal.normalize()
                triangles += 1
                if triangles > 100_000:
                    raise ValueError("Se superó el límite experimental de triángulos")
                header.append("vn {:.7f} {:.7f} {:.7f}".format(*normal))
                refs = []
                for loop, index in zip(tri.loops, tri.vertices):
                    values = uv.data[loop].uv
                    if not all(isfinite(value) and abs(value) <= 4096 for value in values):
                        raise ValueError(f"UV inválida: {obj.name}")
                    header.append("vt {:.7f} {:.7f}".format(*values))
                    corners += 1
                    refs.append(f"{vertices + index + 1}/{corners}/{triangles}")
                faces.append("f " + " ".join(refs))
                materials[surface] += 1
            vertices += len(points)
        finally:
            placed.to_mesh_clear()
    payload = "\n".join(header + faces) + "\n"
    if len(payload.encode("ascii")) > 16 * 1024 * 1024:
        raise ValueError("Se superó el límite experimental del OBJ")
    path.write_bytes(payload.encode("ascii"))
    return {
        "objetos_colocados": len(ids), "mallas_compartidas": len({obj.data for obj in objects}),
        "vertices_obj": vertices, "triangulos": triangles,
        "materiales_gpu": dict(materials), "bytes_vertices_gpu": corners * 24,
    }


def export_glb(path):
    # Preserve the flat PBR fallback in GLB. Restore authoring nodes after export.
    procedural_links = []
    for material in bpy.data.materials:
        if "aw_surface" not in material:
            continue
        tree = material.node_tree
        shader = tree.nodes.get("Principled BSDF")
        for name in ("Base Color", "Normal"):
            for link in list(shader.inputs[name].links):
                procedural_links.append((tree, link.from_socket, link.to_socket))
                tree.links.remove(link)
    try:
        bpy.ops.export_scene.gltf(
            filepath=str(Path(path)), export_format="GLB", use_selection=True,
            export_apply=False, export_yup=True, export_materials="EXPORT", export_extras=True,
        )
    finally:
        for tree, source, destination in procedural_links:
            tree.links.new(source, destination)

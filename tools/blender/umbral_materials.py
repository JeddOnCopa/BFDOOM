"""AV-B: refina Umbral y hornea dos atlas comparables sin alterar la geometría."""
import hashlib
import json
from pathlib import Path
import re
import sys

import bpy
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
SOURCE = ROOT / "assets/source/viewmodels/umbral-iron-sights.blend"
CHANNELS = {"base-color": "Base Color", "roughness": "Roughness",
            "metallic": "Metallic", "normal": "Normal"}
CAMERAS = {"general": "AV-A | general", "detalle": "AV-A | acabados"}


def refine(material):
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes.get("Principled BSDF")
    coordinates = nodes.new("ShaderNodeNewGeometry")
    noise = next(node for node in nodes if node.type == "TEX_NOISE")
    links.new(coordinates.outputs["Position"], noise.inputs["Vector"])
    # Keep object position independent of the join used to make the UV atlas.
    finish = nodes.new("ShaderNodeMapRange")
    finish.label = "Variación cromática tenue"
    finish.inputs["To Min"].default_value = .94
    finish.inputs["To Max"].default_value = 1.045
    links.new(noise.outputs["Fac"], finish.inputs["Value"])
    color = nodes.new("ShaderNodeMixRGB")
    color.blend_type = "MULTIPLY"
    color.inputs[0].default_value = 1
    color.inputs[1].default_value = shader.inputs["Base Color"].default_value
    links.new(finish.outputs["Result"], color.inputs[2])
    links.new(color.outputs["Color"], shader.inputs["Base Color"])
    # The grayscale output is only a surface perturbation. Geometry remains intact.
    grain = nodes.new("ShaderNodeTexNoise")
    grain.label = "Microtextura de acabado"
    grain.inputs["Scale"].default_value = 124
    grain.inputs["Detail"].default_value = 1
    links.new(coordinates.outputs["Position"], grain.inputs["Vector"])
    bump = nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = .14 if "satinado" in material.name else .10
    bump.inputs["Distance"].default_value = .003
    links.new(grain.outputs["Fac"], bump.inputs["Height"])
    links.new(bump.outputs["Normal"], shader.inputs["Normal"])


def collection(scene, name):
    group = bpy.data.collections.new(name)
    scene.collection.children.link(group)
    return group


def atlas_mesh(scene, source):
    group = collection(scene, "AV-B | Malla de horneado y UV")
    deps = bpy.context.evaluated_depsgraph_get()
    copies = []
    for obj in source:
        mesh = bpy.data.meshes.new_from_object(obj.evaluated_get(deps),
                                             preserve_all_data_layers=True, depsgraph=deps)
        copy = bpy.data.objects.new(obj.name + " | Atlas", mesh)
        group.objects.link(copy)
        copy.matrix_world = obj.matrix_world
        copies.append(copy)
    bpy.ops.object.select_all(action="DESELECT")
    for copy in copies:
        copy.select_set(True)
    bpy.context.view_layer.objects.active = copies[0]
    bpy.ops.object.join()
    atlas = bpy.context.object
    atlas.name = "Umbral | UV de evaluación"
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=.012, correct_aspect=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    atlas.data.uv_layers.active.name = "AV-B Atlas"
    return group, atlas


def audit_uv(mesh):
    mesh.calc_loop_triangles()
    uv = mesh.uv_layers.active.data
    occupancy = np.zeros((512, 512), dtype=bool)
    triangles = []
    degenerate_3d = 0
    for face in mesh.loop_triangles:
        a, b, c = xy = np.array([tuple(uv[i].uv) for i in face.loops])
        assert np.isfinite(xy).all() and xy.min() >= -1e-6 and xy.max() <= 1 + 1e-6
        left, top = np.maximum(0, np.floor(xy.min(axis=0)*512).astype(int))
        right, bottom = np.minimum(512, np.ceil(xy.max(axis=0)*512).astype(int))
        x, y = np.meshgrid((np.arange(left, right)+.5)/512, (np.arange(top, bottom)+.5)/512)
        def edge(p, q):
            return (q[0]-p[0])*(y-p[1])-(q[1]-p[1])*(x-p[0])
        area = float((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]))
        if face.area <= 1e-12 or (abs(area) < 1e-12 and face.area < 1e-7):
            degenerate_3d += 1
            continue
        if abs(area) < 1e-12:
            raise ValueError(f"Triángulo UV degenerado {face.index}, área 3D={face.area}, área UV={area}")
        triangles.append(abs(area)*.5)
        sign = 1 if area > 0 else -1
        covered = (edge(a,b)*sign > 1e-8) & (edge(b,c)*sign > 1e-8) & (edge(c,a)*sign > 1e-8)
        region = occupancy[top:bottom, left:right]
        if (covered & region).any():
            raise ValueError("Intersección UV detectada a 512")
        region |= covered
    return {"triángulos": len(triangles) + degenerate_3d, "degenerados_3d": degenerate_3d, "área_uv": round(sum(triangles), 6),
            "cobertura_a_512": round(float(occupancy.mean()), 6),
            "solapamientos_muestreados": 0}, occupancy


def bake(scene, materials, size, key, channel):
    name = f"umbral-{size}-{key}"
    image = bpy.data.images.new(name, width=size, height=size, alpha=False)
    image.colorspace_settings.name = "sRGB" if key == "base-color" else "Non-Color"
    restore = []
    for material in materials:
        nodes, links = material.node_tree.nodes, material.node_tree.links
        output = nodes.get("Material Output")
        shader = nodes.get("Principled BSDF")
        target = nodes.new("ShaderNodeTexImage")
        target.image = image
        nodes.active = target
        emission = None
        if key != "normal":
            socket = shader.inputs[channel]
            emission = nodes.new("ShaderNodeEmission")
            if socket.is_linked:
                links.new(socket.links[0].from_socket, emission.inputs["Color"])
            else:
                value = socket.default_value
                emission.inputs["Color"].default_value = value if key == "base-color" else (value, value, value, 1.)
            links.new(emission.outputs[0], output.inputs["Surface"])
        restore.append((nodes, links, output, shader, target, emission))
    try:
        bpy.ops.object.bake(type="NORMAL" if key == "normal" else "EMIT",
                            normal_space="TANGENT", margin=size//128,
                            margin_type="EXTEND", use_clear=True)
    finally:
        for nodes, links, output, shader, target, emission in restore:
            nodes.remove(target)
            if emission:
                nodes.remove(emission)
                links.new(shader.outputs["BSDF"], output.inputs["Surface"])
    path = OUT / f"{name}.png"
    image.filepath_raw = str(path)
    image.file_format = "PNG"
    image.save()
    image.pack()
    image.filepath = "//" + path.name
    return image, path


def baked_preview(scene, atlas, images, size):
    group = collection(scene, f"AV-B | Horneado {size}")
    obj = atlas.copy()
    obj.data = atlas.data.copy()
    obj.name = f"Umbral | Atlas {size}"
    group.objects.link(obj)
    material = bpy.data.materials.new(f"AV-B | Atlas {size}")
    material.use_nodes = True
    obj.data.materials.clear()
    obj.data.materials.append(material)
    for face in obj.data.polygons:
        face.material_index = 0
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes.get("Principled BSDF")
    for key, channel in CHANNELS.items():
        texture = nodes.new("ShaderNodeTexImage")
        texture.image = images[key]
        if key == "normal":
            normal = nodes.new("ShaderNodeNormalMap")
            links.new(texture.outputs["Color"], normal.inputs["Color"])
            links.new(normal.outputs["Normal"], shader.inputs[channel])
        else:
            links.new(texture.outputs["Color"], shader.inputs[channel])
    return group


def texture_pixels(image):
    values = np.empty(len(image.pixels), dtype=np.float32)
    image.pixels.foreach_get(values)
    return values.reshape(image.size[1], image.size[0], 4)[:, :, :3]


def appendix(report):
    cells = []
    for view in CAMERAS:
        images = "".join(f'<td><a href="material-avb-{label}-{view}.png">'
                         f'<img src="material-avb-{label}-{view}.png" alt="{label} · {view}"></a></td>'
                         for label in ("procedural", "512", "1024"))
        cells.append(f"<tr><th>{view.title()}</th>{images}</tr>")
    sizes = report["bytes_png"]
    downloads = "".join(
        f"<p>{size}: " + " · ".join(
            f'<a href="umbral-{size}-{key}.png">{label}</a>' for key, label in CHANNELS.items()
        ) + "</p>" for size in (512, 1024)
    )
    return ('<section id="av-b"><h2>AV-B · Evolución de materiales</h2>'
            '<p>Mismas cámaras e iluminación. Los atlas se mantienen como candidatos de revisión.</p>'
            '<table><tr><th>Vista</th><th>Procedural</th><th>512 × 512</th><th>1024 × 1024</th></tr>'
            + "".join(cells) + "</table>"
            f"<p>PNG totales: 512 · {sum(sizes['512'].values())} bytes. "
            f"1024 · {sum(sizes['1024'].values())} bytes. "
            '<a href="inventario-materiales.json">Inventario y error por canal</a></p>'
            + downloads + "</section>")


def main():
    if not (OUT/"index.html").exists():
        raise ValueError("Usar el directorio del catálogo AV-A")
    checksum = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
    scene = bpy.context.scene
    procedural = bpy.data.collections["02 | Pistola candidata - Umbral"]
    objects = sorted(procedural.all_objects, key=lambda obj: obj.name)
    materials = sorted({slot.material for obj in objects for slot in obj.material_slots},
                       key=lambda mat: mat.name)
    assert len(materials) == 5 and len(objects) == 20
    for material in materials:
        refine(material)
    authoring_engine = scene.render.engine
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 2
    uv_group, atlas = atlas_mesh(scene, objects)
    uv, coverage = audit_uv(atlas.data)
    assert uv["triángulos"] == 2596
    # Isolate the atlas for the bake, including rays used for tangent-space normals.
    procedural.hide_render = True
    groups, all_images = {"procedural": procedural}, {}
    report = {"uv": uv, "bytes_png": {}, "error_reducción_1024_a_512": {},
              "formatos": {"base-color": "sRGB", "roughness": "lineal", "metallic": "lineal",
                           "normal": "lineal, tangente +Y"}}
    for size in (512, 1024):
        images = {}
        label = str(size)
        report["bytes_png"][label] = {}
        for key, channel in CHANNELS.items():
            image, path = bake(scene, materials, size, key, channel)
            images[key] = image
            report["bytes_png"][label][key] = path.stat().st_size
        all_images[size] = images
        group = baked_preview(scene, atlas, images, size)
        group.hide_render = group.hide_viewport = True
        groups[label] = group
    for key in CHANNELS:
        small = texture_pixels(all_images[512][key])
        large = texture_pixels(all_images[1024][key]).reshape(512, 2, 512, 2, 3).mean(axis=(1, 3))
        assert np.isfinite(small).all() and np.isfinite(large).all()
        assert float(small[coverage].std()) > .001
        diff = np.abs(small[coverage] - large[coverage])
        report["error_reducción_1024_a_512"][key] = {
            "MAE_0_a_1": round(float(diff.mean()), 6),
            "P95_0_a_1": round(float(np.quantile(diff, .95)), 6),
        }
    report["presupuesto_R_G_B_RGB_sin_mips"] = {
        str(size): size*size*8 for size in (512, 1024)
    }
    (OUT/"inventario-materiales.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    scene.render.engine = authoring_engine
    uv_group.hide_render = uv_group.hide_viewport = True
    bpy.context.preferences.filepaths.save_version = 0

    def show(label):
        for name, group in groups.items():
            group.hide_render = group.hide_viewport = name != label
        # The sight is a child of the procedural group.
        bpy.context.view_layer.update()

    for label in groups:
        show(label)
        for view, camera in CAMERAS.items():
            scene.camera = bpy.data.objects[camera]
            scene.render.filepath = str(OUT/f"material-avb-{label}-{view}.png")
            bpy.ops.render.render(write_still=True)
    show("procedural")
    scene.camera = bpy.data.objects[CAMERAS["general"]]
    scene.render.filepath = "//"
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"umbral-material-evolution.blend"))
    page = OUT/"index.html"
    content = re.sub(r'<section id="av-b">.*?</section>', "", page.read_text(encoding="utf-8"), flags=re.S)
    page.write_text(content.removesuffix("</html>") + appendix(report) + "</html>", encoding="utf-8")
    assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == checksum


if __name__ == "__main__":
    main()

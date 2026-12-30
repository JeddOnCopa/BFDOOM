"""Build Industrial Environment Study 01 and its twelve original modular families."""
import json
from pathlib import Path
import sys
from time import perf_counter

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from environmental_export import export_glb, export_obj


def material(name, color, surface, roughness, metallic=0, texture=False):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = (*color, 1)
    mat["aw_surface"] = surface
    mat.use_nodes = True
    tree = mat.node_tree
    shader = tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = (*color, 1)
    shader.inputs["Roughness"].default_value = roughness
    shader.inputs["Metallic"].default_value = metallic
    if texture:
        position = tree.nodes.new("ShaderNodeTexCoord")
        noise = tree.nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 7
        tree.links.new(position.outputs["Object"], noise.inputs["Vector"])
        ramp = tree.nodes.new("ShaderNodeValToRGB")
        for element, scale in zip(ramp.color_ramp.elements, (.66, 1.12)):
            element.color = (*(min(1, c * scale) for c in color), 1)
        tree.links.new(noise.outputs["Fac"], ramp.inputs[0])
        tree.links.new(ramp.outputs[0], shader.inputs["Base Color"])
        micro = tree.nodes.new("ShaderNodeTexNoise")
        micro.inputs["Scale"].default_value = 47
        tree.links.new(position.outputs["Object"], micro.inputs["Vector"])
        bump = tree.nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = .15
        bump.inputs["Distance"].default_value = .022
        tree.links.new(micro.outputs["Fac"], bump.inputs["Height"])
        tree.links.new(bump.outputs[0], shader.inputs["Normal"])
    return mat


class Library:
    def __init__(self):
        self.objects = []
        self.families = {}
        self.templates = {}
        self.groups = {}
        self.collection = bpy.data.collections.new("Industrial Environment Study 01")
        bpy.context.scene.collection.children.link(self.collection)

    def piece(self, family, name, position, dimensions, mat, *, rotation=(0, 0, 0), shape="box"):
        key = (shape, family == "rampas", dimensions, mat.name)
        mesh = self.templates.get(key)
        if mesh is None:
            if shape == "pipe":
                bpy.ops.mesh.primitive_cylinder_add(vertices=16, radius=dimensions[0], depth=dimensions[1])
            else:
                bpy.ops.mesh.primitive_cube_add(size=1)
            obj = bpy.context.object
            if shape == "box":
                for vert in obj.data.vertices:
                    vert.co = [value * scale for value, scale in zip(vert.co, dimensions)]
                    if family == "rampas" and vert.co.x < 0 and vert.co.z > 0:
                        vert.co.z = -dimensions[2] * .4
                if family != "rampas":
                    bevel = obj.modifiers.new("Aristas de fabricación", "BEVEL")
                    bevel.width = min(.028, min(dimensions) * .18)
                    bevel.segments = 1
                    bpy.ops.object.modifier_apply(modifier=bevel.name)
            mesh = obj.data
            mesh.name = name + "_mesh"
            if shape == "box":
                mesh.update()
                uv = mesh.uv_layers.active
                # Explicit planar coordinates avoid bevel-generated UV noise between builds.
                for face in mesh.polygons:
                    dominant = max(range(3), key=lambda axis: abs(face.normal[axis]))
                    a, b = [axis for axis in range(3) if axis != dominant]
                    for loop in face.loop_indices:
                        point = mesh.vertices[mesh.loops[loop].vertex_index].co
                        uv.data[loop].uv = (point[a], point[b])
            mesh.materials.append(mat)
            self.templates[key] = mesh
            bpy.data.objects.remove(obj, do_unlink=True)
        obj = bpy.data.objects.new(name, mesh)
        obj.location = position
        obj.rotation_euler = rotation
        obj["aw_family"] = family
        if family not in self.groups:
            group = bpy.data.collections.new(family)
            self.collection.children.link(group)
            self.groups[family] = group
        self.groups[family].objects.link(obj)
        self.objects.append(obj)
        self.families[family] = self.families.get(family, 0) + 1
        return obj


def construct():
    from math import pi

    lib = Library()
    p = lib.piece
    concrete = material("Hormigon encofrado", (.31, .32, .30), "concrete", .78, texture=True)
    floor = material("Pavimento mineral", (.21, .23, .22), "floor", .71, texture=True)
    metal = material("Chapa esmaltada petroleo", (.045, .15, .17), "panel", .46, .28)
    steel = material("Acero gris galvanizado", (.23, .27, .27), "brushed_metal", .35, .69)
    dark = material("Acero estructural", (.082, .10, .105), "steel", .51, .6)
    yellow = material("Esmalte seguridad", (.65, .31, .045), "panel", .5, .2)
    glass = material("Cristal translucido", (.52, .71, .76), "polymer", .24)
    glass.node_tree.nodes.get("Principled BSDF").inputs["Transmission Weight"].default_value = .78
    light = material("Difusor calido", (.83, .65, .44), "emissive", .42)
    shader = light.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Emission Color"].default_value = (1, .77, .49, 1)
    shader.inputs["Emission Strength"].default_value = 3.

    p("suelos", "losa_hall", (0, 1, -.22), (22, 16, .44), floor)
    p("suelos", "losa_pasillo", (-5, 12.8, -.22), (4, 7.6, .44), floor)
    p("suelos", "plataforma", (7.6, 4.8, 2.75), (6.2, 7.6, .26), steel)
    p("techos", "cubierta_hall", (0, 1, 7.15), (22.4, 16.2, .30), dark)
    p("techos", "cubierta_pasillo", (-5, 12.8, 3.6), (4.4, 7.6, .32), dark)
    p("paredes_hormigon", "muro_sur", (0, -7.15, 3.55), (22.4, .3, 7.1), concrete)
    p("paredes_hormigon", "muro_oeste", (-11.15, 1, 3.55), (.3, 16.6, 7.1), concrete)
    for x, wide in [(-9, 4), (4, 14)]:
        p("paredes_hormigon", f"muro_norte_{wide}", (x, 9.15, 3.55), (wide, .30, 7.1), concrete)
    p("vigas", "dintel_pasillo", (-5, 9.15, 5.25), (4, .31, 3.7), concrete)
    for x in (-7.15, -2.85):
        p("paredes_metalicas", f"pasillo_{abs(int(x*100))}", (x, 12.8, 1.8), (.3, 7.6, 3.6), metal)
    p("paredes_metalicas", "pasillo_fondo", (-5, 16.65, 1.8), (4.6, .3, 3.6), metal)
    p("paredes_hormigon", "muro_este_bajo", (11.15, 1, 1.75), (.3, 16.4, 3.5), concrete)
    p("paredes_hormigon", "muro_este_alto", (11.15, 1, 6.65), (.3, 16.4, .9), concrete)
    for index, y in enumerate((-5, -1, 3, 7)):
        p("ventanas", f"ventana_{index}", (11.15, y, 4.85), (.035, 3.88, 2.6), glass)
        for z in (3.55, 4.85, 6.15):
            p("ventanas", f"travesano_{index}_{int(z*100)}", (11.05, y, z), (.16, 4, .09), dark)
    for index, y in enumerate((-7, -3, 1, 5, 9)):
        p("columnas", f"pilar_este_{index}", (10.97, y, 3.55), (.48, .48, 7.1), concrete)
    for index, y in enumerate((-5.5, -.8, 3.9, 8.6)):
        p("columnas", f"pilar_oeste_{index}", (-10.68, y, 3.5), (.56, .56, 7), concrete)
        p("vigas", f"cercha_{index}", (0, y, 6.65), (21.7, .29, .44), dark)
        p("vigas", f"ala_{index}", (0, y, 6.41), (21.7, .50, .10), steel)
        p("techos", f"luminaria_{index}", (-2, y, 6.36), (3.5, .17, .07), light)
    for index, y in enumerate((2, 7.7)):
        p("columnas", f"apoyo_plataforma_{index}", (4.8, y, 1.35), (.24, .28, 2.7), dark)
    for index in range(16):
        z = (index + 1) * 2.88 / 16
        p("escaleras", f"peldano_{index}", (6.5, -3.30 + index * .28, z - .075),
          (1.7, .28, .15), steel)
    for side, x in enumerate((5.62, 7.38)):
        p("escaleras", f"zanca_{side}", (x, -1.20, 1.38), (.12, 5.42, .19), dark, rotation=(.57, 0, 0))
        p("barandillas", f"pasamanos_escalera_{side}", (x, -1.20, 2.44), (.064, 5.30, .07),
          yellow, rotation=(.57, 0, 0))
        for index in (0, 4, 8, 12, 15):
            p("barandillas", f"poste_escalera_{side}_{index}", (x, -3.30+index*.28, (index+1)*.18+.51),
              (.055, .055, 1.02), dark)
    for index in range(8):
        p("barandillas", f"poste_plataforma_{index}", (4.56, 1.04+index*1.07, 3.39), (.065,.065,1.02), dark)
    for index, z in enumerate((3.40, 3.90)):
        p("barandillas", f"carril_plataforma_{index}", (4.56, 4.80, z), (.07, 7.6, .065), yellow)
        for part, x, length in [(0, 5.04, .96), (1, 9.05, 3.34)]:
            p("barandillas", f"frente_plataforma_{index}_{part}", (x, 1.04, z), (length,.07,.065), yellow)
    p("rampas", "rampa_servicio", (-7.8, 2.6, .17), (2.8, 2.6, .34), floor)
    for index, (x,y,z) in enumerate([(-5,16.47,1.24),(9.42,8.96,4.1),(-9,8.96,1.24)]):
        p("puertas", f"puerta_{index}", (x,y,z), (1.68,.16,2.45), metal)
        for side in (-1, 1):
            p("puertas", f"jamba_{index}_{side}", (x + side*.87,y-.06,z), (.10,.18,2.51), dark)
        p("puertas", f"dintel_puerta_{index}", (x,y-.06,z+1.27), (1.84,.18,.10), dark)
        p("puertas", f"lector_{index}", (x+.58,y-.11,z-.12), (.11,.11,.25), yellow)
    for index, z in enumerate((4.72, 5.15, 5.55)):
        p("conductos", f"tuberia_principal_{index}", (-9.9, .86, z), (.105, 15.1), steel, shape="pipe", rotation=(pi/2,0,0))
        p("conductos", f"bajante_{index}", (-9.9, 8.46-index*.28, z/2+.16), (.10,z-.32), dark, shape="pipe")
        for bracket, y in enumerate((-5, -1, 3, 7)):
            p("conductos", f"abrazadera_{index}_{bracket}", (-9.9,y,z), (.132,.10), dark,
              shape="pipe", rotation=(pi/2,0,0))
    p("conductos", "bandeja_cable", (-6.7, 12.65, 3.05), (.28,7.15,.18), steel)

    for i, y in enumerate((-4, 0, 4)):
        area(f"Luz natural {i}", (12.5, y, 5.8), (-3, y-3, 1), 1400, 4.0, (.75,.87,1.0))
    for i, y in enumerate((-5.5, -.8, 3.9, 8.6)):
        area(f"Practico {i}", (-2, y, 6.27), (-2, y, 0), 490, 3.3, (1,.77,.53))
    area("Pasillo", (-5,12.4,3.4), (-5,14,0), 185, 2.0, (1,.72,.48))
    return lib


def save_library(lib, destination):
    collection = bpy.data.collections.new("Biblioteca modular EA-I")
    variants = {}
    for item in lib.objects:
        variants.setdefault(item.data, item)
    groups = {}
    for index, (mesh, original) in enumerate(variants.items()):
        family = original["aw_family"]
        if family not in groups:
            groups[family] = bpy.data.collections.new(f"EA-I {family}")
            collection.children.link(groups[family])
        module = bpy.data.objects.new(f"Modulo {original.name}", mesh)
        module.location = ((index % 6) * 24, (index // 6) * 24, 0)
        module["aw_family"] = family
        module.asset_mark()
        groups[family].objects.link(module)
    bpy.data.libraries.write(str(destination), {collection}, compress=True)
    bpy.data.collections.remove(collection)


def point_at(obj, focus):
    obj.rotation_euler = (Vector(focus) - obj.location).to_track_quat("-Z", "Y").to_euler()


def area(name, point, focus, energy, size, color):
    bpy.ops.object.light_add(type="AREA", location=point)
    obj = bpy.context.object
    obj.name = name
    obj.data.energy, obj.data.size, obj.data.color = energy, size, color
    point_at(obj, focus)


def camera(name, point, focus, lens):
    bpy.ops.object.camera_add(location=point)
    obj = bpy.context.object
    obj.name = name
    obj.data.lens = lens
    point_at(obj, focus)
    return obj


def main(root, render):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    root.mkdir(parents=True, exist_ok=True)
    lib = construct()
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.world = bpy.data.worlds.new("Cielo exterior gris")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs["Color"].default_value = (.37,.45,.55,1)
    scene.world.node_tree.nodes["Background"].inputs["Strength"].default_value = .48
    views = {
        "general": camera("Vista general", (-9.7,-6.25,5.85), (2,4.3,2.9), 22),
        "jugador": camera("Vista jugador", (-7,-4,1.65), (-.4,4.8,1.65), 21),
        "escalera": camera("Escalera y plataforma", (1.2,-5.9,1.76), (7,3.8,3.7), 28),
        "materiales": camera("Materiales", (-8,7.2,1.74), (-4.8,13.4,1.38), 32),
        "iluminacion": camera("Luz desde la plataforma", (8.8,4.3,4.55), (-4.8,-2,1.1), 24),
    }
    scene.camera = views["jugador"]
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 14
    scene.cycles.use_denoising = True
    scene.render.resolution_x, scene.render.resolution_y = 960, 540
    scene.render.resolution_percentage = 100
    bpy.context.view_layer.update()
    start = perf_counter()
    stats = export_obj(lib.objects, root / "industrial-study-01.obj")
    stats["obj_export_ms"] = round((perf_counter()-start)*1000, 2)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in lib.objects:
        obj.select_set(True)
    start = perf_counter()
    export_glb(root / "industrial-study-01.glb")
    stats["glb_export_ms"] = round((perf_counter()-start)*1000, 2)
    bpy.ops.wm.save_as_mainfile(filepath=str(root / "industrial-study-01.blend"), compress=True)
    save_library(lib, root / "biblioteca-modular.blend")
    stats["familias"] = lib.families
    stats["materiales_blender"] = sorted(mat.name for mat in bpy.data.materials if "aw_surface" in mat)
    stats["texturas_de_imagen"] = 0
    stats["archivos_bytes"] = {
        name: (root / name).stat().st_size for name in
        ("industrial-study-01.blend", "industrial-study-01.glb", "industrial-study-01.obj", "biblioteca-modular.blend")
    }
    (root/"inventario.json").write_text(json.dumps(stats, indent=2, ensure_ascii=False), encoding="utf-8")
    if render:
        for name, view in views.items():
            scene.camera = view
            scene.render.filepath = str(root / f"{name}.png")
            bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    arguments = sys.argv[sys.argv.index("--")+1:]
    main(Path(arguments[0]).resolve(), "--export-only" not in arguments[1:])

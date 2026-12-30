"""Original exterior-only viewmodel study in arbitrary scene units."""
import sys
import struct
from pathlib import Path

import bpy
from mathutils import Vector


def material(name, rgb, metal, roughness):
    surface = bpy.data.materials.new(name)
    surface.diffuse_color = (*rgb, 1)
    surface.use_nodes = True
    shader = surface.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = (*rgb, 1)
    shader.inputs["Metallic"].default_value = metal
    shader.inputs["Roughness"].default_value = roughness
    grain = surface.node_tree.nodes.new("ShaderNodeTexNoise")
    grain.inputs["Scale"].default_value = 145
    bump = surface.node_tree.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = .13
    bump.inputs["Distance"].default_value = .007
    surface.node_tree.links.new(grain.outputs["Fac"], bump.inputs["Height"])
    surface.node_tree.links.new(bump.outputs["Normal"], shader.inputs["Normal"])
    return surface


def shell(name, side, width, finish):
    vertices = [(x * width, y, z) for x in (-1, 1) for y, z in side]
    count = len(side)
    faces = [tuple(range(count)), tuple(range(2 * count - 1, count - 1, -1))]
    faces.extend((i, i + count, (i + 1) % count + count, (i + 1) % count)
                 for i in range(count))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(finish)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bevel = obj.modifiers.new("Bisel visual", "BEVEL")
    bevel.width = .02
    bevel.segments = 2
    bpy.ops.object.modifier_apply(modifier=bevel.name)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.normals_make_consistent(inside=False)
    bpy.ops.uv.smart_project()
    bpy.ops.object.mode_set(mode="OBJECT")
    obj.select_set(False)


def block(name, center, size, finish):
    bpy.ops.mesh.primitive_cube_add(size=2, location=center)
    obj = bpy.context.object
    obj.name = name
    for vertex in obj.data.vertices:
        vertex.co = tuple(c * scale / 2 for c, scale in zip(vertex.co, size))
    obj.data.materials.append(finish)
    bevel = obj.modifiers.new("Bisel visual", "BEVEL")
    bevel.width = .012
    bevel.segments = 2
    bpy.ops.object.modifier_apply(modifier=bevel.name)
    obj.select_set(False)


def camera(name, point, focus, lens):
    bpy.ops.object.camera_add(location=point)
    obj = bpy.context.object
    obj.name = name
    obj.rotation_euler = (Vector(focus) - obj.location).to_track_quat("-Z", "Y").to_euler()
    obj.data.lens = lens
    return obj


def main(destination):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    destination.mkdir(parents=True, exist_ok=True)
    dark = material("Acero pavonado", (.058, .073, .08), .78, .31)
    blue = material("Polimero gris azulado", (.12, .16, .17), .05, .59)
    amber = material("Esmalte cobre", (.37, .17, .07), .17, .42)
    worn = material("Acero expuesto", (.23, .26, .27), .88, .33)
    shell("Carcasa superior facetada", [(-.64,.12),(-.53,.27),(.52,.27),(.68,.16),(.58,.06),(-.56,.06)], .13, dark)
    shell("Cubierta frontal", [(.26,.12),(.68,.13),(.66,-.08),(.45,-.17),(.15,-.12)], .15, blue)
    shell("Agarre posterior", [(-.43,.08),(-.20,.06),(-.32,-.41),(-.53,-.37)], .078, dark)
    shell("Cargador visual curvo", [(0,.03),(.19,.03),(.22,-.18),(.34,-.43),(.17,-.47),(.03,-.22)], .073, blue)
    shell("Apoyo angular", [(-.58,.22),(-.71,.22),(-1.06,.06),(-1.12,-.22),(-1.02,-.28),(-.92,-.02)], .057, dark)
    block("Terminacion frontal estilizada", (0,.72,.145), (.15,.20,.15), dark)
    block("Mira frontal", (0,.58,.30), (.028,.047,.075), worn)
    for side in (-1, 1):
        block("Aleta trasera", (side * .041,-.43,.31), (.025,.075,.075), dark)
        block("Protector frontal", (side * .052,.58,.302), (.024,.069,.092), dark)
        block("Reborde superior", (side * .127,-.07,.242), (.024,.76,.033), dark)
        block("Arista desgastada", (side * .14,-.34,.247), (.009,.14,.015), worn)
        for i in range(4):
            block("Estria", (side*.149,.24+i*.085,-.023), (.034,.029,.135), dark)
        block("Acento esmaltado", (side*.131,-.09,.211), (.019,.28,.029), amber)
    for name, p in [
        ("Anclaje mano dominante", (0,-.32,-.15)),
        ("Anclaje mano de apoyo", (-.19,.32,-.12)),
        ("Anclaje visual superior", (0,.03,.28)),
        ("Anclaje visual frontal", (0,.60,.08)),
    ]:
        bpy.ops.object.empty_add(type="PLAIN_AXES", location=p)
        bpy.context.object.name = name
    general = camera("General", (2.6,-2.8,1.7), (0,-.12,-.06), 48)
    fps = camera("Vista subjetiva", (.21,-1.38,.63), (0,.38,.19), 31)
    ads = camera("Estudio ADS", (0,-1.60,.37), (0,.65,.33), 35)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "MATERIAL"
    scene.display.shading.show_cavity = True
    scene.render.resolution_x = 768
    scene.render.resolution_y = 512
    scene.render.resolution_percentage = 100
    stream = bytearray()
    for obj in sorted(scene.objects, key=lambda value: value.name):
        if obj.type != "MESH":
            continue
        mesh = obj.data
        mesh.calc_loop_triangles()
        for triangle in mesh.loop_triangles:
            if triangle.area <= 1e-8:
                continue
            color = obj.data.materials[triangle.material_index].diffuse_color[:3]
            for index in triangle.loops:
                vertex = mesh.vertices[mesh.loops[index].vertex_index]
                x, y, z = obj.matrix_world @ vertex.co
                nx, ny, nz = mesh.corner_normals[index].vector
                stream += struct.pack("<9f", .72*x, .29-.84*z, 2.03+.84*y,
                                      nx, -nz, ny, *(max(0., v)**(1/2.2) for v in color))
    (destination / "mp5-viewmodel.awm").write_bytes(b"AWM1"+struct.pack("<I", len(stream)//36)+stream)
    scene.camera = general
    bpy.ops.wm.save_as_mainfile(filepath=str(destination / "mp5-estudio.blend"))
    for name, view in (("general", general), ("fps", fps), ("ads", ads)):
        scene.camera = view
        scene.render.filepath = str(destination / f"mp5-{name}.png")
        bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    main(Path(sys.argv[sys.argv.index("--") + 1]).resolve())

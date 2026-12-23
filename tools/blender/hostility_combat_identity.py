"""Refina los estudios existentes y exporta cuadros de geometría para Rust."""
import bpy
from pathlib import Path
import struct
import sys

source, output, runtime = map(Path, sys.argv[sys.argv.index("--") + 1:])
bpy.ops.wm.open_mainfile(filepath=str(source))
scene = bpy.context.scene
families = ["Sentinel", "Stalker", "Tank", "THE COMPILER · estudio"]
roots = [bpy.data.objects[name] for name in families]
metals = bpy.data.materials["Mecanizado"]
sensor = bpy.data.materials["Sensor ámbar"]

def detail(parent, name, at, scale, material):
    bpy.ops.mesh.primitive_cube_add(size=2)
    obj = bpy.context.object
    obj.name = name
    obj.parent = parent
    obj.location = at
    obj.scale = scale
    obj.data.materials.append(material)
    return obj

for slot, root in enumerate(roots):
    chest = next(x for x in root.children_recursive if x.name.split(".")[0] == "Tronco")
    for side in (-1, 1):
        detail(chest, "Guía de blindaje", (side*.205,-.134,0.03), (.025,.037,.159), metals)
        for index in range(3):
            detail(chest, "Respiradero", (side*.119,-.173,-.095+index*.032), (.043,.012,.009), metals)
    elbows = [x for x in root.children_recursive if x.name.split(".")[0]=="Codo"]
    for side, elbow in zip((-1,1), elbows):
        mount = bpy.data.objects.new(f"Anclaje mano {side:+}", None)
        bpy.context.collection.objects.link(mount)
        mount.parent = elbow
        mount.location = (0,-.024,-.182)
        detail(elbow, "Bisagra mecánica", (side*.051,0,-.01), (.026,.054,.03), metals)
    if slot == 1:
        detail(chest, "Sensor alargado", (0,-.169,.13), (.035,.018,.08), sensor)
    if slot == 2:
        for side in (-1,1):
            detail(chest, "Placa pesada", (side*.23,-.014,.025), (.09,.14,.164), metals)
    if slot == 3:
        for side in (-1,1):
            detail(chest,"Conducto del núcleo",(side*.12,-.18,.025),(.024,.026,.13),sensor)

scene.frame_set(1)
bpy.ops.wm.save_as_mainfile(filepath=str(output/"combat-identity-studio.blend"))
for frame, label in [(1,"reposo"),(13,"locomocion"),(46,"ataque"),(58,"reaccion")]:
    scene.frame_set(frame)
    scene.render.filepath=str(output/f"combat-identity-{label}.png")
    bpy.ops.render.render(write_still=True)

with runtime.open("wb") as stream:
    stream.write(b"AWE1")
    for root in roots:
        for frame in (1,13,25,46,58):
            scene.frame_set(frame)
            dg=bpy.context.evaluated_depsgraph_get()
            rows=bytearray()
            for obj in sorted(root.children_recursive,key=lambda o:o.name):
                if obj.type!="MESH":
                    continue
                evaluated=obj.evaluated_get(dg)
                mesh=evaluated.to_mesh()
                mesh.calc_loop_triangles()
                for triangle in mesh.loop_triangles:
                    material=mesh.materials[triangle.material_index]
                    normal=evaluated.matrix_world.to_3x3().inverted().transposed() @ triangle.normal
                    light=.62+.38*max(0.,normal.normalized().dot(__import__("mathutils").Vector((-.42,-.66,.62)).normalized()))
                    rgb=tuple(min(255,round((max(0.,c)*light)**(1/2.2)*255)) for c in material.diffuse_color[:3])
                    for index in triangle.vertices:
                        p = evaluated.matrix_world @ mesh.vertices[index].co - root.matrix_world.translation
                        pos=[round(v*1024) for v in (p.x*.59,p.y*.59,max(0.,(p.z+.03)*.59))]
                        rows.extend(struct.pack("<hhhBBB",*pos,*rgb))
                evaluated.to_mesh_clear()
            stream.write(struct.pack("<I",len(rows)//9))
            stream.write(rows)

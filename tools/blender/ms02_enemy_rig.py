"""Exporta jerarquías rígidas, bind inversa, pesos unitarios y clips de MS-02."""
import json
import math
from pathlib import Path
import struct
import sys

import bpy
from mathutils import Matrix, Quaternion, Vector

source, baseline, output, asset = map(Path, sys.argv[sys.argv.index("--")+1:])
bpy.ops.wm.open_mainfile(filepath=str(source))
scene=bpy.context.scene
families=("Sentinel","Stalker","Tank","THE COMPILER · estudio")
# Clips de presentación: reposo, patrulla, carrera, detección, persecución,
# búsqueda, ataque, impacto, derrota. Nunca adelantan el estado funcional.
clips=("idle","patrol","move","alert","chase","search","attack","hurt","dead")
original=baseline.read_bytes()
assert original[:4]==b"AWE1"
cursor=4
binary=bytearray(b"AWS1")
report={}
for family,name in enumerate(families):
    root=bpy.data.objects[name]
    scene.frame_set(1)
    joints=[]
    def collect(obj):
        joints.append(obj)
        for child in sorted(obj.children,key=lambda item:item.name):
            collect(child)
    collect(root)
    index={obj.name:i for i,obj in enumerate(joints)}
    assert len(joints)<64
    parents=[255 if obj==root else index[obj.parent.name] for obj in joints]
    anchors=[i for i,obj in enumerate(joints) if obj.name.startswith("Anclaje mano")]
    assert len(anchors)==2
    origin=root.matrix_world.translation
    space=Matrix.Translation((-.59*origin.x,-.59*origin.y,.59*(.03-origin.z))) @ Matrix.Scale(.59,4)
    def globals_at(frame):
        scene.frame_set(frame)
        return [space @ obj.matrix_world for obj in joints]
    bind=globals_at(1)
    bind_inverses=[m.inverted() for m in bind]
    def local(world):
        return [m if parent==255 else world[parent].inverted()@m for m,parent in zip(world,parents)]
    bind_local=local(bind)
    weights=bytearray()
    _,=struct.unpack_from("<I",original,cursor)
    start=cursor+4
    dg=bpy.context.evaluated_depsgraph_get()
    for obj in sorted(root.children_recursive,key=lambda o:o.name):
        if obj.type!="MESH":
            continue
        evaluated=obj.evaluated_get(dg)
        mesh=evaluated.to_mesh()
        mesh.calc_loop_triangles()
        for tri in mesh.loop_triangles:
            for i in tri.vertices:
                point=space @ (evaluated.matrix_world @ mesh.vertices[i].co)
                pos=struct.pack("<hhh",round(point.x*1024),round(point.y*1024),round(max(0.,point.z)*1024))
                assert original[start:start+6]==pos,(name,obj.name,start)
                start+=9
                weights.append(index[obj.name])
        evaluated.to_mesh_clear()
    poses={f:local(globals_at(f)) for f in (1,13,25,37,46,58)}
    for _ in range(5):
        count,=struct.unpack_from("<I",original,cursor)
        assert count==len(weights)
        cursor+=4+9*count
    binary.extend(struct.pack("<BBBBI",len(joints),*anchors,len(clips),len(weights)))
    binary.extend(bytes(parents))
    binary.extend(weights)
    for m in bind_inverses:
        binary.extend(struct.pack("<12f",*(m[row][col] for row in range(3) for col in range(4))))
    chest=next(i for i,obj in enumerate(joints) if obj.name.split(".")[0]=="Tronco")
    head=next(i for i,obj in enumerate(joints) if obj.name.split(".")[0]=="Cabeza")
    cadence=(1.,1.21,.78,.87)[family]
    def write_pose(source, head_angle=0., chest_angle=0., drop=0., stride=1.):
        for j,m in enumerate(source):
            p,q,s=m.decompose()
            if j==head:
                q=q @ Quaternion((0,0,1),head_angle)
            if j==chest:
                q=q @ Quaternion((1,0,0),chest_angle)
            if j==0:
                p.z -= drop
            if stride != 1. and j not in (0,chest,head):
                idle=bind_local[j].to_quaternion()
                q=idle.slerp(q,stride) if stride<=1. else idle.slerp(q,1.)
            binary.extend(struct.pack("<10f",*p,*q,*s))
    write_pose(poses[1]);write_pose(poses[1],.06*cadence,.02*cadence);write_pose(poses[1])
    write_pose(poses[13],stride=.6*cadence);write_pose(poses[25],stride=.6*cadence);write_pose(poses[13],stride=.6*cadence)
    write_pose(poses[13],stride=.9*cadence);write_pose(poses[25],stride=.9*cadence);write_pose(poses[13],stride=.9*cadence)
    write_pose(poses[1]);write_pose(poses[1],.17+.04*family,-.08-.02*family);write_pose(poses[1])
    write_pose(poses[13],chest_angle=-.08,stride=cadence);write_pose(poses[25],chest_angle=-.08,stride=cadence);write_pose(poses[13],chest_angle=-.08,stride=cadence)
    write_pose(poses[13],-.26,stride=.46);write_pose(poses[25],.26,stride=.46);write_pose(poses[13],-.26,stride=.46)
    write_pose(poses[46],chest_angle=-.04*family);write_pose(poses[37]);write_pose(poses[1])
    write_pose(poses[58],head_angle=.07*family);write_pose(poses[58],chest_angle=.05*family);write_pose(poses[1])
    write_pose(poses[1]);write_pose(poses[58],chest_angle=.57+.12*family,drop=.23);write_pose(poses[58],chest_angle=1.1+.1*family,drop=.47)
    report[name]={"articulaciones":len(joints),"vertices":len(weights),"influencias_por_vertice":1,
                  "anclajes":[joints[i].name for i in anchors],"clips":list(clips),"frames_por_clip":3}
assert cursor==len(original)
asset.write_bytes(binary)
(output/"inventario-rig.json").write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding="utf-8")
scene.frame_set(1)
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(output/"ms02-rig-editable.blend"))

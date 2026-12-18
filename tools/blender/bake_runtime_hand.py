"""Bake diffuse skin into sRGB and export only the evaluated anatomy resource."""
import json
from pathlib import Path
import struct
import sys

import bpy

out=Path(sys.argv[sys.argv.index("--")+1]).resolve()
out.mkdir(parents=True,exist_ok=True)
hand=bpy.data.objects["Founder hand | editable cage"]
rig=bpy.data.objects["Founder rig"]
source=bpy.context.scene
source.frame_set(1)
for modifier in hand.modifiers:
    if modifier.type=="ARMATURE":
        modifier.show_viewport=False
deps=bpy.context.evaluated_depsgraph_get()
mesh=bpy.data.meshes.new_from_object(hand.evaluated_get(deps),preserve_all_data_layers=True,depsgraph=deps)
obj=bpy.data.objects.new("Baking mesh",mesh)
source.collection.objects.link(obj)
bpy.ops.object.select_all(action="DESELECT")
obj.select_set(True)
bpy.context.view_layer.objects.active=obj
hand.hide_render=True
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.smart_project(angle_limit=1.15,island_margin=.025)
bpy.ops.object.mode_set(mode="OBJECT")
uv=mesh.uv_layers.active.data
assert all(0<=value<=1 for loop in uv for value in loop.uv)

mat=mesh.materials[0]
nodes=mat.node_tree.nodes
links=mat.node_tree.links
surface=next(n for n in nodes if n.type=="BSDF_PRINCIPLED")
output=next(n for n in nodes if n.type=="OUTPUT_MATERIAL")
emit=nodes.new("ShaderNodeEmission")
links.new(surface.inputs["Base Color"].links[0].from_socket,emit.inputs["Color"])
links.new(emit.outputs[0],output.inputs["Surface"])
image=bpy.data.images.new("Founder skin sRGB",width=512,height=512,alpha=False,float_buffer=False)
image.colorspace_settings.name="sRGB"
target=nodes.new("ShaderNodeTexImage")
target.image=image
nodes.active=target
source.cycles.samples=1
bpy.ops.object.bake(type="EMIT",margin=6)
# The byte-backed sRGB image exposes encoded pixels through its RNA buffer.
pixels=list(image.pixels[:])
rgb=bytes(min(255,max(0,round(x*255))) for i,x in enumerate(pixels) if i%4!=3)
assert len(rgb)==512*512*3 and len(set(rgb))>48
(out/"founder-skin.rgb").write_bytes(rgb)
image.filepath_raw=str(out/"founder-skin.png")
image.file_format="PNG"
image.save()

bones=list(rig.data.bones)
by_name={bone.name:i for i,bone in enumerate(bones)}
assert len(bones)==18
blocks=[]
for i,bone in enumerate(bones):
    parent=by_name[bone.parent.name] if bone.parent else 255
    assert parent==255 or parent<i
    axis=bone.matrix_local.to_3x3().col[0].normalized()
    blocks.append(struct.pack("<B3x6f",parent,*bone.head_local,*axis))

groups={g.index:by_name[g.name] for g in hand.vertex_groups}
weights=[]
for vertex in mesh.vertices:
    order=sorted([(g.weight,groups[g.group]) for g in vertex.groups if g.weight>1e-6],reverse=True)[:4]
    assert order
    s=sum(w for w,_ in order)
    amount=[round(w/s*65535) for w,_ in order]
    amount[0]+=65535-sum(amount)
    indices=[i for _,i in order]
    weights.append((indices+[0]*(4-len(indices)),amount+[0]*(4-len(amount))))

mesh.calc_loop_triangles()
vertices={}
faces=[]
for face in mesh.loop_triangles:
    for loop in face.loops:
        index=mesh.loops[loop].vertex_index
        u,v=uv[loop].uv
        key=(index,round(u,7),round(v,7))
        if key not in vertices:
            vert=mesh.vertices[index]
            joints,amount=weights[index]
            packed=struct.pack("<8f4B4H",*vert.co,*vert.normal,u,v,*joints,*amount)
            vertices[key]=(len(vertices),packed)
        faces.append(vertices[key][0])
assert len(vertices)<65536
binary=[struct.pack("<4sII",b"AWT1",len(vertices),len(faces)//3),*blocks]
binary.extend(vertex for _,vertex in vertices.values())
binary.append(struct.pack(f"<{len(faces)}H",*faces))
(out/"founder-runtime.mesh").write_bytes(b"".join(binary))
report={"vertices":len(vertices),"triangles":len(faces)//3,"joints":18,"influences_max":4,"texture_bytes":len(rgb)}
(out/"bake.json").write_text(json.dumps(report,indent=2),encoding="utf-8")
print(report)

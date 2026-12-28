"""Horneado reproducible en Blender de los materiales mecánicos de MS-01."""
import hashlib
import json
from pathlib import Path
import struct
import sys

import bpy
import numpy as np

source, baseline, out, assets = map(Path, sys.argv[sys.argv.index("--") + 1:])
out.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(source))
scene = bpy.context.scene
scene.frame_set(1)
families = ("Sentinel","Stalker","Tank","THE COMPILER · estudio")
roots = [bpy.data.objects[name] for name in families]
objects = [obj for root in roots for obj in sorted(root.children_recursive,key=lambda x:x.name) if obj.type=="MESH"]
materials = sorted({m for obj in objects for m in obj.data.materials}, key=lambda m:m.name)
assert 0 < len(materials) <= 16
tile, margin = 128, 12
palette = {m.name:i for i,m in enumerate(materials)}
size = tile * 4
base = np.zeros((size,size,3),dtype=np.float32)
rough = np.full((size,size),0.6,dtype=np.float32)
metal = np.zeros((size,size),dtype=np.float32)
normal = np.zeros((size,size,3),dtype=np.float32)
normal[:,:,2]=1
y,x=np.mgrid[:tile,:tile].astype(np.float32)
x=(x-margin)/(tile-2*margin)*128
y=(y-margin)/(tile-2*margin)*128
x=np.clip(x,0,127)
y=np.clip(y,0,127)
for m in materials:
    index=palette[m.name]
    principled=m.node_tree.nodes.get("Principled BSDF")
    color=np.array(principled.inputs["Base Color"].default_value[:3])
    r=principled.inputs["Roughness"].default_value
    k=principled.inputs["Metallic"].default_value
    ys=slice(index//4*tile,(index//4+1)*tile)
    xs=slice(index%4*tile,(index%4+1)*tile)
    brush=np.sin(y*1.82+np.sin(x*.15+index)*.28)*.018
    grain=np.sin(x*.69+y*1.26+index)*.009
    seam=np.exp(-((x-28)**2)*.42)*.065+np.exp(-((x-98)**2)*.48)*.045
    nick=np.maximum(0,np.sin(x*.26+y*.81+index)-.76)*np.maximum(0,np.sin(x*.09-y*.1)-.3)
    wear=(brush+grain+nick*.13-seam)*(0.35+0.65*k)
    base[ys,xs]=np.clip(color*(1+wear[:,:,None]*1.9)+np.maximum(wear,0)[:,:,None]*.19,0,1)
    rough[ys,xs]=np.clip(r+seam+grain*2-nick*.08,.06,.98)
    metal[ys,xs]=np.clip(k+nick*.16,0,1)
    dy,dx=np.gradient(seam+wear*.3)
    n=np.stack((-dx*2,-dy*2,np.ones_like(dx)),axis=2)
    normal[ys,xs]=n/np.linalg.norm(n,axis=2,keepdims=True)

def srgb(rgb):
    return np.where(rgb<=.0031308,rgb*12.92,1.055*np.maximum(rgb,0)**(1/2.4)-.055)
def quantize(v):
    return np.rint(np.clip(v,0,1)*255).astype(np.uint8)
def down(a):
    h,w,*tail=a.shape
    return a.reshape(h//2,2,w//2,2,*tail).mean((1,3))
def payload():
    colors,surfaces=[],[]
    b,r,m,n=base,rough,metal,normal
    for _ in range(4):
        colors.append(quantize(np.dstack((srgb(b),r))).tobytes())
        surfaces.append(quantize(np.dstack((n*.5+.5,m))).tobytes())
        b,r,m,n=map(down,(b,r,m,n))
        n=n/np.maximum(np.linalg.norm(n,axis=2,keepdims=True),1e-8)
    return b"".join(colors+surfaces)
atlas_data=payload()
(assets/"enemy-materials.rgba").write_bytes(atlas_data)

def image(name,data,linear):
    img=bpy.data.images.new(name,width=size,height=size,alpha=True)
    img.colorspace_settings.name="Non-Color" if linear else "sRGB"
    if data.ndim==2:
        data=np.repeat(data[:,:,None],3,axis=2)
    # Image buffers for byte textures are expressed in the data color space.
    rgba=np.dstack((data,np.ones((size,size),np.float32))).astype(np.float32)
    img.pixels.foreach_set(rgba[::-1].copy().ravel())
    img.update()
    img.filepath_raw=str(out/(name+".png"))
    img.file_format="PNG"
    img.save()
    img.pack()
    return img
images={}
for name,data,linear in (("BaseColor",srgb(base),False),("Roughness",rough,True),("Metallic",metal,True),("Normal",normal*.5+.5,True)):
    images[name]=image(name,data,linear)

def uv(index, points, face_normal, bounds):
    disallow=int(np.argmax(np.abs(face_normal)))
    coords=[axis for axis in range(3) if axis!=disallow]
    result=[]
    for point in points:
        u,v=[(point[a]-bounds[a][0])/max(1e-8,bounds[a][1]-bounds[a][0]) for a in coords]
        result.append(((index%4*tile+margin+(tile-2*margin-1)*u+.5)/size,
                       (index//4*tile+margin+(tile-2*margin-1)*v+.5)/size))
    return result
def extent(mesh):
    return [(min(v.co[i] for v in mesh.vertices),max(v.co[i] for v in mesh.vertices)) for i in range(3)]

data=baseline.read_bytes()
assert data[:4]==b"AWE1"
offset=4
export=bytearray(b"AWU1")
report={}
for root in roots:
    count,=struct.unpack_from("<I",data,offset)
    before=data[offset+4:offset+4+9*count]
    cursor=0
    report[root.name]={"vertices_por_pose":count,"triangulos_por_pose":count//3}
    export.extend(struct.pack("<I",count))
    for obj in sorted(root.children_recursive,key=lambda x:x.name):
        if obj.type!="MESH":
            continue
        evaluated=obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
        mesh=evaluated.to_mesh()
        mesh.calc_loop_triangles()
        bounds=extent(mesh)
        for tri in mesh.loop_triangles:
            index=palette[mesh.materials[tri.material_index].name]
            points=[mesh.vertices[i].co for i in tri.vertices]
            uv_points=uv(index,points,tri.normal,bounds)
            for point,(u,v) in zip(points,uv_points):
                p=evaluated.matrix_world@point-root.matrix_world.translation
                expected=struct.pack("<hhh",*[round(n*1024) for n in (p.x*.59,p.y*.59,max(0.,(p.z+.03)*.59))])
                assert before[cursor:cursor+6]==expected,(root.name,obj.name,cursor)
                cursor+=9
                export.extend(struct.pack("<HH",round(u*65535),round(v*65535)))
        evaluated.to_mesh_clear()
    assert cursor==len(before)
    for _ in range(5):
        length,=struct.unpack_from("<I",data,offset)
        assert length==count
        offset+=4+9*length
assert offset==len(data)
(assets/"enemy-materials.awu").write_bytes(export)
for obj in objects:
    mesh=obj.data
    target=mesh.uv_layers.new(name="MS01")
    bounds=extent(mesh)
    for face in mesh.polygons:
        index=palette[mesh.materials[face.material_index].name]
        for loop,(u,v) in zip(face.loop_indices,uv(index,[mesh.vertices[i].co for i in face.vertices],face.normal,bounds)):
            target.data[loop].uv=(u,1-v)
    mesh.uv_layers.active=target
    target.active_render=True
# Preserve materials on the catalogue plinth and any other source prop.
enemy_names={obj.name for obj in objects}
for obj in scene.objects:
    if obj.type=="MESH" and obj.name not in enemy_names:
        for index, material in enumerate(obj.data.materials):
            if material in materials:
                obj.data.materials[index]=material.copy()
for m in materials:
    nodes=m.node_tree.nodes
    links=m.node_tree.links
    shader=nodes.get("Principled BSDF")
    uv_map=nodes.new("ShaderNodeUVMap")
    uv_map.uv_map="MS01"
    for name,target in (("BaseColor","Base Color"),("Roughness","Roughness"),("Metallic","Metallic"),("Normal","Normal")):
        tex=nodes.new("ShaderNodeTexImage")
        tex.image=images[name]
        links.new(uv_map.outputs["UV"],tex.inputs["Vector"])
        tex.location=(-580,-260*len([n for n in nodes if n.type=="TEX_IMAGE"]))
        if name=="Normal":
            mapping=nodes.new("ShaderNodeNormalMap")
            # Blender UVs have their origin at the bottom. Runtime UVs
            # have their origin at the top, so invert the bitangent channel.
            separate=nodes.new("ShaderNodeSeparateColor")
            combine=nodes.new("ShaderNodeCombineColor")
            inverse=nodes.new("ShaderNodeMath")
            inverse.operation="SUBTRACT"
            inverse.inputs[0].default_value=1
            links.new(tex.outputs["Color"],separate.inputs["Color"])
            links.new(separate.outputs["Green"],inverse.inputs[1])
            links.new(separate.outputs["Red"],combine.inputs["Red"])
            links.new(inverse.outputs[0],combine.inputs["Green"])
            links.new(separate.outputs["Blue"],combine.inputs["Blue"])
            links.new(combine.outputs["Color"],mapping.inputs["Color"])
            links.new(mapping.outputs["Normal"],shader.inputs[target])
        else:
            links.new(tex.outputs["Color"],shader.inputs[target])

''
files=[assets/"enemy-materials.rgba",assets/"enemy-materials.awu",*(out/(name+".png") for name in images)]
(out/"inventario.json").write_text(json.dumps({
 "familias":report,"materiales":palette,"atlas":512,"variantes":1,"mips":4,
 "bytes_texturas_gpu":len(atlas_data),
 "ocupación_tiles":len(materials)/16,
 "recursos":{p.name:{"bytes":p.stat().st_size,"sha256":hashlib.sha256(p.read_bytes()).hexdigest()} for p in files},
},ensure_ascii=False,indent=2),encoding="utf-8")
# Cycles renders the baked channels directly from the editable scene.
scene.render.engine="CYCLES"
scene.cycles.samples=8
scene.render.resolution_percentage=75
world=bpy.data.worlds.new("Estudio MS01")
world.use_nodes=True
world.node_tree.nodes.get("Background").inputs[0].default_value=(.29,.34,.44,1)
world.node_tree.nodes.get("Background").inputs[1].default_value=.48
scene.world=world
for name,position,energy in (("Principal",(0,-4,5),850),("Recorte",(3,2,4),480)):
    bpy.ops.object.light_add(type="AREA",location=position)
    light=bpy.context.object
    light.name=name
    light.data.energy=energy
    light.data.shape="DISK"
    light.data.size=5
    from mathutils import Vector
    light.rotation_euler=(Vector((0,0,0.8))-light.location).to_track_quat("-Z","Y").to_euler()
scene.render.filepath=str(out/"material-horneado.png")
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(out/"ms01-enemy-materials.blend"))
bpy.ops.render.render(write_still=True)

# Render comparativo de los materiales de autoría sin atlas. La escena
# editable ya está guardada y se conserva el mismo encuadre e iluminación.
for material in materials:
    tree=material.node_tree
    shader=tree.nodes.get("Principled BSDF")
    for name in ("Base Color","Roughness","Metallic","Normal"):
        for link in list(shader.inputs[name].links):
            tree.links.remove(link)
scene.render.filepath=str(out/"material-referencia.png")
bpy.ops.render.render(write_still=True)

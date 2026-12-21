"""AA-B/E. Hornea el arsenal y exporta mallas y mapas versionados para la vista GPU."""
import json
from pathlib import Path
import runpy
import struct
import sys

import bpy
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--")+1]).resolve()
OUT.mkdir(parents=True,exist_ok=True)
MOD = runpy.run_path(str(Path(__file__).with_name("umbral_materials.py")))
CHANNELS = MOD["CHANNELS"]
SLOTS = ("umbral","escopeta","cuchillo","rifle")
COLLECTIONS = ("02 | Pistola candidata - Umbral","AA | Escopeta","AA | Cuchillo","AA | Rifle")


def raw8(image):
    data = np.empty(len(image.pixels),dtype=np.float32)
    image.pixels.foreach_get(data)
    return np.rint(np.clip(data.reshape(512,512,4)[::-1],0,1)*255).astype(np.uint8)


def packed_layers(images):
    color = raw8(images["base-color"])
    color[:,:,3] = raw8(images["roughness"])[:,:,0]
    normal = raw8(images["normal"])
    normal[:,:,3] = raw8(images["metallic"])[:,:,0]
    return color.tobytes()+normal.tobytes()


def export_mesh(obj):
    mesh = obj.data
    mesh.calc_loop_triangles()
    uv = mesh.uv_layers.active.data
    values=[]
    for triangle in mesh.loop_triangles:
        if triangle.area <= 1e-10:
            continue
        for loop in triangle.loops:
            vertex=mesh.loops[loop].vertex_index
            x,y,z=obj.matrix_world@mesh.vertices[vertex].co
            nx,ny,nz=mesh.corner_normals[loop].vector
            u,v=uv[loop].uv
            values.extend((x,-z,y,u,1-v,nx,-nz,ny))
    return len(values)//8,struct.pack(f"<{len(values)}f",*values)


ffac = "--ffac" in sys.argv
source_blend = (OUT/"full-arsenal-contact-models.blend" if ffac
                else ROOT/"assets/source/viewmodels/full-arsenal-models.blend")
bpy.ops.wm.open_mainfile(filepath=str(source_blend))
scene=bpy.context.scene
graphics_engine=scene.render.engine
groups=[bpy.data.collections[value] for value in COLLECTIONS]
for group in groups:
    group.hide_render=group.hide_viewport=True
textures=bytearray()
meshes=bytearray(b"AWA1"+struct.pack("<I",4))
report={}
for slot, (name, group) in enumerate(zip(SLOTS,groups)):
    if ffac and slot in (0,2):
        atlas = bpy.data.objects["Umbral | Atlas 512" if slot==0 else "AA | Atlas cuchillo"]
        images = {key:bpy.data.images[f"{name}-512-{key}"] for key in CHANNELS}
        texture_sizes = {}
        for size in (512,1024):
            for key in CHANNELS:
                raw=bpy.data.images[f"{name}-{size}-{key}"].packed_file.data
                (OUT/f"{name}-{size}-{key}.png").write_bytes(raw)
                texture_sizes[f"{size}-{key}"]=len(raw)
    elif slot==0:
        atlas=bpy.data.objects["Umbral | Atlas 512"]
        images={key:bpy.data.images[f"umbral-512-{key}"] for key in CHANNELS}
        texture_sizes={}
        for size in (512,1024):
            for key in CHANNELS:
                image=bpy.data.images[f"umbral-{size}-{key}"]
                raw=image.packed_file.data
                (OUT/f"umbral-{size}-{key}.png").write_bytes(raw)
                texture_sizes[f"{size}-{key}"]=len(raw)
    else:
        if ffac:
            for old_name in (f"AA | UV {name}",f"AA | Horneado 512 {name}"):
                old=bpy.data.collections.get(old_name)
                if old:
                    for obj in list(old.objects):
                        bpy.data.objects.remove(obj,do_unlink=True)
                    bpy.data.collections.remove(old)
            for size in (512,1024):
                for key in CHANNELS:
                    image=bpy.data.images.get(f"{name}-{size}-{key}")
                    if image:
                        bpy.data.images.remove(image,do_unlink=True)
        scene.render.engine="CYCLES"
        scene.cycles.device="CPU"
        scene.cycles.samples=1
        group.hide_viewport=False
        bpy.context.view_layer.update()
        source=sorted(group.all_objects,key=lambda obj:obj.name)
        materials=sorted({slot.material for obj in source for slot in obj.material_slots},key=lambda m:m.name)
        uv_group,atlas=MOD["atlas_mesh"](scene,source)
        uv_group.name=f"AA | UV {name}"
        atlas.name=f"AA | Atlas {name}"
        group.hide_render=True
        images={}
        texture_sizes={}
        for size in (512,1024):
            for key, channel in CHANNELS.items():
                image,path=MOD["bake"](scene,materials,size,key,channel)
                target=OUT/f"{name}-{size}-{key}.png"
                path.replace(target)
                image.name=f"{name}-{size}-{key}"
                image.filepath="//"+target.name
                image.use_fake_user=True
                texture_sizes[f"{size}-{key}"]=target.stat().st_size
                if size==512:
                    images[key]=image
        # Keep both editable procedural objects and a baked reference for 512.
        baked=MOD["baked_preview"](scene,atlas,images,512)
        baked.name=f"AA | Horneado 512 {name}"
        baked.hide_render=baked.hide_viewport=True
        uv_group.hide_render=uv_group.hide_viewport=True
        group.hide_viewport=True
    count,payload=export_mesh(atlas)
    assert count%3==0 and count>0
    meshes.extend(struct.pack("<I",count))
    meshes.extend(payload)
    textures.extend(packed_layers(images))
    report[name]={"vértices gpu":count,"triángulos gpu":count//3,"png":texture_sizes}
scene.render.engine=graphics_engine
scene.render.filepath="//"
groups[0].hide_render=groups[0].hide_viewport=False
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"full-arsenal-materials.blend"))
(OUT/"arsenal.awa").write_bytes(meshes)
(OUT/"arsenal-atlas.rgba").write_bytes(textures)
(OUT/"inventario.json").write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding="utf-8")

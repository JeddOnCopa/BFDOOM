"""AA-C/D/E: compone y exporta la anatomía AV-C.2 y clips visuales."""
import json
from pathlib import Path
import struct
import sys

import bpy
from mathutils import Matrix, Vector
from mathutils.kdtree import KDTree
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--")+1]).resolve()
OUT.mkdir(parents=True,exist_ok=True)
POSE_FRAMES = (1,39,59)
SLOTS = ("umbral","escopeta","cuchillo","rifle")
COLLECTIONS = ("02 | Pistola candidata - Umbral","AA | Escopeta","AA | Cuchillo","AA | Rifle")
# Anclas artísticas en el espacio del escenario de Blender.
GRIPS = (
    ((.298,1.245,-.315),(-.033,1.394,-.508)),
    ((.302,1.173,-.286),(-.335,2.120,-.303)),
    ((.235,1.174,-.252),(0.,0.,0.)),
    ((.280,1.326,-.286),(-.230,2.160,-.240)),
)
# Duraciones funcionales conservadas desde el núcleo. El resto son unidades
# de revisión visual. Los clips solo desplazan el nodo de composición.
RELOAD = (45,60,0,54)
COOLDOWN = (12,30,18,6)
STATES = ("idle","move","sprint","slide","jump","ads","recoil","reload","equip","unequip","melee","guard")


def evaluated(obj):
    mesh_object=obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh=mesh_object.to_mesh()
    try:
        return [(tuple(v.co),tuple(v.normal)) for v in mesh.vertices]
    finally:
        mesh_object.to_mesh_clear()


def asset_hands():
    data=(ROOT/"bfsdl/assets/founder-runtime.mesh").read_bytes()
    magic,count,faces=struct.unpack_from("<4sII",data)
    assert magic==b"AWT1"
    records=[struct.unpack_from("<8f4B4H",data,516+i*44) for i in range(count)]
    indices=data[516+44*count:]
    assert len(indices)==faces*6
    scene=bpy.context.scene
    obj=bpy.data.objects["Malla | AV-C.2"]
    frames=[]
    for frame in POSE_FRAMES:
        scene.frame_set(frame)
        frames.append(evaluated(obj))
    kd=KDTree(len(frames[0]))
    for i,(position,_) in enumerate(frames[0]):
        kd.insert(position,i)
    kd.balance()
    mapping=[kd.find(record[:3]) for record in records]
    maximum=max(match[2] for match in mapping)
    assert maximum<.005,maximum
    payload=bytearray(struct.pack("<4sII",b"AWH1",count,faces))
    for frame in frames:
        for record,(_,index,_) in zip(records,mapping):
            position,normal=frame[index]
            payload.extend(struct.pack("<8f",*position,*record[6:8],*normal))
    payload.extend(indices)
    (OUT/"arsenal-hands.awh").write_bytes(payload)
    return {"vértices":count,"triángulos":faces,"poses":list(POSE_FRAMES),
            "desvío máximo de correspondencia":maximum}


def basis(side,slot):
    forward = (-.21,.94,.28) if side==0 else (.51,.65,.56)
    dorsal = (.94,.15,.18) if side==0 else (-.20,.70,-.68)
    if side and slot in (1,3):
        forward,dorsal=(.29,.91,.29),(-.7,.20,-.69)
    y=Vector(forward).normalized()
    z=(Vector(dorsal)-y*y.dot(Vector(dorsal))).normalized()
    x=y.cross(z).normalized()
    if side:
        x.negate()
    return Matrix((x,y,z)).transposed()*(.348 if side==0 else .34)


def author_clips(node,slot):
    # Las poses funcionales son entradas del motor. No se anima geometría interna.
    weight=(.7,1.2,.62,.9)[slot]
    clips = (
        (60,(0,0,.005)), (24,(.025,0,.025)), (30,(.09,.04,-.08)),
        (13,(.12,.03,-.12)), (33,(0,-.04,-.07)), (10,(0,.04,.025)),
        (COOLDOWN[slot],(.01,-.065*weight,.04*weight)),
        (RELOAD[slot],(.11*weight,-.06,-.17*weight)),
        (15,(.038,-.06,-.15)), (15,(-.035,-.06,-.17)),
        (18,(.11,.13,.045)), (15,(.075,.03,.08)),
    )
    for name,(ticks,middle) in zip(STATES,clips):
        if not ticks or (name in ("melee","guard") and slot!=2) or (name in ("ads","recoil") and slot==2):
            continue
        node.animation_data_clear()
        for frame,position in ((1,(0,0,0)),(1+ticks*.5,middle),(1+ticks,(0,0,0))):
            node.location=position
            node.keyframe_insert(data_path="location",frame=frame)
        action=node.animation_data.action
        action.name=f"AA | {SLOTS[slot]} | {name}"
        action.use_fake_user=True
    node.animation_data_clear()
    node.location=(0,0,0)
    return clips


def composition():
    bpy.ops.wm.open_mainfile(filepath=str(ROOT/"assets/source/viewmodels/full-arsenal-materials.blend"))
    with bpy.data.libraries.load(str(ROOT/"assets/source/viewmodels/anatomical-deformation-refinement.blend"),link=False) as (_,data):
        data.objects=["Malla | AV-C.2","Rig | AV-C.2"]
    source_mesh,source_rig=data.objects
    scene=bpy.context.scene
    scene.render.fps=60
    groups=[]
    metadata=bytearray(b"AAC1")
    motion=bytearray(b"AAM1")
    manifest={}
    for slot,(name,collection_name) in enumerate(zip(SLOTS,COLLECTIONS)):
        group=bpy.data.collections[collection_name]
        groups.append(group)
        root=bpy.data.objects.new(f"AA | raíz {name}",None)
        group.objects.link(root)
        for obj in list(group.all_objects):
            if obj.type=="MESH":
                obj.parent=root
        for side in range(2):
            rotation=basis(side,slot)
            origin=GRIPS[slot][side]
            metadata.extend(struct.pack("<12f",*(v for row in rotation for v in row),*origin))
            if side and slot==2:
                continue
            anchor=bpy.data.objects.new(f"AA | {name} | anclaje {side+1}",None)
            group.objects.link(anchor)
            anchor.parent=root
            anchor.matrix_basis=rotation.to_4x4()
            anchor.location=origin
            obj,rig=source_mesh.copy(),source_rig.copy()
            obj.data,rig.data=source_mesh.data.copy(),source_rig.data.copy()
            rig.name=f"AA | {name} | rig {side+1}"
            obj.name=f"AA | {name} | mano {side+1}"
            for item in (obj,rig):
                group.objects.link(item)
                item.parent=anchor
                item.matrix_parent_inverse=Matrix.Identity(4)
                item.matrix_basis=Matrix.Identity(4)
                item.hide_set(False)
                item.hide_render=False
            for modifier in obj.modifiers:
                if modifier.type=="ARMATURE":
                    modifier.object=rig
            for driver in obj.data.shape_keys.animation_data.drivers:
                for variable in driver.driver.variables:
                    variable.targets[0].id=rig
        clips=author_clips(root,slot)
        for ticks,(x,y,z) in clips:
            motion.extend(struct.pack("<I3f",ticks,x,-z,y))
        manifest[name]={name:ticks for name,(ticks,_) in zip(STATES,clips)}
    (OUT/"arsenal-anchors.aac").write_bytes(metadata)
    (OUT/"arsenal-motion.aam").write_bytes(motion)
    (OUT/"clips.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2),encoding="utf-8")
    def show(slot):
        for idx,group in enumerate(groups):
            group.hide_render=group.hide_viewport=idx!=slot
        bpy.context.view_layer.update()
    scene.frame_set(39)
    scene.camera=bpy.data.objects["FPS | reposo"]
    scene.render.filepath="//"
    show(0)
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"full-arsenal-motion.blend"))
    if "--solo-escena" not in sys.argv:
        for idx,name in enumerate(SLOTS):
            show(idx)
            for view,camera in (("fps","FPS | reposo"),("general","AV-A | general")):
                scene.camera=bpy.data.objects[camera]
                scene.render.filepath=str(OUT/f"{name}-{view}.png")
                bpy.ops.render.render(write_still=True)
    captions={"umbral":"Umbral · pistola","escopeta":"Sima · escopeta","cuchillo":"Linde · cuchillo","rifle":"Estrato · rifle"}
    rows="".join(f"<tr><th>{captions[key]}</th>"+ "".join(f'<td><a href="{key}-{view}.png"><img src="{key}-{view}.png" alt="{captions[key]}"></a></td>' for view in ("fps","general"))+"</tr>" for key in SLOTS)
    (OUT/"index.html").write_text(
        "<!doctype html><html lang='es'><meta charset='utf-8'><title>Arsenal Ascension</title>"
        "<style>body{font:16px system-ui;background:#18212a;color:#eef;margin:2rem}img{width:100%}td{width:43%}a{color:#9cd}</style>"
        "<h1>Arsenal Ascension</h1><p>Composiciones en Blender para revisión.</p>"
        f"<table><tr><th>Modelo</th><th>Primera persona</th><th>General</th></tr>{rows}</table>"
        "<p><a href='inventario.json'>Inventario</a> · <a href='clips.json'>Clips</a></p></html>",encoding="utf-8")


bpy.ops.wm.open_mainfile(filepath=str(ROOT/"assets/source/viewmodels/anatomical-deformation-refinement.blend"))
hand_stats=asset_hands()
(OUT/"anatomia.json").write_text(json.dumps(hand_stats,ensure_ascii=False,indent=2),encoding="utf-8")
composition()

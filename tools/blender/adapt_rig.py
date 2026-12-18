"""Retarget the 18-joint layout to the AR-B quad cage in Blender."""
import json
import math
from pathlib import Path
import sys
from time import perf_counter_ns

import bpy
from mathutils import Vector

sys.path.insert(0,str(Path(__file__).resolve().parent))
from refine_surface import OUT, capture

hand=bpy.data.objects["Founder hand | editable cage"]
paths={
    "thumb":[(-.216,.115,-.006),(-.325,.216,-.043),(-.441,.334,-.068),(-.532,.447,-.129)],
    "index":[(-.181,.435,.008),(-.189,.662,-.017),(-.194,.806,-.063),(-.199,.942,-.105)],
    "middle":[(-.047,.453,.009),(-.050,.720,-.020),(-.051,.898,-.063),(-.051,1.035,-.116)],
    "ring":[(.084,.453,.007),(.088,.703,-.022),(.090,.855,-.076),(.092,1.00,-.14)],
    "little":[(.216,.434,.004),(.222,.617,-.027),(.230,.712,-.068),(.235,.856,-.15)],
}
arms=bpy.data.armatures.new("Founder 18-joint skeleton")
rig=bpy.data.objects.new("Founder rig",arms)
bpy.context.collection.objects.link(rig)
rig.show_in_front=True
bpy.context.view_layer.objects.active=rig
rig.select_set(True)
hand.select_set(False)
bpy.ops.object.mode_set(mode="EDIT")
def bone(name,head,tail,parent=None):
    b=arms.edit_bones.new(name)
    b.head=head
    b.tail=tail
    b.align_roll(Vector((0,0,1)))
    if parent:
        b.parent=arms.edit_bones[parent]
        b.use_connect=(b.head-b.parent.tail).length<1e-5
bone("forearm",(0,-.96,0),(0,-.17,0))
bone("wrist",(0,-.17,0),(0,.02,0),"forearm")
bone("palm",(0,.02,0),(0,.40,0),"wrist")
for name,coords in paths.items():
    for i,(a,b) in enumerate(zip(coords,coords[1:])):
        bone(f"{name}.{i}",a,b,"palm" if i==0 else f"{name}.{i-1}")
bpy.ops.object.mode_set(mode="OBJECT")
assert len(arms.bones)==18
groups={b.name:hand.vertex_groups.new(name=b.name) for b in arms.bones}
chain={name:tuple(map(Vector,values)) for name,values in paths.items()}

def smooth(x):
    x=min(1.,max(0.,x))
    return x*x*(3-2*x)

def nearest_segment(p,a,b):
    delta=b-a
    t=min(1.,max(0.,(p-a).dot(delta)/delta.length_squared))
    return (p-a-t*delta).length,t

def vertex_weights(p):
    scores=[]
    for name,coords in chain.items():
        distance,level,t=min((d,i,t) for i,(a,b) in enumerate(zip(coords,coords[1:]))
                            for d,t in [nearest_segment(p,a,b)])
        root=coords[0]
        along=(p-root).dot((coords[1]-root).normalized())
        strength=smooth((along+.043)/.107)*smooth((.143-distance)/.075)
        scores.append((strength*math.exp(-distance*distance/.0022),strength,name,level,t))
    scores.sort(reverse=True)
    score,strength,name,level,t=scores[0]
    wrist=smooth((p.y+.31)/.30)
    palm=smooth((p.y+.10)/.28)
    values={"forearm":(1-wrist)*(1-strength),"wrist":wrist*(1-palm)*(1-strength),"palm":wrist*palm*(1-strength)}
    if score>0:
        # Average adjacent transforms near each hinge, concentrating the weight
        # on the current phalanx through the center of its length.
        influences=[
            (("palm" if level==0 else f"{name}.{level-1}"), .5*(1-smooth(t/.47))),
            ((f"{name}.{level+1}" if level<2 else f"{name}.{level}"), .5*smooth((t-.53)/.47)),
        ]
        influences.append((f"{name}.{level}",1-sum(w for _,w in influences)))
        for key,value in influences:
            values[key]=values.get(key,0)+strength*value
    chosen=sorted(((w,g) for g,w in values.items() if w>1e-5),reverse=True)[:4]
    total=sum(w for w,g in chosen)
    return [(g,w/total) for w,g in chosen]

maximum=0
for v in hand.data.vertices:
    weights=vertex_weights(v.co)
    assert abs(sum(w for _,w in weights)-1)<1e-6
    maximum=max(maximum,len(weights))
    for name,weight in weights:
        groups[name].add([v.index],weight,"REPLACE")

modifier=hand.modifiers.new("Founder skin | preserve volume","ARMATURE")
modifier.object=rig
modifier.use_deform_preserve_volume=True
# Deform the cage before evaluating its subdivision.
hand.modifiers.move(len(hand.modifiers)-1,0)
for b in rig.pose.bones:
    b.rotation_mode="XYZ"

def configuration(curl, wrist=0., thumb=None, only=None):
    motion={"wrist":(wrist,0,0)}
    for name in paths:
        amount=(curl if thumb is None else thumb) if name=="thumb" else (curl if only in (None,name) else 0.)
        coefficients=(.47,.51,.30) if name=="thumb" else (.95,1.13,.58)
        for i,coefficient in enumerate(coefficients):
            opposition = -.54*amount if name=="thumb" and i==0 else 0.
            motion[f"{name}.{i}"]=(-amount*coefficient,0,opposition)
    return motion

poses=[
    ("abierta",configuration(0.)),
    ("relajada",configuration(.20,-.12,.18)),
    ("flexion-parcial",configuration(.45,-.05,.31)),
    ("puno",configuration(.91,.09,.60)),
    ("muneca",configuration(.18,.42,.20)),
    ("indice",configuration(.77,0.,.14,only="index")),
    ("sujecion",configuration(.63,-.08,.44)),
]

def apply(pose, frame=None):
    for bone in rig.pose.bones:
        bone.rotation_euler=pose.get(bone.name,(0.,0.,0.))
        if frame is not None:
            bone.keyframe_insert(data_path="rotation_euler",frame=frame,group=bone.name)
    bpy.context.view_layer.update()

scene=bpy.context.scene
scene.frame_start=1
scene.frame_end=49
for frame,pose in [(1,poses[0][1]),(13,poses[1][1]),(25,poses[2][1]),(37,poses[3][1]),(49,poses[0][1])]:
    apply(pose,frame)
scene.frame_set(1)
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"founder-hand-rig.blend"),compress=True)

deps=bpy.context.evaluated_depsgraph_get()
def coords():
    evaluated=hand.evaluated_get(deps)
    mesh=evaluated.to_mesh()
    result=[v.co.copy() for v in mesh.vertices]
    evaluated.to_mesh_clear()
    return result

before=coords()
times=[]
for frame in range(2,48):
    start=perf_counter_ns()
    scene.frame_set(frame)
    trial=coords()
    times.append((perf_counter_ns()-start)/1e6)
    assert len(trial)==len(before) and all(math.isfinite(x) for v in trial for x in v)
times.sort()
metrics={"control_vertices":len(hand.data.vertices),"evaluated_vertices":len(before),
         "joints":len(arms.bones),"max_influences":maximum,
         "blender_pose_deformation_extraction_p95_ms":times[math.ceil(.95*len(times))-1]}
(OUT/"rig-metrics.json").write_text(json.dumps(metrics,indent=2),encoding="utf-8")
scene.frame_set(1)
capture("ar-d-matched-dorso",(-.15,.12,4))
capture("ar-d-matched-palma",(-.08,.15,-4))
for frame in [1,13,25,31,37]:
    scene.frame_set(frame)
    capture(f"ar-d-seq-{frame:02}",(-1.6,-.6,4.0),(0,.05,0),2.5)
# Render individual poses without changing the saved review action.
rig.animation_data.action=None
for name,pose in poses:
    apply(pose)
    view=(1.4,-1,-4) if name=="sujecion" else (-1.6,-.6,4)
    capture("ar-d-"+name,view,(0,.05,0),2.5)
print(metrics)

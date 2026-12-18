"""Author a connected quad cage and render a Blender-only art review."""
import argparse
import json
import math
from pathlib import Path
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

args = argparse.ArgumentParser()
args.add_argument("output", type=Path)
args.add_argument("--render", action="store_true")
options = args.parse_args(sys.argv[sys.argv.index("--") + 1:])
out = options.output.resolve()
out.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)

vertices, faces = [], []
def point(x, y, z):
    vertices.append((x, y, z))
    return len(vertices)-1

def bridge(low, high, skip=()):
    for i in range(len(low)):
        if i not in skip:
            j = (i+1) % len(low)
            faces.append((low[i],low[j],high[j],high[i]))

# y, lateral drift, half width, dorsal thickness, palmar thickness.
# Narrow wrist and slight forearm asymmetry, with palm fullness at the thumb base.
profiles = [
    (-1.00,-.025,.198,.115,.104),(-.89,-.019,.206,.12,.117),
    (-.61,-.013,.183,.111,.119),(-.39,-.004,.151,.097,.104),
    (-.21,.007,.126,.078,.083),(-.11,.009,.134,.081,.086),
    (.005,.010,.172,.087,.099),(.135,.013,.220,.099,.120),
    (.265,.012,.256,.105,.133),(.375,.014,.271,.110,.102),
    (.460,.018,.270,.101,.078),
]
rings = []
for n,(y,center,width,dorsal,palmar) in enumerate(profiles):
    def side(i, sign):
        t=(i-4)/4
        curve=math.sqrt(max(0,1-t*t))
        arch=-.063*abs(t)**1.6 if n == len(profiles)-1 else 0
        pad = (.030*math.exp(-12*(t+.52)**2) + .014*math.exp(-13*(t-.72)**2)) if 7<=n<=9 else 0
        knuckle = (.022 if i in (1,3,5,7) else 0) if n>=9 else 0
        z = (dorsal*curve+knuckle+.023) if sign>0 else -(palmar*curve+pad+.023)
        return point(center+width*t,y+arch,z)
    front=[side(i,1) for i in range(9)]
    back=[side(i,-1) for i in reversed(range(9))]
    right=point(center+width+.013,y,0)
    left=point(center-width-.013,y,0)
    if n == len(profiles)-1:
        # Portal edges at the top inherit this arch as well.
        for v in [right,left]:
            x,y,z=vertices[v]
            vertices[v]=(x,y-.063,z)
    rings.append(front+[right]+back+[left])
for i,(a,b) in enumerate(zip(rings,rings[1:])):
    bridge(a,b,(18,19) if i in (6,7) else ())
faces.append(tuple(reversed(rings[0])))

def branch(portal, axis_width, axis_depth, sections, branch_angles=None):
    low=portal
    for center,rx,rz in sections:
        ring=[]
        angles=branch_angles or [math.radians(135-i*45) for i in range(len(portal))]
        for angle in angles:
            pos=(Vector(center)+axis_width*(rx*math.cos(angle))+axis_depth*(rz*math.sin(angle)))
            ring.append(point(*pos))
        bridge(low,ring)
        low=ring
    faces.append(tuple(low))

top=rings[-1]
sides=[top[19]]
for i in (2,4,6):
    p=(Vector(vertices[top[i]])+Vector(vertices[top[18-i]]))/2
    sides.append(point(*p))
sides.append(top[9])
for digit,(length,knuckle,radius,drift,curl) in enumerate([
    (.50,.72,.073,-.014,.115),(.585,.76,.075,-.004,.124),
    (.552,.73,.070,.008,.147),(.428,.64,.061,.019,.164),
]):
    k=2*digit
    mouth=top[k:k+3]+[sides[digit+1], top[18-k-2],top[18-k-1],top[18-k],sides[digit]]
    x,y,z=vertices[top[k+1]]
    stations=[(.13,1.02),(.34,.92),(.46,1.),(.61,.83),(knuckle,.91),(.90,.77),(.97,.61),(1.0,.32)]
    sections=[((x+drift*t,y+length*t,.006-curl*t*t),radius*scale,radius*scale*.79) for t,scale in stations]
    # Current ring starts at left-dorsal, proceeds toward right-dorsal.
    branch(mouth,Vector((1,0,0)),Vector((0,0,1)),sections)

a,b,c=rings[6:9]
thumb=[a[18],a[19],a[0],b[0],c[0],c[19],c[18],b[18]]
across=Vector((.72,.69,0)).normalized()
toward=Vector((0,0,1))
middle=sum((Vector(vertices[i]) for i in thumb),Vector())/len(thumb)
angles=[math.atan2((Vector(vertices[i])-middle).dot(toward),(Vector(vertices[i])-middle).dot(across)) for i in thumb]
sections=[
    ((-.235,.147,-.025),.115,.102),((-.320,.209,-.046),.104,.087),
    ((-.413,.294,-.058),.093,.074),((-.470,.365,-.071),.084,.069),
    ((-.490,.408,-.113),.074,.061),((-.515,.429,-.129),.061,.051),
    ((-.535,.444,-.145),.030,.034),
]
branch(thumb,across,toward,sections,angles)

data=bpy.data.meshes.new("Single connected quad cage")
data.from_pydata(vertices,[],faces)
assert not data.validate(verbose=True)
data.update()
bm=bmesh.new()
bm.from_mesh(data)
bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_edges], context="VERTS")
assert all(edge.is_manifold for edge in bm.edges)
pending=[next(iter(bm.verts))]
seen=set()
while pending:
    v=pending.pop()
    if v in seen:
        continue
    seen.add(v)
    pending.extend(edge.other_vert(v) for edge in v.link_edges)
assert len(seen)==len(bm.verts)
bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
bm.to_mesh(data)
bm.free()

hand=bpy.data.objects.new("Founder hand | editable cage",data)
bpy.context.collection.objects.link(hand)
for polygon in data.polygons:
    polygon.use_smooth=True
sub=hand.modifiers.new("Review subdivision", "SUBSURF")
sub.levels=1
sub.render_levels=1
mat=bpy.data.materials.new("Neutral anatomy review clay")
mat.diffuse_color=(.41,.22,.14,1)
mat.use_nodes=True
shader=mat.node_tree.nodes.get("Principled BSDF")
shader.inputs["Base Color"].default_value=mat.diffuse_color
shader.inputs["Roughness"].default_value=.72
data.materials.append(mat)
bpy.context.view_layer.objects.active=hand
hand.select_set(True)

scene=bpy.context.scene
scene.render.engine="CYCLES"
scene.cycles.device="CPU"
scene.cycles.samples=12
scene.cycles.use_denoising=True
scene.render.resolution_x=600
scene.render.resolution_y=680
scene.render.resolution_percentage=100
scene.render.image_settings.file_format="PNG"
scene.world=bpy.data.worlds.new("Review ambient")
scene.world.color=(.16,.16,.16)
camdata=bpy.data.cameras.new("Anatomy review")
cam=bpy.data.objects.new("Anatomy review",camdata)
scene.collection.objects.link(cam)
scene.camera=cam
camdata.type="ORTHO"
camdata.ortho_scale=2.5
def target(obj, at=(0,0,0)):
    backward=(obj.location-Vector(at)).normalized()
    right=Vector((0,1,0)).cross(backward).normalized()
    up=backward.cross(right)
    obj.rotation_euler=Matrix((right,up,backward)).transposed().to_euler()

for name,pos,power,scale in [
    ("Soft key",(-2,2,4),260,3.5),("Fill",(3,-1,-4),180,4),("Rim",(2,3,1),140,3),
]:
    light=bpy.data.lights.new(name,"AREA")
    light.energy=power
    light.shape="DISK"
    light.size=scale
    obj=bpy.data.objects.new(name,light)
    scene.collection.objects.link(obj)
    obj.location=pos
    target(obj)

views={"dorso":(-.15,.12,4),"palma":(-.08,.15,-4),"perfil":(4,.10,.18),"escorzo":(-2,-3,2.7)}
cam.location=views["dorso"]
target(cam)
deps=bpy.context.evaluated_depsgraph_get()
evaluated=hand.evaluated_get(deps).to_mesh()
evaluated.calc_loop_triangles()
metrics={"cage_vertices":len(data.vertices),"cage_faces":len(data.polygons),
         "evaluated_vertices":len(evaluated.vertices),"evaluated_triangles":len(evaluated.loop_triangles)}
hand.evaluated_get(deps).to_mesh_clear()
(out/"mesh-metrics.json").write_text(json.dumps(metrics,indent=2),encoding="utf-8")
bpy.ops.wm.save_as_mainfile(filepath=str(out/"founder-hand-review.blend"),compress=True)
if options.render:
    for name,pos in views.items():
        cam.location=pos
        target(cam)
        scene.render.filepath=str(out/("blender-"+name+".png"))
        bpy.ops.render.render(write_still=True)
print(metrics)

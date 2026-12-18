"""Surface review on the AR-B cage. Procedural detail uses bind coordinates."""
import math
from pathlib import Path
import sys

import bpy
from mathutils import Vector

OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
HAND = bpy.data.objects["Founder hand | editable cage"]
MESH = HAND.data

# Distal nail regions, in bind coordinates. A dorsal gate leaves fingertips and palms intact.
TIPS = [
    (-.518,.425,-.105,.036,.043),
    (-.207,.845,-.058,.034,.057),
    (-.048,.963,-.060,.033,.066),
    (.093,.925,-.078,.033,.061),
    (.237,.793,-.094,.028,.048),
]

def bell(value, center, width):
    return math.exp(-((value-center)/width)**2)

def capture(name, location, focus=(0,0,0), scale=2.5):
    scene = bpy.context.scene
    camera = scene.camera
    camera.location = location
    axis = (camera.location-Vector(focus)).normalized()
    right = Vector((0,1,0)).cross(axis).normalized()
    from mathutils import Matrix
    camera.rotation_euler = Matrix((right,axis.cross(right),axis)).transposed().to_euler()
    camera.data.ortho_scale = scale
    scene.render.filepath = str(OUT/(name+".png"))
    bpy.ops.render.render(write_still=True)

def apply_surface():
    rest = MESH.attributes.new("surface_bind", "FLOAT_VECTOR", "POINT")
    for vertex in MESH.vertices:
        x,y,z = vertex.co
        if z > 0.025:
            crest = sum(bell(x,c,.059) * bell(y,.446,.067) for c in (-.182,-.047,.087,.214))
            tendon = sum(bell(x,c,.025) * bell(y,.20,.20) for c in (-.13,-.045,.07))
            vertex.co.z += .014*crest + .004*tendon
        elif z < -.025:
            vertex.co.z -= .022*bell(x,-.124,.10)*bell(y,.137,.125)
        vertex.co.x += .009*bell(y,-.24,.11)*math.tanh(18*x)
        vertex.co.z += math.copysign(.008*bell(y,-.53,.23)*bell(x,-.04,.13),z)
        rest.data[vertex.index].vector = vertex.co
    MESH.update()
    material = bpy.data.materials.new("Founder | procedural skin study")
    material.use_nodes = True
    graph = material.node_tree
    nodes, links = graph.nodes, graph.links
    nodes.clear()
    def node(kind,label):
        item=nodes.new(kind)
        item.label=label
        return item
    def feed(socket,value):
        if isinstance(value,bpy.types.NodeSocket):
            links.new(value,socket)
        else:
            socket.default_value=value
    def calc(op,a,b=0.):
        m=node("ShaderNodeMath",op)
        m.operation=op
        feed(m.inputs[0],a)
        feed(m.inputs[1],b)
        return m.outputs[0]
    def mix(f,a,b,label):
        m=node("ShaderNodeMixRGB",label)
        feed(m.inputs[0],f)
        feed(m.inputs[1],a)
        feed(m.inputs[2],b)
        return m.outputs[0]
    def scale(a,b):
        return calc("MULTIPLY",a,b)
    def subtract(a,b):
        return calc("SUBTRACT",a,b)
    def clipped(x):
        return calc("MINIMUM",calc("MAXIMUM",x),1.)
    def square(x):
        return scale(x,x)
    vector=node("ShaderNodeAttribute","Rest-space coordinates")
    vector.attribute_name="surface_bind"
    xyz=node("ShaderNodeSeparateXYZ","Bind axes")
    feed(xyz.inputs[0],vector.outputs["Vector"])
    x,y,z=xyz.outputs
    palm=clipped(scale(subtract(-.014,z),36.))
    tone=mix(palm,(.40,.188,.116,1),(.54,.25,.19,1),"Dorsal and palmar tones")
    noise=node("ShaderNodeTexNoise","Subtle melanin variation")
    feed(noise.inputs["Vector"],vector.outputs["Vector"])
    noise.inputs["Scale"].default_value=36
    tone=mix(scale(noise.outputs["Fac"],.11),tone,(.53,.29,.216,1),"Mottling")
    cap=0.
    for px,py,pz,rx,ry in TIPS:
        ellipse=calc("ADD",square(scale(subtract(x,px),1/rx)),square(scale(subtract(y,py),1/ry)))
        mask=clipped(scale(subtract(1.,ellipse),4.))
        gate=clipped(scale(subtract(z,pz),70.))
        cap=calc("MAXIMUM",cap,scale(mask,gate))
    tone=mix(cap,tone,(.50,.29,.245,1),"Nail plates")
    crease=0.
    for y0, bend in [(.17,.45),(.28,-.64),(.34,.20)]:
        curve=calc("ADD",y0,scale(square(subtract(x,.055)),bend))
        line=clipped(subtract(1.,scale(calc("ABSOLUTE",subtract(y,curve)),124.)))
        crease=calc("MAXIMUM",crease,line)
    crease=scale(scale(crease,palm),scale(clipped(scale(subtract(y,.02),9.)),clipped(scale(subtract(.22,calc("ABSOLUTE",x)),14.))))
    tone=mix(scale(crease,.20),tone,(.27,.103,.074,1),"Palm folds")
    bump=node("ShaderNodeBump","Subtle, procedural surface relief")
    bump.invert=True
    bump.inputs["Strength"].default_value=.24
    bump.inputs["Distance"].default_value=.011
    feed(bump.inputs["Height"],crease)
    shader=node("ShaderNodeBsdfPrincipled","Skin and nails")
    feed(shader.inputs["Base Color"],tone)
    feed(shader.inputs["Roughness"],subtract(.64,scale(cap,.22)))
    feed(shader.inputs["Normal"],bump.outputs["Normal"])
    output=node("ShaderNodeOutputMaterial","Surface")
    feed(output.inputs["Surface"],shader.outputs["BSDF"])
    MESH.materials.clear()
    MESH.materials.append(material)

if __name__ == "__main__":
    apply_surface()
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"founder-hand-surface.blend"),compress=True)
    for name, position, at, scale in [
        ("dorso",(-.15,.12,4),(0,0,0),2.5),
        ("palma",(-.08,.15,-4),(0,0,0),2.5),
        ("detalle-dedos",(-.17,.65,4),(0,.65,0),1.06),
        ("detalle-palma",(-.1,.22,-4),(0,.18,0),1.02),
        ("muneca-antebrazo",(1.9,-.45,4),(0,-.45,0),1.33),
    ]:
        capture("ar-c-"+name,position,at,scale)

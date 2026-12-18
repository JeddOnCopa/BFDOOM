"""Render the historical D–E mesh with the AR-B review camera and clay."""
from pathlib import Path
import struct
import sys

import bpy

sys.path.insert(0,str(Path(__file__).resolve().parent))
from refine_surface import capture

hand=bpy.data.objects["Founder hand | editable cage"]
capture("ar-b-matched-dorso",(-.15,.12,4))
capture("ar-b-matched-palma",(-.08,.15,-4))
data=(Path(__file__).resolve().parents[2]/"bfsdl/assets/founder-hand.mesh").read_bytes()
magic, vertices, faces=struct.unpack_from("<4sII",data)
assert magic==b"AWM1"
coords=[struct.unpack_from("<3f",data,12+i*24) for i in range(vertices)]
tris=[struct.unpack_from("<3H",data,12+24*vertices+i*6) for i in range(faces)]
mesh=bpy.data.meshes.new("D-E historical mesh")
mesh.from_pydata(coords,[],tris)
mesh.update()
mesh.materials.append(hand.data.materials[0])
for polygon in mesh.polygons:
    polygon.use_smooth=True
ref=bpy.data.objects.new("D-E comparison only",mesh)
bpy.context.collection.objects.link(ref)
hand.hide_render=True
capture("de-matched-dorso",(-.15,.12,4))
capture("de-matched-palma",(-.08,.15,-4))

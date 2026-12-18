"""Background installation smoke test for the asset pipeline."""
import bpy
import json

bpy.ops.wm.read_factory_settings(use_empty=True)
mesh = bpy.data.meshes.new("pipeline triangle")
mesh.from_pydata([(0, 0, 0), (1, 0, 0), (0, 1, 0)], [], [(0, 1, 2)])
mesh.update()
assert len(mesh.polygons) == 1
print(json.dumps({"blender": bpy.app.version_string, "geometry": "ok"}))

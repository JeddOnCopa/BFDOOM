"""Export only the selected review mesh from the saved Blender source."""
import bpy
from pathlib import Path
import sys

output=Path(sys.argv[sys.argv.index("--")+1]).resolve()
assert output.suffix.lower()==".glb"
hand=bpy.data.objects["Founder hand | editable cage"]
bpy.ops.object.select_all(action="DESELECT")
hand.select_set(True)
bpy.context.view_layer.objects.active=hand
bpy.ops.export_scene.gltf(filepath=str(output), export_format="GLB", use_selection=True,
                         export_apply=True, export_animations=False, export_yup=True)
assert output.read_bytes()[:4]==b"glTF"

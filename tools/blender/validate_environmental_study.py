"""Round-trip an EA-I GLB and verify that its modular asset collection is loadable."""
import json
from pathlib import Path
import sys

import bpy


def main(root):
    inventory = json.loads((root / "inventario.json").read_text(encoding="utf-8"))
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(root / "industrial-study-01.glb"))
    objects = [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]
    assert len(objects) == inventory["objetos_colocados"]
    meshes = {obj.data for obj in objects}
    assert len(meshes) == inventory["mallas_compartidas"]
    for mesh in meshes:
        mesh.calc_loop_triangles()
        assert mesh.uv_layers.active is not None and all(mesh.materials)
    triangles = sum(len(obj.data.loop_triangles) for obj in objects)
    assert triangles == inventory["triangulos"]
    world_points = [obj.matrix_world @ vertex.co for obj in objects for vertex in obj.data.vertices]
    bounds = [[bound(point[axis] for point in world_points) for axis in range(3)]
              for bound in (min, max)]
    expected = [[-11.3, -7.3, -.44], [11.3, 16.8, 7.3]]
    assert all(abs(a-b) < 1e-4 for row, target in zip(bounds, expected) for a,b in zip(row,target))
    colors = {
        tuple(round(channel, 4) for channel in mat.node_tree.nodes.get("Principled BSDF")
              .inputs["Base Color"].default_value[:3])
        for data in meshes for mat in data.materials
    }
    assert len(colors) == len(inventory["materiales_blender"])
    with bpy.data.libraries.load(str(root / "biblioteca-modular.blend")) as (available, loaded):
        assert "Biblioteca modular EA-I" in available.collections
        loaded.collections = ["Biblioteca modular EA-I"]
    library = loaded.collections[0]
    assert len(library.children) == 12
    assert len(library.all_objects) == len(meshes)
    assert all(obj.asset_data is not None for obj in library.all_objects)
    print(f"GLB round-trip: {len(objects)} nodos, {len(meshes)} mallas, {triangles} triángulos, {len(colors)} materiales")
    print(f"Límites Z arriba: {bounds}. Biblioteca: {len(library.children)} familias editables.")


if __name__ == "__main__":
    main(Path(sys.argv[sys.argv.index("--") + 1]).resolve())

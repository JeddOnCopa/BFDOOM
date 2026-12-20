"""AV-C.1: audit and standalone anatomical posing in Blender."""
import json
from pathlib import Path
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[2]
ARGS = sys.argv[sys.argv.index("--")+1:]
OUT = Path(ARGS[0]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
SOURCE = ROOT/"assets/source/viewmodels/arsenal-art-foundation.blend"
DIGITS = ("thumb","index","middle","ring","little")
REGIONS = ("wrist","palm",*DIGITS)
REVISED_FLEX = [.82,1.27,.32]


def evaluated(mesh):
    deps = bpy.context.evaluated_depsgraph_get()
    obj = mesh.evaluated_get(deps)
    data = obj.to_mesh()
    try:
        co = np.asarray([tuple(v.co) for v in data.vertices])
        edges = np.asarray([tuple(edge.vertices) for edge in data.edges])
        faces = [tuple(p.vertices) for p in data.polygons]
        labels = []
        for v in data.vertices:
            weights = {}
            for g in v.groups:
                name = mesh.vertex_groups[g.group].name.split(".")[0]
                weights[name] = weights.get(name,0.) + g.weight
            labels.append(max(weights,key=weights.get) if weights else "none")
        return co,edges,faces,labels
    finally:
        obj.to_mesh_clear()


def audit_structure(mesh, rig):
    bones = []
    for bone in rig.data.bones:
        axes = bone.matrix_local.to_3x3()
        orthogonality = max(abs(axes.col[i].dot(axes.col[j])) for i in range(3) for j in range(i))
        bones.append({"hueso": bone.name, "padre": bone.parent.name if bone.parent else None,
                      "pivote": list(bone.head_local), "punta": list(bone.tail_local),
                      "eje_X": list(axes.col[0]), "eje_Y": list(axes.col[1]), "eje_Z": list(axes.col[2]),
                      "error_ortogonal": orthogonality,
                      "salto_pivote": (bone.head_local-bone.parent.tail_local).length if bone.parent else 0})
    influences = [len([g for g in v.groups if g.weight > 1e-6]) for v in mesh.data.vertices]
    weight_error = max(abs(sum(g.weight for g in v.groups)-1) for v in mesh.data.vertices)
    cross_digit = sum(len({mesh.vertex_groups[g.group].name.split(".")[0]
                          for g in v.groups if g.weight > .025 and "." in mesh.vertex_groups[g.group].name}) > 1
                      for v in mesh.data.vertices)
    preserve = next(m.use_deform_preserve_volume for m in mesh.modifiers if m.type=="ARMATURE")
    return {"articulaciones": bones,"error_peso_máximo": weight_error,
            "influencias_máximas":max(influences),
            "distribución_influencias":{str(n):influences.count(n) for n in sorted(set(influences))},
            "vértices_multidedo":cross_digit,"conservación_volumen":preserve,
            "vértices_jaula":len(influences)}


def neutral():
    return {"muñeca":0.,"thumb":0., "index":0., "middle":0., "ring":0., "little":0., "oposición":0.}


def pose(curl=0., wrist=0., thumb=None, oppose=0., only=None, stretch=None):
    result = neutral()
    result["muñeca"] = wrist
    result["oposición"] = oppose
    for digit in DIGITS:
        result[digit] = curl if only is None or digit == only else 0.
    if thumb is not None:
        result["thumb"] = thumb
    if stretch:
        result[stretch] = 0.
    return result


POSES = {
    "abierta":pose(),
    "relajada":pose(.22, -.08,.13,.12),
    "parcial":pose(.49,-.04,.32,.25),
    "puno":pose(.91,.05,.55,.42),
    "indice":pose(.60,0.,.19,.14,stretch="index"),
    "pulgar":pose(.08,0.,.51,.69),
    "muneca-flex":pose(.12,.55,.13,.1),
    "muneca-ext":pose(.12,-.55,.13,.1),
}
POSE_NAMES = {
    "abierta":"Abierta", "relajada":"Relajada", "parcial":"Flexión parcial", "puno":"Puño cerrado",
    "indice":"Extensión individual del índice", "pulgar":"Oposición del pulgar",
    "muneca-flex":"Flexión de muñeca", "muneca-ext":"Extensión de muñeca",
}


# The catalogue shows the index example. The scene also exposes each other
# digit individually as a Pose Action, with the remaining digits flexed.
for key, digit, label in (
    ("ext-thumb", "thumb", "Extensión individual del pulgar"),
    ("ext-middle", "middle", "Extensión individual del medio"),
    ("ext-ring", "ring", "Extensión individual del anular"),
    ("ext-little", "little", "Extensión individual del meñique"),
):
    POSES[key] = pose(.60, thumb=.19, oppose=.14, stretch=digit)
    if digit == "thumb":
        POSES[key]["oposición"] = 0.
    POSE_NAMES[key] = label


def channels(rig, values, revised=False):
    for bone in rig.pose.bones:
        rotation = (0.,0.,0.)
        if bone.name == "wrist":
            angle = values["muñeca"]
            rotation = (angle,0.,0.)
        elif "." in bone.name:
            digit, joint = bone.name.split(".")
            j = int(joint)
            if digit == "thumb":
                opposition = values["oposición"]
                rotation = (-values[digit]*[.47,.51,.30][j],0.,-opposition*(.77 if revised else 1.) if j==0 else 0.)
            else:
                amount = values[digit]
                coefficients = (REVISED_FLEX if revised else [.95,1.13,.58])
                rotation = (-amount*coefficients[j],0.,0.)
        bone.rotation_mode = "XYZ"
        bone.rotation_euler = rotation
    bpy.context.view_layer.update()


def finger_overlaps(co,faces,labels):
    # Test disjoint digit regions. Faces that span the palm/knuckle boundaries
    # are left out so connected webbing does not look like an intersection.
    trees = {}
    for digit in DIGITS:
        region = [face for face in faces if all(labels[index]==digit for index in face)]
        if region:
            trees[digit] = BVHTree.FromPolygons(co.tolist(), region)
    return {f"{a}/{b}":len(trees[a].overlap(trees[b])) for i,a in enumerate(trees)
            for b in list(trees)[i+1:] if trees[a].overlap(trees[b])}


def volume_ratio(rest, current, faces):
    counts = {}
    for face in faces:
        for a,b in zip(face,face[1:]+face[:1]):
            key = tuple(sorted((a,b)))
            counts[key] = counts.get(key,0)+1
    if any(count!=2 for count in counts.values()):
        return None
    triangles = np.array([(face[0],face[i],face[i+1]) for face in faces
                          for i in range(1,len(face)-1)])
    def volume(points):
        a,b,c = (points[triangles[:,i]] for i in range(3))
        return abs(float(np.einsum("ij,ij->",a,np.cross(b,c))))/6
    return round(volume(current)/volume(rest),6)


def deformation(rest, current):
    co, edges, _, labels = rest
    deformed, current_edges, faces, _ = current
    assert np.array_equal(edges,current_edges) and np.isfinite(deformed).all()
    length = lambda p: np.linalg.norm(p[edges[:,0]]-p[edges[:,1]],axis=1)
    before = length(co)
    ratios = length(deformed)/np.maximum(before,1e-7)
    result = {}
    for region in REGIONS:
        mask = np.asarray([labels[a]==labels[b]==region for a,b in edges]) & (before>1e-5)
        if mask.any():
            values = ratios[mask]
            result[region] = {
                "aristas": int(mask.sum()),
                "p05": round(float(np.quantile(values,.05)),5),
                "p95": round(float(np.quantile(values,.95)),5),
                "fuera_0_65_a_1_35":int(((values<.65)|(values>1.35)).sum()),
            }
    return {"zonas":result,"pares_caras_entre_dedos":finger_overlaps(deformed,faces,labels),
            "volumen_global_relativo":volume_ratio(co,deformed,faces),
            "desplazamiento_máximo":round(float(np.linalg.norm(deformed-co,axis=1).max()),6)}


def benchmark_poses(mesh, rig, revised=False):
    rig.animation_data_clear()
    channels(rig,POSES["abierta"],revised)
    rest = evaluated(mesh)
    report = {}
    for name, values in POSES.items():
        channels(rig,values,revised)
        report[name] = deformation(rest,evaluated(mesh))
    return report


def audit():
    bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
    group = bpy.data.collections["06 | Anatomía original aislada"]
    group.hide_render = group.hide_viewport = False
    mesh = bpy.data.objects["Malla | Original | neutral"]
    rig = bpy.data.objects["Rig | Original | neutral"]
    report = {"estructura":audit_structure(mesh,rig),"deformación":benchmark_poses(mesh,rig)}
    (OUT/"auditoria-rig-original.json").write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding="utf-8")


def collection(scene,name):
    group = bpy.data.collections.new(name)
    scene.collection.children.link(group)
    return group


def copy_pair(scene, source_mesh, source_rig, label, x):
    group = collection(scene,f"AV-C.1 | {label}")
    mesh, rig = source_mesh.copy(), source_rig.copy()
    mesh.data, rig.data = source_mesh.data.copy(), source_rig.data.copy()
    mesh.name,rig.name = f"Malla | {label}",f"Rig | {label}"
    for item in (mesh,rig):
        group.objects.link(item)
        item.parent = None
        item.matrix_parent_inverse = Matrix.Identity(4)
        item.location = (x,0,0)
        item.rotation_euler = (np.pi/2,0,0)
        item.scale = (1,1,1)
        item.hide_set(False)
        item.hide_render = False
        item.animation_data_clear()
    for modifier in mesh.modifiers:
        if modifier.type == "ARMATURE":
            modifier.object = rig
            modifier.show_viewport = modifier.show_render = True
    rig.show_in_front = True
    mesh.color = (.66,.42,.31,1)
    return mesh,rig


def camera(group,name,location,focus,scale):
    data = bpy.data.cameras.new(name)
    data.type, data.ortho_scale = "ORTHO", scale
    obj = bpy.data.objects.new(name,data)
    group.objects.link(obj)
    obj.location = location
    obj.rotation_euler = (Vector(focus)-obj.location).to_track_quat("-Z","Y").to_euler()
    return obj


def clip(rig,revised):
    for frame,key in ((1,"abierta"),(20,"relajada"),(39,"parcial"),(59,"puno"),
                      (74,"parcial"),(96,"abierta")):
        channels(rig,POSES[key],revised)
        for bone in rig.pose.bones:
            bone.keyframe_insert(data_path="rotation_euler",frame=frame,group=bone.name)
    action = rig.animation_data.action
    action.name = f"AV-C.1 | {'Candidata' if revised else 'Original'} | Cierre y apertura"
    for layer in action.layers:
        for strip in layer.strips:
            channelbag = strip.channelbag(rig.animation_data.action_slot)
            if channelbag:
                for curve in channelbag.fcurves:
                    for keyframe in curve.keyframe_points:
                        keyframe.interpolation = "BEZIER"
                        keyframe.handle_left_type = keyframe.handle_right_type = "AUTO_CLAMPED"
    return action


def studio():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    names = ("Malla | Original | neutral","Rig | Original | neutral")
    with bpy.data.libraries.load(str(SOURCE),link=False) as (_,loaded):
        loaded.objects = list(names)
    source_mesh,source_rig = loaded.objects
    assert source_mesh and source_rig
    scene = bpy.context.scene
    old = copy_pair(scene, source_mesh, source_rig, "Original", -.65)
    new = copy_pair(scene, source_mesh, source_rig, "Candidata", .65)
    bpy.data.objects.remove(source_mesh,do_unlink=True)
    if source_rig.name in bpy.data.objects:
        bpy.data.objects.remove(source_rig,do_unlink=True)
    bpy.data.orphans_purge(do_recursive=True)
    assert not any("Umbral" in obj.name or "Pistola" in obj.name for obj in scene.objects)
    bpy.context.view_layer.update()
    old_structure = audit_structure(*old)
    new_structure = audit_structure(*new)
    assert old_structure == new_structure
    report = {"estructura_compartida":new_structure,
              "original":benchmark_poses(*old),
              "candidata":benchmark_poses(*new,revised=True)}
    for pair,revised in ((old,False),(new,True)):
        channels(pair[1],POSES["abierta"],revised)
    np.testing.assert_allclose(evaluated(old[0])[0],evaluated(new[0])[0],rtol=0,atol=2e-6)
    for pair,revised in ((old,False),(new,True)):
        rig = pair[1]
        timeline = clip(rig,revised)
        timeline.use_fake_user = True
        for key, values in POSES.items():
            rig.animation_data_clear()
            channels(rig,values,revised)
            for bone in rig.pose.bones:
                bone.keyframe_insert(data_path="rotation_euler",frame=1,group=bone.name)
            action = rig.animation_data.action
            action.name = f"AV-C.1 | {'Candidata' if revised else 'Original'} | {POSE_NAMES[key]}"
            action.use_fake_user = True
        rig.animation_data.action = timeline
        rig.animation_data.action_slot = timeline.slots[0]

    cameras = collection(scene,"AV-C.1 | Cámaras")
    views = {
        "dorso": camera(cameras,"Dorso",(0,-4.,.18),(0,0,.02),3.68),
        "palma": camera(cameras,"Palma",(0,4.,.18),(0,0,.02),3.68),
        "lateral": camera(cameras,"Lateral oblicua",(2.55,-3.8,.48),(0,0,.02),3.63),
    }
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.world = bpy.data.worlds.new("Fondo neutro")
    scene.world.color = (.095,.095,.095)
    shading = scene.display.shading
    shading.light = "STUDIO"
    shading.color_type = "OBJECT"
    shading.show_cavity = True
    shading.show_shadows = False
    shading.show_specular_highlight = False
    shading.background_type = "WORLD"
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x,scene.render.resolution_y = 960,640
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.fps = 24
    scene.frame_start,scene.frame_end = 1,96
    scene.camera = views["dorso"]
    scene.frame_set(1)
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                area.spaces.active.region_3d.view_perspective = "CAMERA"
    # Inspect every in-between pose at native playback cadence.
    sampled = []
    previous = initial = None
    max_step = 0.
    for frame in range(1,97):
        scene.frame_set(frame)
        current = evaluated(new[0])
        assert np.isfinite(current[0]).all()
        if previous is None:
            initial = current[0]
        else:
            max_step = max(max_step,float(np.linalg.norm(current[0]-previous,axis=1).max()))
        previous = current[0]
        hit = finger_overlaps(current[0],current[2],current[3])
        if hit:
            sampled.append({"frame":frame,"pares":hit})
    np.testing.assert_allclose(initial,previous,rtol=0,atol=2e-6)
    assert max_step > 0
    report["animación"] = {"fotogramas":96,"fps":24,"fotogramas_con_cruces":sampled,
                         "paso_máximo_de_vértice":round(max_step,6)}
    (OUT/"deformaciones.json").write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding="utf-8")

    scene.frame_set(1)
    scene.render.filepath = "//"
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"anatomical-motion-studio.blend"))
    if "--solo-escena" in ARGS:
        return
    poses = (("abierta","dorso"),("abierta","palma"),("relajada","lateral"),("parcial","palma"),
             ("puno","lateral"),("indice","palma"),("pulgar","lateral"),
             ("muneca-flex","lateral"),("muneca-ext","lateral"))
    for mesh,rig in (old,new):
        rig.animation_data_clear()
    for key,view in poses:
        channels(old[1],POSES[key])
        channels(new[1],POSES[key],True)
        scene.camera = views[view]
        scene.render.filepath = str(OUT/f"{key}-{view}.png")
        bpy.ops.render.render(write_still=True)
    # Reload the saved action clips after rendering the inspection stills.
    bpy.ops.wm.open_mainfile(filepath=str(OUT/"anatomical-motion-studio.blend"))
    scene = bpy.context.scene
    scene.camera = bpy.data.objects["Lateral oblicua"]
    scene.render.resolution_x,scene.render.resolution_y = 720,480
    scene.render.image_settings.file_format = "FFMPEG"
    scene.render.ffmpeg.format = "MPEG4"
    scene.render.ffmpeg.codec = "H264"
    scene.render.ffmpeg.audio_codec = "NONE"
    scene.render.use_file_extension = False
    scene.render.filepath = str(OUT/"anatomical-motion.mp4")
    bpy.ops.render.render(animation=True)
    stills = "".join(f'<figure><a href="{key}-{view}.png"><img src="{key}-{view}.png" '
                     f'alt="{POSE_NAMES[key]} · {view}"></a><figcaption>{POSE_NAMES[key]} · {view}</figcaption></figure>'
                     for key,view in poses)
    (OUT/"index.html").write_text(
        "<!doctype html><html lang='es'><meta charset='utf-8'><title>AV-C.1 · Estudio de movimiento</title>"
        "<style>body{background:#131b22;color:#eee;font:16px system-ui;margin:2rem}a{color:#a7ccea}"
        "main{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr))}figure{margin:.5rem}"
        "img,video{width:100%;display:block}video{max-width:720px}</style>"
        "<h1>AV-C.1 · Estudio anatómico</h1>"
        "<p>Original a la izquierda. Candidata a la derecha. En la cámara de palma se invierte el orden visual.</p>"
        "<video controls preload='metadata' src='anatomical-motion.mp4'></video>"
        "<p><a href='anatomical-motion.mp4'>Descargar vídeo</a> · <a href='deformaciones.json'>Mediciones</a> · "
        "<a href='auditoria-rig-original.json'>Auditoría original</a></p>"
        f"<main>{stills}</main></html>", encoding="utf-8")


if __name__ == "__main__":
    if "--audit" in ARGS:
        audit()
    else:
        studio()

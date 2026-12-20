"""AV-C.2: correctivas de flexión reversibles sobre la anatomía aprobada."""
import json
from pathlib import Path
import runpy
import sys

import bpy
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
ARGS = sys.argv[sys.argv.index("--") + 1:]
OUT = Path(ARGS[0]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
SOURCE = ROOT / "assets/source/viewmodels/anatomical-motion-studio.blend"
TOOLS = runpy.run_path(str(Path(__file__).with_name("anatomical_motion_studio.py")))
EVALUATED = TOOLS["evaluated"]
DEFORMATION = TOOLS["deformation"]
DIGITS = ("index", "middle", "ring", "little", "thumb")
KEYS = (("abierta", 1), ("relajada", 20), ("parcial", 39), ("puno", 59), ("retorno", 96))
VIEWS = (("palma", "Palma"), ("lateral", "Lateral oblicua"), ("dorso", "Dorso"))


def duplicate(scene):
    reference = bpy.data.objects["Malla | Candidata"]
    rig = bpy.data.objects["Rig | Candidata"]
    for name in ("Malla | Original", "Rig | Original"):
        bpy.data.objects.remove(bpy.data.objects[name], do_unlink=True)
    reference.name, rig.name = "Malla | AV-C.1", "Rig | AV-C.1"
    reference.location.x = rig.location.x = -.65
    group = bpy.data.collections.new("AV-C.2 | Correctivas editables")
    scene.collection.children.link(group)
    obj, copy_rig = reference.copy(), rig.copy()
    obj.data, copy_rig.data = reference.data.copy(), rig.data.copy()
    obj.name, copy_rig.name = "Malla | AV-C.2", "Rig | AV-C.2"
    for item in (obj, copy_rig):
        group.objects.link(item)
        item.location.x = .65
    copy_rig.animation_data.action = rig.animation_data.action.copy()
    copy_rig.animation_data.action.name = "AV-C.2 | Corrección | Cierre y apertura"
    for modifier in obj.modifiers:
        if modifier.type == "ARMATURE":
            modifier.object = copy_rig
            assert modifier.use_deform_preserve_volume
    return (reference, rig), (obj, copy_rig)


def driver_for(shape, rig, bone):
    curve = shape.driver_add("value")
    driver = curve.driver
    driver.type = "SCRIPTED"
    source = driver.variables.new()
    source.name = "flex"
    source.type = "SINGLE_PROP"
    source.targets[0].id = rig
    source.targets[0].data_path = f'pose.bones["{bone}"].rotation_euler.x'
    u = "min(1,max(0,(-flex-0.14)/0.58))"
    driver.expression = f"{u}*{u}*(3-2*{u})"


def corrective_keys(obj, rig, factor=1.):
    """Crea volumen localizado en dorso y costados de las bisagras."""
    obj.shape_key_add(name="Base AV-C.1")
    group_names = [group.name for group in obj.vertex_groups]
    edited = {}
    for digit in DIGITS:
        levels = (1,) if digit == "thumb" else (1, 2)
        for level in levels:
            bone = rig.data.bones[f"{digit}.{level}"]
            name = f"AV-C.2 | {digit}.{level}"
            shape = obj.shape_key_add(name=name)
            cross, along, dorsal = (bone.matrix_local.to_3x3().col[i] for i in range(3))
            span = min(bone.length, bone.parent.length)
            affected = 0
            for vertex, target in zip(obj.data.vertices, shape.data):
                influence = sum(group.weight for group in vertex.groups
                                if group_names[group.group].startswith(digit + "."))
                if influence < .18:
                    continue
                rel = vertex.co - bone.head_local
                hinge = rel.dot(along) / (span*.43)
                if abs(hinge) >= 1:
                    continue
                falloff = (1-hinge*hinge)**2 * min(1., influence/.8)
                x, z = rel.dot(cross), rel.dot(dorsal)
                ridge = max(0., min(1., z/.022))
                lateral = max(-1., min(1., x/.040))
                strength = (.010 if level == 1 else .006) * factor
                # Una elevación dorsal suave y un ensanchamiento transversal
                # mínimo. La superficie palmar conserva su perfil neutral.
                offset = dorsal * (strength*ridge) + cross * (strength*.26*lateral)
                target.co += offset * falloff
                affected += (offset.length * falloff) > 1e-6
            driver_for(shape, rig, bone.name)
            edited[name] = int(affected)
    return edited


def curves(rig):
    action = rig.animation_data.action
    return action.layers[0].strips[0].channelbag(rig.animation_data.action_slot).fcurves


def thumb_adjust(rig):
    fcurves = curves(rig)
    opposition = fcurves.find('pose.bones["thumb.0"].rotation_euler', index=2)
    carry = fcurves.find('pose.bones["thumb.1"].rotation_euler', index=1)
    assert opposition and carry and len(opposition.keyframe_points) == len(carry.keyframe_points)
    for base, distal in zip(opposition.keyframe_points, carry.keyframe_points):
        assert base.co.x == distal.co.x
        original = base.co.y
        base.co.y = original*.87
        distal.co.y = original*.23
    opposition.update()
    carry.update()


def summarize(metrics):
    return {"aristas_fuera_0_65_a_1_35":sum(x["fuera_0_65_a_1_35"] for x in metrics["zonas"].values()),
            "volumen_global_relativo":metrics["volumen_global_relativo"],
            "pares_caras_entre_dedos":sum(metrics["pares_caras_entre_dedos"].values())}


def examine(scene, reference, candidate, include_track=False):
    scene.frame_set(1)
    rests = [EVALUATED(o) for o in (reference,candidate)]
    np.testing.assert_allclose(rests[0][0],rests[1][0],atol=2e-6,rtol=0)
    report = {"AV-C.1": {}, "AV-C.2": {}}
    for label, frame in KEYS:
        scene.frame_set(frame)
        for name, mesh, rest in zip(report, (reference,candidate), rests):
            report[name][label] = summarize(DEFORMATION(rest,EVALUATED(mesh)))
    if include_track:
        previous = None
        step = 0.
        intersections = []
        for frame in range(1,97):
            scene.frame_set(frame)
            result = EVALUATED(candidate)
            assert np.isfinite(result[0]).all()
            if previous is not None:
                step = max(step,float(np.linalg.norm(result[0]-previous,axis=1).max()))
            hits = TOOLS["finger_overlaps"](result[0],result[2],result[3])
            if hits:
                intersections.append({"fotograma":frame,"pares":hits})
            previous = result[0]
        np.testing.assert_allclose(previous,rests[1][0],atol=2e-6,rtol=0)
        report["clip"] = {"fotogramas":96,"fps":24,"paso_máximo":round(step,6),
                          "fotogramas_con_cruces":intersections}
    return report


def repeat_movie(scene, rigs):
    for rig in rigs:
        for curve in curves(rig):
            initial = [tuple(key.co) for key in curve.keyframe_points]
            for offset in (96,192):
                for x,y in initial:
                    key = curve.keyframe_points.insert(x+offset,y,options={"FAST"})
                    key.interpolation = "BEZIER"
                    key.handle_left_type = key.handle_right_type = "AUTO_CLAMPED"
            curve.update()
    for index, (label, camera) in enumerate(VIEWS):
        marker = scene.timeline_markers.new(label.title(),frame=1+index*96)
        marker.camera = bpy.data.objects[camera]
    scene.frame_end = 288
    scene.frame_set(1)


def closeup(scene):
    scene.frame_set(59)
    camera = bpy.data.objects["Lateral oblicua"]
    shift = .52
    camera.location.z += shift
    old_scale = camera.data.ortho_scale
    camera.data.ortho_scale = 3.05
    try:
        scene.camera = camera
        scene.render.filepath = str(OUT/"detalle-nudillos.png")
        bpy.ops.render.render(write_still=True)
    finally:
        camera.location.z -= shift
        camera.data.ortho_scale = old_scale


def catalogue():
    figures = []
    for pose, _ in KEYS:
        if pose == "retorno":
            continue
        cells = "".join(f'<td><a href="{pose}-{view}.png"><img src="{pose}-{view}.png" alt="{pose} · {view}"></a></td>'
                        for view,_ in VIEWS)
        figures.append(f"<tr><th>{pose.title()}</th>{cells}</tr>")
    return ("<!doctype html><html lang='es'><meta charset='utf-8'><title>AV-C.2 · Flexión anatómica</title>"
            "<style>body{background:#141c23;color:#eef;font:16px system-ui;margin:2rem}"
            "a{color:#a7ccea}img,video{width:100%;display:block}video{max-width:720px}"
            "table{border-collapse:collapse}td,th{border:1px solid #526371;padding:.5rem}</style>"
            "<h1>AV-C.2 · Flexión anatómica</h1>"
            "<p>AV-C.1 a la izquierda en dorso y lateral. La cámara de palma invierte el orden.</p>"
            "<video controls preload='metadata' src='avc2-comparativa.mp4'></video>"
            "<p>0–4 s · Palma, 4–8 s · Lateral, 8–12 s · Dorso. Cada vista repite el mismo clip.</p>"
            "<table><tr><th>Pose</th><th>Palma</th><th>Lateral</th><th>Dorso</th></tr>"
            + "".join(figures) + "</table><h2>Detalle del cierre</h2>"
            "<p><a href='detalle-nudillos.png'><img src='detalle-nudillos.png' alt='Detalle comparativo de nudillos'></a></p>"
            "<p><a href='avc2-deformaciones.json'>Mediciones</a></p></html>")


def main():
    bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
    scene = bpy.context.scene
    (old, rig), (new, candidate_rig) = duplicate(scene)
    edited = corrective_keys(new,candidate_rig)
    pose_only = examine(scene,old,new)
    thumb_adjust(candidate_rig)
    report = examine(scene,old,new,include_track=True)
    report["solo_correctivas"] = pose_only["AV-C.2"]
    report["vértices_afectados_por_clave"] = edited
    (OUT/"avc2-deformaciones.json").write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding="utf-8")
    scene.frame_set(1)
    scene.render.filepath = "//"
    scene.camera = bpy.data.objects["Dorso"]
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"anatomical-deformation-refinement.blend"))
    if "--medir" in ARGS:
        return
    for label, frame in KEYS[:-1]:
        scene.frame_set(frame)
        for key, camera in VIEWS:
            scene.camera = bpy.data.objects[camera]
            scene.render.filepath = str(OUT/f"{label}-{key}.png")
            bpy.ops.render.render(write_still=True)
    closeup(scene)
    repeat_movie(scene,(rig,candidate_rig))
    scene.render.resolution_x,scene.render.resolution_y = 720,480
    scene.render.image_settings.file_format = "FFMPEG"
    scene.render.ffmpeg.format = "MPEG4"
    scene.render.ffmpeg.codec = "H264"
    scene.render.ffmpeg.audio_codec = "NONE"
    scene.render.use_file_extension = False
    scene.render.filepath = str(OUT/"avc2-comparativa.mp4")
    bpy.ops.render.render(animation=True)
    (OUT/"index.html").write_text(catalogue(),encoding="utf-8")


if __name__ == "__main__":
    if "--detalle" in ARGS:
        bpy.ops.wm.open_mainfile(filepath=str(OUT/"anatomical-deformation-refinement.blend"))
        closeup(bpy.context.scene)
        (OUT/"index.html").write_text(catalogue(),encoding="utf-8")
    else:
        main()

"""AA-A. Geometría exterior ficticia, sin componentes funcionales."""
import json
from pathlib import Path
import sys
import bmesh
import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--")+1]).resolve()
OUT.mkdir(parents=True,exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(ROOT/"assets/source/viewmodels/umbral-material-evolution.blend"))
scene = bpy.context.scene
palette = [bpy.data.materials["AV-A | "+label] for label in
           ("Grafito pavonado","Acero satinado","Negro mate","Polímero óxido","Esmalte mineral")]
groups = {"umbral":bpy.data.collections["02 | Pistola candidata - Umbral"]}
for name in ("rifle","escopeta","cuchillo"):
    groups[name] = bpy.data.collections.new("AA | "+name.title())
    scene.collection.children.link(groups[name])


def part(group,name,outline,width,finish,bevel=.012,x=0.):
    points = [(x+side*width,y,z) for side in (-1,1) for y,z in outline]
    count = len(outline)
    faces = [tuple(range(count)),tuple(range(2*count-1,count-1,-1))]
    faces.extend((i,i+count,(i+1)%count+count,(i+1)%count) for i in range(count))
    data = bpy.data.meshes.new(name)
    data.from_pydata(points,[],faces)
    edit = bmesh.new()
    edit.from_mesh(data)
    bmesh.ops.recalc_face_normals(edit,faces=list(edit.faces))
    edit.to_mesh(data)
    edit.free()
    data.materials.append(palette[finish])
    obj = bpy.data.objects.new(name,data)
    groups[group].objects.link(obj)
    mod = obj.modifiers.new("Bisel exterior","BEVEL")
    mod.width,mod.segments = bevel,2
    mod.harden_normals = True
    obj.modifiers.new("Normales ponderadas","WEIGHTED_NORMAL")
    return obj


r = "rifle"
part(r,"Estrato | cuerpo",[(1.10,-.12),(1.13,.035),(1.41,.075),(1.85,.058),(1.91,-.046),(1.65,-.174),(1.21,-.165)],.126,0)
part(r,"Estrato | bloque delantero",[(1.77,-.09),(1.83,.019),(2.67,.020),(2.83,-.048),(2.70,-.135),(1.89,-.145)],.101,2)
part(r,"Estrato | cresta",[(1.21,.044),(1.28,.086),(1.79,.084),(1.86,.048)],.083,1,.006)
part(r,"Estrato | remate",[(2.60,-.085),(2.70,-.034),(3.10,-.031),(3.18,-.064),(3.09,-.101),(2.71,-.106)],.045,1,.009)
part(r,"Estrato | perfil posterior",[(.78,-.07),(.82,.003),(1.18,.029),(1.23,-.104),(1.10,-.145),(.77,-.199)],.090,2)
part(r,"Estrato | mango visual",[(1.27,-.14),(1.49,-.14),(1.46,-.25),(1.36,-.40),(1.21,-.38)],.083,3,.020)
part(r,"Estrato | volumen curvo inferior",[(1.57,-.143),(1.78,-.145),(1.81,-.32),(1.91,-.445),(1.74,-.477),(1.62,-.376)],.072,0,.017)
for side in (-1,1):
    for i in range(5):
        y=1.94+i*.125
        part(r,f"Estrato | relieve {side}/{i}",[(y,-.117),(y+.036,-.124),(y+.061,-.056),(y+.020,-.05)],.007,1 if i==4 else 0,.004,side*.101)
    part(r,f"Estrato | esmalte {side}",[(1.31,-.066),(1.59,-.067),(1.66,-.083),(1.60,-.10),(1.31,-.10)],.008,4,.003,side*.122)

s = "escopeta"
part(s,"Sima | cuerpo grueso",[(1.00,-.11),(1.13,.028),(1.61,.047),(1.85,-.026),(1.80,-.185),(1.49,-.23),(1.14,-.204)],.157,0,.021)
part(s,"Sima | lomo satinado",[(1.39,.002),(1.61,.044),(2.84,.015),(2.94,-.023),(2.83,-.074),(1.60,-.045)],.089,1,.018)
part(s,"Sima | perfil delantero",[(1.73,-.092),(1.87,-.061),(2.43,-.069),(2.57,-.124),(2.43,-.208),(1.98,-.216),(1.79,-.172)],.178,3,.025)
part(s,"Sima | talón",[(.67,-.06),(1.07,-.057),(1.20,-.123),(1.09,-.213),(.85,-.299),(.66,-.273)],.107,2,.028)
for side in (-1,1):
    for i in range(4):
        y=1.91+i*.12
        part(s,f"Sima | nervio {side}/{i}",[(y,-.09),(y+.044,-.09),(y+.055,-.182),(y+.01,-.188)],.010,2,.006,side*.170)
    part(s,f"Sima | placa {side}",[(1.14,-.094),(1.41,-.069),(1.52,-.098),(1.48,-.13),(1.13,-.138)],.006,4,.004,side*.156)

k = "cuchillo"
part(k,"Linde | silueta de hoja",[(1.55,-.17),(1.55,-.044),(2.19,-.012),(2.50,-.072),(2.25,-.173),(1.90,-.212),(1.68,-.201)],.027,1,.010)
for side in (-1,1):
    part(k,f"Linde | faceta {side}",[(1.69,-.116),(2.08,-.087),(2.43,-.074),(2.18,-.164),(1.68,-.192)],.004,0,.004,side*.026)
part(k,"Linde | mango",[(.98,-.135),(1.06,-.088),(1.46,-.077),(1.57,-.129),(1.48,-.224),(1.09,-.245),(1.00,-.207)],.082,2,.025)
part(k,"Linde | aro decorativo",[(1.48,-.232),(1.51,-.047),(1.60,-.025),(1.64,-.175),(1.59,-.235)],.109,0,.012)
part(k,"Linde | extremo de polímero",[(.99,-.133),(1.06,-.091),(1.13,-.095),(1.13,-.237),(1.02,-.238),(.97,-.201)],.085,3,.013)
for i in range(4):
    y=1.16+i*.067
    part(k,f"Linde | trama {i}",[(y,-.111),(y+.025,-.10),(y+.038,-.217),(y+.011,-.226)],.007,4 if i==0 else 0,.003,.081)


def show(name):
    for key, group in groups.items():
        group.hide_viewport = group.hide_render = key != name
    bpy.context.view_layer.update()


def inventory(name):
    show(name)
    deps = bpy.context.evaluated_depsgraph_get()
    counts = [0,0]
    for obj in groups[name].all_objects:
        evaluated = obj.evaluated_get(deps)
        mesh = evaluated.to_mesh()
        mesh.calc_loop_triangles()
        counts[0] += len(mesh.vertices)
        counts[1] += len(mesh.loop_triangles)
        evaluated.to_mesh_clear()
    return {"vértices":counts[0],"triángulos":counts[1]}


report = {name:inventory(name) for name in groups}
(OUT/"modelos.json").write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding="utf-8")
show("rifle")
scene.camera = bpy.data.objects["AV-A | general"]
scene.camera.location.y += .12
scene.camera.data.ortho_scale = 2.65
scene.render.resolution_x,scene.render.resolution_y = 960,540
scene.render.filepath = "//"
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"full-arsenal-models.blend"))
if "--solo-escena" not in sys.argv:
    for name in groups:
        show(name)
        for key,camera in (("general","AV-A | general"),("fps","FPS | reposo")):
            scene.camera = bpy.data.objects[camera]
            scene.render.filepath = str(OUT/f"{name}-{key}.png")
            bpy.ops.render.render(write_still=True)

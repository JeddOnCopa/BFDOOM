"""FFAC-A: añade miras decorativas sin editar las piezas aprobadas."""
from pathlib import Path
import runpy
import sys

import bpy

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(sys.argv[sys.argv.index("--")+1]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
marker = runpy.run_path(str(Path(__file__).with_name("umbral_iron_sights.py")))["marker"]
bpy.ops.wm.open_mainfile(filepath=str(ROOT/"assets/source/viewmodels/full-arsenal-materials.blend"))
scene = bpy.context.scene
for model, label, rear, front, base, tip, width in (
    ("Rifle","Estrato",1.38,2.56,.083,.025,.058),
    ("Escopeta","Sima",1.29,2.68,.044,.018,.047),
):
    parent = bpy.data.collections[f"AA | {model}"]
    group = bpy.data.collections.new(f"FFAC | {label} miras")
    parent.children.link(group)
    height = base+.043
    marker(group, f"{label} | mira trasera", [
        (-width,base-.018),(width,base-.018),(width,height-.012),
        (width*.69,height),(.022,height),(.014,height-.026),
        (-.014,height-.026),(-.022,height),(-width*.69,height),
        (-width,height-.012),
    ], rear,rear+.062,"AV-A | Grafito pavonado")
    stem = .016 if model == "Rifle" else .012
    marker(group, f"{label} | mira delantera", [
        (-.026,tip-.009),(.026,tip-.009),(.019,tip+.020),
        (stem,height-.016),(-stem,height-.016),(-.019,tip+.020),
    ],front,front+.045,"AV-A | Acero satinado",enamel_face=3)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"full-arsenal-contact-models.blend"))

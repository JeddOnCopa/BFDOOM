# Pipeline de Blender

Blender 4.5 LTS se usa como herramienta de producción. La instalación portátil queda en `build/blender-portable`. Los originales del fundador viven fuera de BFDOOM. Las escenas de revisión contienen geometría y luces originales.

La comprobación de la instalación crea una geometría en memoria mediante bpy.

```powershell
& $blender --background --factory-startup --python-exit-code 1 --python tools/blender/foundation.py
```

El ejecutable de Blender queda fuera de los recursos de ejecución del videojuego.

Versión comprobada: Blender 4.5.18 LTS, build 4b433dc91dcc, edición portátil Windows x64.
Origen: https://download.blender.org/release/Blender4.5/. El ZIP coincidió con el manifiesto SHA-256 oficial.
a30713554b8fe83e92114d7792a75cbc5204333b6edd886852c82195572a6c34  blender-4.5.18-windows-x64.zip

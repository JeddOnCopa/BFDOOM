# Pipeline ambiental Blender · EA-I

El estudio utiliza Blender 4.5 LTS y su Python incluido. Las doce familias proceden de primitivas editables, modificadores y mallas compartidas. Los archivos generados llevan la licencia MIT del repositorio. La procedencia es original y los materiales carecen de imágenes externas.

## Convenciones

- Un metro por unidad. X e Y horizontales y Z arriba en Blender y OBJ. GLB convierte al marco estándar Y arriba. Origen en el centro del piso principal.
- Identificadores ASCII únicos. `aw_family` agrupa piezas y `aw_surface` indica una entrada del atlas industrial. Las mallas enlazadas de Blender pueden reutilizarse en instancias independientes.
- OBJ hornea las transformaciones y escribe índices absolutos positivos, triángulos, UV y normales por cara. GLB conserva nodos, mallas compartidas y materiales base. Las redes procedurales y la iluminación viven en la escena Blender.
- Para fases futuras, reservar colecciones independientes `collision`, `navigation`, `lights` e `interactive`. Vincular objetos a entidades con identificadores explícitos.

## Generación e inspección

    blender -b -t 6 --python-exit-code 1 --python tools/blender/industrial_environment_study.py -- <directorio>

Añadir `--export-only` después del directorio para regenerar sin renders. El exportador ordena objetos y valida transformaciones, identificadores, materiales, UV, normales, referencias a imágenes y presupuesto. Rust valida OBJ de forma independiente, incluidos índices, orientación, AABB y máximos de 16 MiB y 300.000 esquinas. Blender exporta GLB con su extensión incluida. La codificación de escenas y renders puede variar entre versiones.

Para reutilizar módulos, anexar la colección `Biblioteca modular EA-I` de `biblioteca-modular.blend` o registrar la carpeta como biblioteca local de Blender. El GLB y el OBJ representan las piezas colocadas en el estudio. Las procedurales se mantienen en Blender y el GLB lleva un equivalente PBR plano.

    ArithmeticWarfare.exe --environmental-preview <directorio>/industrial-study-01.obj --resolution 1280x720 --fps 60 --gpu-timing

La inspección estática reutiliza profundidad, atlas, búfer persistente y fences de SDL3. Usa la cámara fija del estudio. Los cristales se sustituyen visualmente por material opaco en el atlas y las luces se evalúan en Blender. Las mallas ambientales carecen de autoridad física.

## Reality Capture

Para futuras capturas de iPhone o LiDAR, verificar dimensiones con una medida física conocida y conservar el original en almacenamiento privado. Importar GLB, OBJ o FBX en Blender, corregir origen y escala, retirar ruido y retopologizar. Revisar UV, perfiles de material, procedencia y resolución. Exportar LOD y proxies de colisión por separado cuando existan interfaces que los consuman.

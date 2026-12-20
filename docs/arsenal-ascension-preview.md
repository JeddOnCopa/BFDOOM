# Full Arsenal Ascension Preview

Candidato local de Arithmetic Warfare. La vista optativa usa el laboratorio de exploración GPU y los cuatro viewmodels nuevos. El resto de perfiles sigue usando sus rutas previas. Desde una compilación Windows x64 MSVC autorizada, ejecutar:

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --arsenal-ascension-preview --resolution 1280x720 --fps 60
```

Se inicia con Umbral. Para habilitar la escopeta se conserva su recogible en el mapa. Las teclas 1–4 seleccionan los slots disponibles y Escape termina la exploración. Usa `--reduced-effects` para omitir el destello y los reflejos reactivos. La exploración permite comprobar los recursos sin enemigos ni derrota. Las reglas del laboratorio normal conservan sus rutas y temporizadores.

## Arte y animación

| Modelo | Triángulos enviados |
| --- | ---: |
| Umbral, pistola | 2.540 |
| Sima, escopeta | 1.592 |
| Linde, cuchillo | 1.184 |
| Estrato, rifle | 2.156 |

Las escenas editables de modelo, materiales y composición están en `assets/source/viewmodels/`. Comparten la paleta industrial y mantienen los atlas Base Color, Roughness, Metallic y Normal a 512 y 1024. La GPU recibe únicamente 512 por recurso en el candidato. El catálogo local está en `build/genesis-full-arsenal/index.html` e incluye las composiciones desde dos vistas.

Las escenas de composición contienen acciones editables de traslación de raíz para los estados aplicables. El clip estilizado de recarga baja y devuelve el recurso, sin representar procedimientos operativos. Cadencia, munición y temporizadores permanecen en el núcleo de Rust. Las pistas son una biblioteca visual inicial. La evaluación de referencias audiovisuales privadas y el refinamiento por arma quedan pendientes. El vídeo original permanece fuera de las escenas y del repositorio.

## Recursos y reproducción

Los formatos locales están versionados. `AWA1` guarda cuatro flujos de triángulos con posición, UV y normal. `AWH1` guarda índices y tres muestras anatómicas neutra, flexión y cierre de AV-C.2. El exportador verifica la correspondencia espacial entre los vértices evaluados y los de AWT1, incluidos los duplicados de costuras UV. Las nueve correctivas se evalúan dentro de Blender antes de exportar. El runtime interpola las posiciones y normales de esas tres muestras, por lo que la previsualización reproduce una aproximación y no evalúa drivers ni matrices del rig AV-C.2. La ruta histórica de skinning permanece disponible.

`AAC1` guarda anclajes por mano. `AAM1` guarda duración y desplazamiento de pico por clip. El runtime reutiliza la señal funcional e interpola la envolvente visual, sin ejecutar Blender. Las cuatro parejas de texturas RGBA de 512 ocupan 8 MiB. En cada pareja el alfa de Base Color guarda Roughness y el alfa de Normal guarda Metallic. Las texturas, el búfer de vértices y el búfer de transferencia persisten durante la sesión. Se actualizan los vértices visibles en cada fotograma. Los fences, la profundidad y la política de un fotograma en vuelo conservan el ciclo probado.

El shader combina luz ambiental, relieve tangente y brillo de material. El primer efecto reactivo es un destello estilizado vinculado al evento de ataque visual existente. La recogida de objetos y la apertura de puertas activan un reflejo ambiental de corta duración con el evento confirmado. Las sombras y partículas de impacto en el mundo quedan pendientes. Los eventos de combate disponibles identifican el objetivo, pero no publican un punto de impacto contra geometría para situar partículas con precisión.

Para regenerar desde el worktree, con Blender 4.5.18 LTS:

```powershell
$blender = '..\blender-portable\blender-4.5.18-windows-x64\blender.exe'
$out = '..\genesis-full-arsenal'
& $blender --background -t 6 --python-exit-code 1 --python tools/blender/full_arsenal_models.py -- $out --solo-escena
# Guardar el .blend de modelos en assets/source/viewmodels antes de hornear.
& $blender --background -t 6 --python-exit-code 1 --python tools/blender/full_arsenal_export.py -- $out
# Guardar la escena de materiales en assets/source/viewmodels antes de componer.
& $blender --background -t 6 --python-exit-code 1 --python tools/blender/full_arsenal_motion.py -- $out
python tools/gpu/compile_industrial.py full_arsenal
```

El pipeline escribe los cinco binarios intermedios en el directorio de salida. Los nombres de destino del runtime son `full-arsenal.awa`, `full-arsenal-atlas.rgba`, `full-arsenal-hands.awh`, `full-arsenal-anchors.aac` y `full-arsenal-motion.aam`, en `bfsdl/assets/gpu/`.

## Validación y backlog

- Ocho renders de Blender, cuatro composiciones y siete manos editables con nueve correctivas por copia.
- Carga de cuatro mallas, animación de vértices, destello, asiento de memoria, geometría GPU, exploración, derrota e Input Precision verificadas con pruebas focalizadas. La traza Configuration First conserva 3.077 registros y SHA-256 `0820665418b32755378cc41dc051b18e6a4e5ad644889df984913665141e9bf5`.
- La CLI y SDL3 pasaron el chequeo de tipos con los bindings disponibles. Los shaders DXBC se compilaron localmente. La ejecución D3D12 del candidato completo, la liberación observada durante la partida y el rendimiento en Iris Xe quedan pendientes. Los objetivos de 60 y 120 FPS aún requieren medición física.
- La inspección estática cuenta vértices por pieza usando distancia firmada aproximada sobre la malla, como apoyo a la revisión. El ajuste focalizado del apoyo de escopeta bajó de 68 a cero las muestras interiores por encima de 0,010 en la pose revisada. Quedan 10 muestras en Umbral y 9 en el rifle. El contacto de los dedos y la visibilidad del remate del antebrazo, especialmente en rifle y escopeta, permanecen como refinamientos.

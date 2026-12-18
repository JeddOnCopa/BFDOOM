# Anatomía texturizada en el runtime

## Uso experimental

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --industrial-preview --anatomical-preview --resolution 960x540 --fps 60
```

Quita `--anatomical-preview` para usar las manos de referencia. El modo anatómico comparte anclajes, movimiento visual, proyección y profundidad con el arma 3D existente. 1280 × 720 se habilita con el perfil experimental. El visor normal y la simulación conservan su configuración.

## Horneado y formato

```powershell
& $blender --background assets/source/viewmodels/founder-hand-rig.blend --python-exit-code 1 --python tools/blender/bake_runtime_hand.py -- "$evidence"
```

El script evalúa la subdivisión en bind pose, crea islas UV y conecta Base Color temporalmente a emisión para capturar piel, uñas y pliegues sin luces direccionales. Usa una imagen RGB sRGB de 512 × 512 con margen de seis píxeles. El sampler usa UV de origen inferior y perspectiva corregida por profundidad. La elección de 512 × 512 responde al área reducida que ocupa la mano en pantalla. La variante 1024 queda para evaluar cuando las capturas lo justifiquen.

AWT1 contiene índices u16, posición y normal, UV, jerarquía de 18 articulaciones, pivotes y ejes de bind, y hasta cuatro influencias cuya suma es 65535. Las discontinuidades de UV explican 2.729 vértices de runtime frente a 2.094 vértices evaluados. El total sigue siendo 4.184 triángulos por mano. Los recursos incrustados ocupan ~927 kB, de los cuales 786.432 B son textura. El segundo horneado produjo bytes idénticos.

Rust reutiliza la composición jerárquica del rig D–E y transforma posiciones y normales. Usa buffers reutilizables y reflexión en el anclaje izquierdo. La flexión genérica está acotada a la presentación. El perfil software combina Base Color y sombreado sencillo por normal. Los nodos fuente de rugosidad y relieve se conservan en Blender. En esta etapa no se hornearon Normal, Roughness ni AO. El material software carece de evaluación PBR.

## Evidencia y límites

La traza funcional de 3.077 líneas coincide con Configuration First. Se comprobaron los ocho hashes históricos y el replay Nightfall. El banco A/B presenta dos sesiones con las mismas entradas sobre el escenario industrial e incluye movimiento, cuatro disparos y ADS. Los 120 tiempos por perfil y tamaño corresponden a dibujo headless. El RSS de 20,21 MB corresponde a todo el proceso del banco, incluidos ambos perfiles y sus buffers.

A 960 × 540 el perfil experimental obtuvo P50/P95/P99/máximo de 4,75/7,37/8,15/8,43 ms. A 1280 × 720 obtuvo 7,92/13,09/14,99/15,22 ms. El primer decode del recurso midió 0,249 ms. El P95 de las dos manos a 960 × 540 fue 0,147 ms para skinning y proyección y 0,831 ms para rasterización y material. A 1280 × 720 fue 0,188 y 1,325 ms respectivamente.

El visor conserva su rasterización pixelada. Las uñas y pliegues se ven con menos definición que en Blender y las manos pueden quedar parcialmente ocultas por el arma en ADS. Se documenta el primer montaje con pistola. Quedan pendientes ajuste por arma, inspección de clipping/hitboxes visuales, Windows MSVC, sesiones SDL sostenidas a 60/120 FPS, omisiones de fotogramas y ticks, y aceptación física.

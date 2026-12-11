# BFEngine v0.10.2 — Perspective & Scale

## Auditoría previa

Visual Evolution distribuye 33 rayos a intervalos angulares uniformes dentro de un FOV nominal de 60°. El DDA conserva la distancia al primer cruce de eje y la magnitud de la dirección en ese eje. La proyección aplica una corrección coseno para obtener profundidad perpendicular. Los rayos extremos y el centro quedan corregidos en profundidad, pero intervalos angulares iguales no representan posiciones equidistantes de un plano rectilíneo.

La altura no se deriva de la focal. Las bandas de profundidad comparan distancias con múltiplos enteros de baldosa. Cada banda selecciona un radio fijo, inicialmente 10 filas a cada lado del horizonte. Una pared cercana puede llenar las 21 filas. Los enemigos comunes usan esencialmente el mismo intervalo vertical que la pared y los pickups usan aproximadamente la mitad. Cambiar el FOV por sí solo no modifica esos tamaños. La combinación explica las proporciones excesivas y la profundidad escalonada.

El renderer abre un viewport 16:10 con escalado uniforme y bandas exteriores cuando la ventana tiene otra relación. Reserva 12 píxeles internos para el HUD, de modo que el área efectiva de proyección a 320 × 200 mide 320 × 188. La ampliación conserva proporciones del búfer y no explica por sí sola el tamaño de los objetos. Visual Evolution separa el pitch del DDA y mueve la cobertura en filas discretas. El salto y la postura cambian la altura de cámara física y la prueba de impacto. La proyección anterior aproxima esa elevación mediante desplazamientos uniformes, sin corrección de paralaje por profundidad.

El punto inicial es `f078802`. La rama local incorpora los cambios de compilación y pruebas de `7205696` en `e11d922`. El bundle anterior se verificó y permanecen disponibles el paquete MSVC, la campaña híbrida y los artefactos históricos.

## Implementación P0

`bfdoom/perspective.py` genera 33 coeficientes de plano rectilíneo y 19 intervalos de profundidad. El DDA emite comparaciones con los umbrales de `(gap + 16 × crossings) × cos(offset) / speed`. La distancia conserva cruces más allá de 255 y el redondeo angular es de hasta 0,703125° por rayo. Las tablas se calculan al construir el artefacto. La selección, comparación, proyección, recorte y oclusión se ejecutan en Brainfuck.

La proyección vertical usa una focal equivalente a `320 / (2 × tan(FOV/2)) × 21 / 188` filas. Los límites de un elemento se calculan sobre el plano de pantalla mediante `focal × altura / profundidad`. Los intervalos de profundidad usan una muestra armónica, salvo la primera que usa el plano cercano de 0,25 baldosa. La cuantización puede cambiar la escala en hasta el 50 % dentro de la primera banda antes de recortar. En el resto de bandas activas el error relativo de escala debido al muestreo es de hasta un tercio, antes de redondear a filas. Las bandas lejanas suelen ocupar una o dos filas.

Cada muro, puerta y sprite usa su propia altura visual y posición de ojos. La máscara se recorta contra los límites del framebuffer sin volver a escalar el fragmento visible. La continuidad de una pared frontal, la posición de ojos agachado y los cruces de distancia de palabra se compararon con referencias independientes. El pitch desplaza el horizonte en filas proporcionales a la focal. La escena sigue siendo 2.5D y a inclinaciones extremas el desplazamiento no reconstruye geometría recortada fuera de la cobertura inicial.

El retículo sigue centrado. La comprobación vertical de impactos usa los estados reales de altura y pitch de Visual Evolution. La versión conserva los daños, la cadencia, el alcance, las reglas de colisión y la posición de The Compiler en el tercer nivel. Se conservaron las armas independientes del FOV del mundo y el HUD y minimapa del frontend. Classic usa el artefacto histórico. Hybrid transmite el mismo formato BFG v1 y no cambia el binario validado de v0.10.1.

- [Proyección rectilínea](adr-perspective-projection.md)
- [Configuración de FOV](adr-perspective-fov.md)
- [Dimensiones visuales y físicas](adr-perspective-units.md)
- [Densidad de rayos](adr-perspective-ray-density.md)

## Ejecución y recuperación

Desde la raíz del checkout de Perspective & Scale, con un `bfsdl.exe` compatible con BFG v1:

```powershell
python -m bfdoom.build --map perspective-scale --fov 90
python -m bfdoom.build --map perspective-scale --scenario campaign --fov 90
python -m bfdoom.build --map perspective-scale --scenario lab --fov 90
& .\bfsdl.exe --hybrid --resolution 320x200 .\build\perspective-scale-hybrid-campaign.bf
```

`--fov` acepta 60, 75, 90, 100 y 110. `--visual-mode classic` genera Classic para `bfsdl.exe --combat-input`. Las variantes de FOV incluyen el ángulo en el nombre cuando difiere del predeterminado.

La regresión Python completa aprobó las 102 pruebas, incluidas las 96 históricas y seis nuevas con victoria y derrota de la campaña a 90°. Se reutilizó el mismo binario del runner de Visual Evolution, que aprobó 10 pruebas BFSDL y 24 BFVM. No se modificó código Rust ni se inició una nueva compilación o ejecución CI para esta revisión. La aceptación física y artística sigue pendiente.

`tools/measure_perspective.py` compara la misma posición, orientación y mapa con Visual Evolution y los cinco FOV, usando el frontend MSVC existente a 320 × 200. `.github/workflows/perspective-scale.yml` deja preparada la validación en un runner autorizado. No se publicó la rama ni se fusionó con main.

Checkpoints de auditoría `f89c4f9`, FOV `f196268` y escala `c932ba3`. El perfil de densidad permanece en 33 rayos por prioridad P0.

## Resultados comparables a 320 × 200

Se usó el binario Windows x64 MSVC de `7205696`, SHA-256 `f34f1a37702083e9afb3d15589568c51c7bf7a750618af16c7374279b1baf713`. Capturas y mediciones se hicieron con SDL dummy/software. Todos los perfiles usan Perspective Lab, la misma posición y orientación iniciales, la misma carga ociosa y ventanas de cinco segundos. En FOV 90 la tabla usa la mediana de cinco ejecuciones.

| FOV | Tomas | FPS | P95 fotograma | P95 DDA y proyección BF | P95 composición | P95 subida | P95 presentación |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 75° | 1 | 29,99 | 32,39 ms | 27,48 ms | 1,04 ms | 0,50 ms | 2,73 ms |
| 90° | 5 | 29,98 | 33,68 ms | 28,78 ms | 1,07 ms | 0,51 ms | 2,80 ms |
| 100° | 1 | 29,98 | 34,65 ms | 30,08 ms | 1,06 ms | 0,51 ms | 2,74 ms |

Todas las tomas cortas terminaron con cero pulsos descartados. FOV 90 produjo entre 33,17 y 43,97 ms de P95 total. La escena de 32 × 32 usa 2463 bytes por fotograma y conserva 223728000 bytes en la VM en FOV 90. Los tiempos de simulación, serialización y decodificación fueron inferiores a 0,053, 0,467 y 0,015 ms P95 respectivamente, como medianas de las cinco tomas. La CLI separa el tiempo hasta el primer byte de la serialización. DDA y proyección siguen medidos juntos.

La proyección domina el coste. Los perfiles mantienen aproximadamente 30 FPS de media en las tomas cortas, con variación por encima de 33,33 ms y por encima del objetivo de 25 ms P95. FOV 90 se conserva para revisión física y 75 sirve como alternativa inicial. La toma ociosa del Lab finalizó por derrota tras 33,007 s activos. Esta duración se registra separadamente de la sesión sostenida en Sandbox.

Sandbox a 90° completó 60,018 s activos con 1780 fotogramas, 29,66 FPS y un pulso descartado. El tiempo por fotograma registró 27,46 ms de mediana, 38,47 ms P95 y 77,77 ms máximo. La proyección BF registró 35,36 ms P95, la subida 0,49 ms y la presentación 2,63 ms. La toma sostenida confirma que el presupuesto sigue pendiente. [Datos completos](bfengine-v0.10.2-sdl-benchmark.json)

Las comparativas de ambos renderizadores y los cinco FOV se guardaron como BMP de SDL y PNG en `build/perspective-scale-captures/`. En el mismo encuadre, el pickup que ocupaba el centro del campo visual en Visual Evolution queda anclado cerca del suelo en Perspective & Scale. El arma y el HUD conservan sus dimensiones.

| Artefacto reproducible | Bytes | SHA-256 |
| --- | ---: | --- |
| `perspective-scale-classic.bf` | 32922497 | `40affb6bcf7cc0ee70722253157b732465642b9b077c97e45c4ff281f5bae96b` |
| `perspective-scale-hybrid.bf` | 65252807 | `42ae5ad29b0dc57faf9c6ed5c19932932b1dee3ef7aefd73ef8070016cd10314` |
| `perspective-scale-hybrid-campaign.bf` | 65257248 | `60ebb62192799bf7b09c4da60c6dabf34947753f1f362834ba3dca4514ec8b74` |
| `perspective-scale-lab.bf` | 65395692 | `dfc43ff2b7840d8ace6688d885e2e7fe1d794cd39130e5fcc7fec62722972b97` |

Los cuatro se regeneraron byte por byte y contienen solo las ocho instrucciones estándar. Se verificaron también los seis hashes históricos, Beyond 256 medium y la campaña de Visual Evolution.

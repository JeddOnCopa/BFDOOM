# Operation Genesis — Arsenal Evolution

## ADR 1. Estado visual compartido

El host normaliza el slot autorizado, ADS, sprint, slide, guardia, impulso, recarga, balanceo y cambio en `volume::Pose`. Un perfil por arma contiene la malla estática, el anclaje de la mano secundaria, la posición del destello y el componente móvil. El rasterizador consume la pose, nunca escribe en la cinta y desconoce el escenario. La simulación sigue resolviendo disponibilidad, munición, alcance y daño con las mismas reglas anteriores.

| Protocolo y ruta | Datos disponibles | Representación |
|---|---|---|
| Classic | Caracteres y colores emitidos por BF | Arte histórico |
| Hybrid BFG v1 | Cobertura proyectada, materiales, HUD y mapa | Compositor histórico |
| Native BFN v1 sin BFS activo | Descriptor y lectura del mundo, sin estado cinético del host | Compositor histórico |
| Native Nightfall con BFS activo | Slot, señales HUD, animación del núcleo, locomoción y ADS del host | Volumen con las señales disponibles |
| Native Genesis BFN v3 con BFS activo | Estado anterior y precisión vertical ampliada | Volumen con movimiento vertical |

La condición anterior vinculaba el modelo a `precise_vertical && slot == 0`. El frontend sigue seleccionando la pose cinética donde existe BFS activo. El selector 2D sigue disponible mediante `--layered-viewmodel` o el menú. El rifle solo se dibuja si el escenario ya seleccionó ese slot. Se conservan los controles autorizados para cada versión.

## ADR 2. Recursos y ejecución

Se eligieron perfiles declarativos en Rust con prismas y secciones ahusadas. Comparten una topología indexada, clipping, interpolación baricéntrica, profundidad reutilizada, patrón pixelado procedural, sombreado por cara y luz temporal basada en destello. El equipo puede editar los perfiles sin herramientas externas ni recursos descargados. Blender y la conversión offline quedan como alternativas si los anclajes y materiales declarativos resultan insuficientes para la siguiente iteración artística. Evitamos añadir un importador o un backend de GPU mientras la geometría y la presentación actuales se puedan medir.

| Modelo | Piezas base | Vértices base | Triángulos base | Elementos distintivos |
|---|---:|---:|---:|---|
| Pistola | 10 | 80 | 120 | Corredera, empuñadura ahusada y mira abierta |
| Escopeta | 10 | 80 | 120 | Frente largo, piezas de madera y componente móvil |
| Rifle | 12 | 96 | 144 | Guardamanos, cargador y recarga volumétrica |
| Cuchillo | 4 | 32 | 48 | Hoja clara en dos secciones y mango oscuro |

Cada prisma usa ocho vértices y doce triángulos antes de clipping. El máximo adicional es de cuatro piezas de guante o manga y dos piezas temporales de recarga y destello. Los materiales son paletas originales con muestreo discreto común. No hay atlas de texturas ni memoria de texturas externas. Los brazos comparten transformación raíz y el agarre de apoyo se desplaza según el modelo. El ajuste anatómico, sombreado dependiente del entorno y acabado de materiales permanecen en evaluación artística.

La cámara de armas conserva su proyección independiente. La mira frontal de las armas largas se dimensionó para cubrir al menos una muestra central a 320 × 200. Durante sprint y slide se retira visualmente la mano de apoyo. La guardia y el ataque del cuchillo usan las señales existentes. Los efectos reducidos desactivan el destello y el movimiento cosmético de retroceso. Las poses de recarga se leen de los temporizadores originales y no los cambian.

## Trazabilidad

| Requisito | Evidencia | Estado |
|---|---|---|
| AW-019 a AW-022 | Cuatro mallas, siluetas distintas y galería comparable | Implementado, pendiente de evaluación artística y física |
| AW-023 a AW-025 | Paletas estilizadas, patrón procedural, apoyos de manos y luz local | Implementación inicial, pendiente de refinamiento |
| GENESIS-VIS-03 | Prueba de mira visible a 320 × 200, 640 × 360 y 960 × 540 | Verificado en rasterizador CPU |
| GENESIS-VIS-05 | Comparación con el mismo artefacto Nightfall y replays de campaña | Verificado headless para Native con BFS. Hybrid y Classic siguen con su presentación histórica |
| GENESIS-REPLAY-01 | Traza histórica conservada, divergencia del alcance de escopeta en la campaña experimental | Abierto. La distribución conserva solo la campaña validada |

Se usa [ISO/IEC 25010:2023, edición 2](https://www.iso.org/standard/78176.html) como referencia para ordenar las evidencias. Adecuación y compatibilidad se vinculan a replays y hashes. Eficiencia y fiabilidad se vinculan a percentiles y reutilización de profundidad. Mantenibilidad se vincula a perfiles y geometría común. Interacción se vincula al mecanismo 2D y a la aceptación física pendiente.

## Reproducción

El banco optimizado `tools/visual_benchmark.rs` acepta `SOURCE native640 FRAMES CAPTURE.ppm [REPLAY]`. Las capturas usan un fotograma y la misma entrada por fila. Las comparaciones locales se realizan con `BFENGINE_BENCH_PACED=1` y `BFENGINE_BENCH_SCRIPTED=1`. Para 120 FPS activar `BFENGINE_BENCH_120=1`. Para el comparador 2D activar `BFENGINE_BENCH_LAYERED=1`. Las métricas headless no incluyen SDL, RSS ni latencia física. La comparación válida con Overdrive local utiliza el mismo banco y fixture. El resultado SDL dummy publicado de Overdrive queda como referencia separada.

El workflow `genesis-arsenal-evolution.yml` queda preparado para compilación futura bajo autorización. La comprobación local de tipos SDL usa un manifiesto de trabajo temporal con las versiones bloqueadas, mientras el candidato usa SDL estático y MSVC. El paquete aún no se ha compilado ni verificado.

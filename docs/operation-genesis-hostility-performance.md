# Hostility Performance Engineering

## Diagnóstico y cambios

El máximo de 74,81 ms de la Fase II ocurrió en el fotograma 2194. La rasterización acumuló 74,67 ms, los actores 0,24 ms y el viewmodel 0,41 ms. No hubo crecimiento de búferes en ese fotograma. La instrumentación de aquella versión no desglosaba suelo, cielo y paredes, por lo que el origen del pico dentro de esa etapa sigue indeterminado. El P95 de sprites también superaba el presupuesto de 16,67 ms. Esto desaconsejaba empezar por simplificar la malla.

El nuevo recorrido del fondo escribe RGB en orden de filas y evita evaluar la perspectiva en el cielo y en las filas uniformes. El suelo conserva las mismas ecuaciones y usa conversión entera dentro del alcance de 40 casillas para obtener la parte fraccionaria. Cada columna de pared sombrea una vez el texel vertical y reutiliza el color cuando se repite en filas sucesivas. Se conserva todo el contenido visual y la precisión de profundidad.

La Fase II ya recorta la región proyectada, descarta caras traseras y evalúa la trama después del test de profundidad. El banco separa fondo, paredes y HUD/mira para localizar el trabajo restante. Se conserva el búfer compartido de 32 bits y el fallback cercano a 0,35 casillas. LOD, SIMD, paralelismo y cambios de precisión quedan fuera de este candidato porque el perfil observado prioriza otros costes y ya alcanza los objetivos de percentiles del banco. También quedan pendientes las métricas de triángulos y los ensayos de descarte integral por oclusión o recorte cercano.

## Reproducción

Usar el mismo Gunplay Lab 550, compilación optimizada con `rustc --edition 2021 -O`, controlador de entrada del banco, 960 rayos y FOV de 90° antes del ADS. Compilar `tools/visual_benchmark.rs` con `--extern font8x8=RUTA/libfont8x8.rlib`. Para la comparación, utilizar los fuentes del checkpoint Fase I `c938204`, Fase II `637bba5` y el candidato de esta operación. Los sprites usan el binario Fase II con límite 0.

```powershell
$env:BFENGINE_BENCH_PACED = '1'
$env:BFENGINE_BENCH_SCRIPTED = '1'
$env:BFENGINE_BENCH_GUNPLAY = '1'
$env:BFENGINE_BENCH_HOSTILITY = '4'
$env:BFENGINE_BENCH_TRACE = "$PWD/hostility-trace.csv"
& .\visual_benchmark.exe .\gunplay-lab-550.bf native960 3602 -
```

Usar límite 1 en Fase I y 4 en Fase II y el candidato. El límite 4 admite los tres actores compatibles del laboratorio. El mismo escenario y secuencia se reproducen en cada modalidad. El temporizador de animación visual sigue usando el tiempo efectivo de presentación. Usar `native320` o `native640` para perfiles modestos y `BFENGINE_BENCH_120=1` para la presentación experimental. Los intervalos del banco son de inicio a inicio. El tiempo de procesamiento excluye la espera previa y el banco conserva todos los fotogramas y ticks programados, incluso los tardíos. Un plazo tardío indica al menos un periodo de retraso al comenzar.

Para medir de 1 a 8 mallas sin cambiar mapas, ejecutar `diagnostic_actor_density --ignored --nocapture` desde el binario de pruebas Rust optimizado. `BFENGINE_HOSTILITY_DIAGNOSTIC_CAPTURE` permite exportar imágenes PPM al directorio indicado. El diagnóstico aísla las mallas, la limpieza de profundidad y una banda de oclusión. Los tiempos sintéticos excluyen VM, mundo, armas, HUD y SDL.

## Windows

El workflow manual mide por separado transferencia y presentación SDL dummy con sprites y con Hostility en el ZIP extraído. El empaquetado sigue utilizando Windows x64 MSVC y SDL estático. La validación del ejecutable, el RSS de SDL y la aceptación física quedan pendientes de un entorno autorizado. Siguen abiertas AW-044 y GENESIS-REPLAY-01. AW-BUG-001 conserva su corrección técnica.

## Lectura de las trazas

En el pase optimizado prioritario, los P95 de fondo y paredes fueron 3,95 y 2,45 ms. Actores registró 0,73 ms y viewmodel 0,66 ms. En la repetición controlada de Fase II, actores registró 0,72 ms. La mejora se concentra en la rasterización del escenario y el coste de actores se mantiene dentro de la variación observada.

La repetición Fase II registró un máximo de 83,51 ms en el fotograma 2595, con 83,40 ms de rasterización y 1,61 ms de actores. El candidato llegó a 56,48 ms en el fotograma 2818, con 52,94 ms registrados en viewmodel. El siguiente fotograma tuvo 30,30 ms de fondo y 15,22 ms de actores. Hubo 19 inicios tardíos y un solo fotograma con crecimiento de búferes, el inicial. Los temporizadores de pared permiten ubicar esos casos en etapas, pero no aislar si hubo trabajo efectivo, desalojo del hilo u otra causa. La sesión sigue mostrando picos sobre 16,67 ms.

A 960 × 540, el RGB ocupa 1 555 200 bytes. La tabla de profundidad de cuerpos ocupa 2 027 520 bytes útiles y conserva su asignación. La VM retuvo 36 904 096 bytes. El conjunto residente del proceso headless optimizado osciló entre 67,18 y 68,78 MB en 59 muestras a intervalos de un segundo. Incluye el proceso completo, sin SDL. El crecimiento de búferes solo ocurrió durante la primera composición.

## Comparación headless

| Perfil | Duración | FPS | P50 ms | P95 ms | P99 ms | Máximo ms | Inicios tardíos |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 960 × 540, sprites | 60,03 s | 60,00 | 8,57 | 12,27 | 14,34 | 40,86 | 11 |
| 960 × 540, Fase I | 60,03 s | 60,00 | 7,77 | 12,07 | 15,26 | 42,40 | 26 |
| 960 × 540, Fase II | 60,04 s | 59,99 | 8,78 | 13,86 | 36,68 | 83,51 | 362 |
| 960 × 540, optimizado | 60,03 s | 60,01 | 4,86 | 7,43 | 8,73 | 56,48 | 19 |
| 640 × 360, optimizado | 12,00 s | 60,01 | 2,46 | 4,17 | 4,92 | 9,51 | 1 |
| 320 × 200, optimizado | 11,99 s | 60,02 | 1,09 | 1,84 | 2,20 | 2,79 | 0 |

La comparación utiliza el mismo equipo y artefacto. El P95 histórico de sprites superior a 16,67 ms no se reprodujo en el nuevo pase, aunque los picos sí superaron ese presupuesto. Fase II y el candidato nuevo usan el mismo límite volumétrico. Fase I solo admite un actor volumétrico. En las pasadas a 60 Hz la simulación y el render completaron todos los pasos programados. Los tiempos reales entre presentaciones requieren SDL.

La prueba experimental a 120 FPS y 960 × 540 duró 12,01 s y obtuvo 119,93 FPS de media, P95 de 6,39 ms, P99 de 8,11 ms y máximo de 9,19 ms. A 120 Hz el presupuesto es de 8,33 ms. Esta muestra breve no acredita estabilidad sostenida a esa frecuencia.

El diagnóstico sintético de densidad a 960 × 540 registró P95 de 0,97 / 1,40 / 1,66 / 1,92 / 2,63 ms para 1 / 2 / 3 / 4 / 8 actores, incluida la limpieza de profundidad. El rendimiento de una partida completa incluye otras etapas y depende de profundidad, área cubierta y oclusión.

Las tres parejas de capturas de partida en 960 × 540 son idénticas byte por byte. La galería local incluye además imágenes sintéticas de ataque, daño y caída obtenidas con el rasterizador real. Pasaron 67 pruebas de biblioteca, 68 del banco headless con cobertura compartida y el diagnóstico manual. Se verificaron los ocho hashes históricos y el frontend pasó cargo check offline. El banco compara resultados autoritativos de Gunplay a 30, 60 y 120 presentaciones por segundo, además de victoria y derrota de Nightfall. Métricas, PPM, resultados y trazas quedan en `build/genesis-hostility-perf-evidence`.

# MS-05 · Performance & Stability Ascension

Base Windows `06feb104`. El candidato local conserva el renderizador, la calidad y las reglas de juego de MS-04. La rama propuesta para validación es `validation/arithmetic-warfare-performance-stability`.

| Bloque | Evidencia local y estado |
|---|---|
| A · Línea base | Logs originales del runner Windows de MS-04. Los recorridos de victoria y derrota tienen duraciones distintas. La matriz de resoluciones, objetivos FPS y perfiles gráficos requiere un runner autorizado. |
| B · Instrumentación | `--gpu-timing` añade entrada, simulación, efectos, intervalo de envío, observación de fences y clasificación de omisiones. Se mantienen las métricas CPU de planos, rig, adquisición, codificación y envío heredadas. |
| C · Sincronización | La referencia registra 64 y 174 omisiones, igual al respectivo contador de fence ocupado. La aplicación limita a un frame en vuelo y descarta un plazo si el fence anterior sigue pendiente. Esto localiza la decisión de descarte. Falta separar el efecto de presentación, GPU y planificación del runner. |
| D–F · CPU/GPU y rig | A/B/A de decodificación de coordenadas para 1/4/8/16/32 actores. Se descartó la caché por su rendimiento en las poblaciones actuales. Se conservan el atlas, los búferes, el skinning CPU y la sincronización. |
| G–H · Estabilidad e input | Resistencia headless con pausas y recreación de sesiones. Medición física de ratón y monitor, RSS sostenida del frontend y memoria GPU pendientes. |
| I · Perfiles | Low/Medium/High ajustan partículas, decals, persistencia, intensidad, sombreado ambiental y luz ambiente. Los tres usan atlas de 512. Se verificó en código que MS-04 acepta referencias a clips compatibles, atlas o color por cara, asociación por estado y matiz de derrota. La validación integrada de MS-04 está registrada en el run 52539579979. |
| J · Resistencia | Se simulan 60, 300 y 900 segundos a 60 Hz a partir de la misma secuencia por tick. Las sesiones de reloj real SDL/D3D12 quedan pendientes. |
| K · Preparación balística | [Auditoría de interfaces](architecture/ballistic-ascension-readiness.md). |
| L · Comparación | Datos brutos A/B/A en el directorio de evidencia. Las medianas son preparaciones CPU de escena sintética, con checksum y sin GPU. |
| M · Regresión | Suite local, trazas y hashes históricos en el catálogo. La validación Windows del candidato se mantiene pendiente. |
| N · Distribución | Workflow y lanzadores preparados. La compilación release GNU local falla por falta de `dlltool.exe`. |

## Comparación CPU

Cinco bloques de 200 preparaciones por caso, precedidos por 30 de calentamiento. Cifras en µs por preparación, medianas de bloque. La carga de más de cuatro actores repite grupos independientes del estudio. La observación en 32 actores no justifica una caché permanente para escenarios que usan 1–4.

| Actores | A | B con caché | A restaurado |
|---:|---:|---:|---:|
| 1 | 59,44 | 67,47 | 52,14 |
| 4 | 234,39 | 245,84 | 188,16 |
| 8 | 575,78 | 421,67 | 482,44 |
| 16 | 825,57 | 811,32 | 834,23 |
| 32 | 1550,64 | 1425,31 | 1528,85 |

La variación entre los dos A limita la interpretación. Frente al promedio de ambos A, B fue aproximadamente 21 % más lento con uno y 16 % con cuatro. Se conservan las correcciones históricas de depth CLEAR, límite de frames en vuelo, diagnóstico SDL con bytes inválidos y presentación de derrota. Cambiar VSync o aumentar frames en vuelo requiere medir primero.

## Regresión y resistencia local

121 pruebas Rust aprobadas y un benchmark manual omitido. Los ocho hashes históricos y las trazas Configuration First y regeneración coinciden byte por byte. El chequeo SDL3 local pasó.

La sonda headless de 900 segundos virtuales recorrió 54.000 ticks, 132 victorias, 132 derrotas y 265 pausas, con contadores idénticos a 30, 60 y 120 FPS. El ejecutable de la sonda registró 5.029.888 bytes de pico de working set mediante GetProcessMemoryInfo. Es un pico de la sonda sin SDL y no es una medida de memoria del juego gráfico ni de estabilidad de memoria durante 15 minutos de reloj real.

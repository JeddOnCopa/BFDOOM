# Hostility Evolution — Fase II

Perfil experimental mediante `--native --hostility-preview`. El render toma las posiciones autorizadas y los estados existentes. Deriva la orientación de la trayectoria e interpola por el arco más corto. El cuerpo de 19 piezas incorpora visor, mandíbula, hombros y rodilleras. E, S y T usan paletas distintas, sombreado direccional y trama pixelada. El jefe conserva su sprite. El avance del ataque usa el temporizador existente. El retroceso corporal y la contracción al morir son poses visuales. El protocolo carece de fases de ataque separadas y orientación explícita.

Mallas y sprites comparten profundidad inversa por píxel. Las columnas de pared limitan la visibilidad. Se conserva el sprite por debajo de 0,35 casillas para casos cercanos. Este umbral puede provocar un cambio visible de representación y la oclusión de puertas bajas puede resultar conservadora. Los volúmenes de impacto continúan definidos por la simulación.

| Requisito | Estado técnico |
| --- | --- |
| AW-045 a AW-047 | Refinamiento del centinela, movimiento y poses derivados del estado, materiales pixelados por familia. |
| AW-048 a AW-050 | Actores simultáneos, profundidad compartida y coherencia espacial. Geometría de cuatro cuerpos probada en banco sintético. |
| AW-051 a AW-053 | Coste medido, regresión determinista y galería comparativa de fotogramas headless. Pendientes fotogramas etiquetados de ataque, daño y eliminación, y aceptación artística y física. |

AW-044 sigue pendiente de referencias del fundador. GENESIS-REPLAY-01 continúa abierta. La galería local en `build/genesis-hostility-evidence/index.html` conserva la comparativa original y añade Fase II a 960 × 540.

## Comparativa local

Mismo artefacto Gunplay Lab 550, 960 rayos, 960 × 540, secuencia automatizada, ritmo objetivo de 60 Hz, sin SDL. Tiempos de procesamiento totales en ms. Los límites cortos son techos de representación; el laboratorio contiene hasta tres actores compatibles.

| Límite | Segundos | FPS | P50 | P95 | P99 | Máximo | Plazos tardíos |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0, sprites | 60,02 | 60,01 | 15,62 | 19,76 | 21,76 | 49,18 | 1164 |
| 1 | 6,05 | 59,55 | 12,36 | 19,77 | 20,81 | 21,26 | 118 |
| 2 | 6,04 | 59,63 | 11,36 | 18,66 | 20,45 | 21,54 | 9 |
| Máximo del laboratorio, límite 4 | 64,98 | 55,43 | 17,08 | 23,99 | 36,02 | 74,81 | 2829 |

P95 de rasterización de actores, 0,61 ms con sprites y 1,44 ms con el límite máximo. La comparación consiste en un pase por configuración. La tabla de profundidad reutilizada requiere 2 027 520 bytes útiles; la VM retuvo 36 904 096 bytes. RSS y presentación SDL quedan pendientes. El banco registra demoras y completa todos los pasos programados.

Pasaron 67 pruebas de biblioteca y 68 del banco headless, con cobertura compartida. Se verificaron los ocho hashes históricos. Los replays incluyen victoria y derrota de Nightfall y comparación de Gunplay a 30, 60 y 120 presentaciones por segundo. Las trazas y los resultados se guardaron en `build/genesis-hostility-ii-evidence/`.

El workflow Windows manual y el empaquetador quedan preparados para autorización independiente. Véase [ejecución](genesis-hostility-evolution-run.md).

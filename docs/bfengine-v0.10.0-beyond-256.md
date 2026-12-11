# BFEngine v0.10.0 — Beyond 256

## Auditoría del checkpoint 4af8107

- `GridEngine` reserva un byte para cada posición de entidad y para el jugador. `Campaign.tile_index` calcula `y * ancho + x`. La cinta de `IndexedBytes` puede reservar más de 256 entradas, pero su argumento sigue siendo un byte.
- `AngularGrid` guarda X e Y en Q4.4 de un byte. Cada eje desborda al cruzar 16 baldosas. El cálculo de candidatos y sus cuatro esquinas ocurre antes de comprobar muros, puertas y ocupantes. Las fracciones y los residuos de movimiento tienen rangos propios.
- El DDA presenta dos límites independientes. La posición lineal y las distancias acumuladas `dx/dy` son bytes. El residuo de decisión compara productos cruzados incrementales y está acotado por la dirección, con independencia de la longitud del rayo. Los límites de proyección se saturan en 255 incluso cuando la geometría requiere mayores distancias.
- Las posiciones también aparecen en el último avistamiento, efectos de puerta, marcadores del minimapa y agrupación de superficies de Glyph Geometry. Dos baldosas con el mismo byte bajo pueden compartir por error una máscara. Las búsquedas de enemigos y los impactos adyacentes necesitan identidad completa.
- El cálculo angular de daño convierte el desplazamiento en magnitud con signo de un byte. Los enemigos aplican daño en contacto cardinal, lo que permite conservar ese cálculo sobre los residuos de coordenadas si la adyacencia se comprueba primero con posiciones completas.
- Los ángulos de 256 pasos, estados de armas, salud, clases de entidades, alturas verticales y temporizadores tienen dominios independientes del tamaño del mapa. La validación y las tres tablas del mundo asumen mapas cuadrados.

La auditoría precede a los cambios del motor. El bundle de recuperación de v0.9.1 se verificó con Git. El árbol de trabajo contiene los cambios válidos de validación Windows de v0.9.1, que quedan fuera del alcance de Beyond 256.

## Decisión

Véase [ADR de direccionamiento espacial](adr-beyond-256-spatial-addressing.md).

## Implementación

Beyond 256 es un perfil adicional de Combat & Momentum. Conserva sus rutinas de armas, movimiento, contacto, animaciones, iluminación, minimapa y final de campaña. El generador emite las ocho instrucciones estándar. El ejecutable SDL3 de v0.9.1 sigue usando el mismo protocolo de entrada y presenta los caracteres y colores emitidos por la VM.

| Estado | Representación |
| --- | --- |
| Jugador, enemigos, puerta animada, último avistamiento, identidades de Glyph Geometry | Dos bytes independientes de columna y fila |
| Movimiento horizontal | Dos palabras little endian en unidades de 1/16 de baldosa. Los bytes bajos conservan la fracción, la fase de animación y el desplazamiento firmado local en contacto |
| DDA | Mismo residuo incremental y regla de desempate por X. La distancia de eje combina la separación inicial y un contador de cruces de 16 unidades |
| Profundidad | Ocho umbrales con la corrección angular anterior. Con FOV de 20° a 110° los umbrales caben en un byte. Una distancia exacta de 256 o más supera todos los umbrales |
| Tabla de mundo | Seis celdas por entrada para terreno, terreno visible, marcador, índice temporal, rastro y carga. Incluye cabecera por fila y fila centinela |
| Altura, orientación, temporizadores y estado de combate | Bytes originales con las constantes de Combat & Momentum |

Las tablas comienzan en la celda 8232 a 33 × 21. Reservan respectivamente 3750, 6534 y 14406 celdas en Small, Medium y Large. Las cotas exclusivas de cinta son 11982, 14766 y 22638. Un mapa 64 × 64 con la misma distribución requeriría 33582 celdas y excedería las 30000 del frontend existente. No se genera un artefacto 64 × 64.

En el DDA cada cruce cambia la fila o la columna, sin convertir la baldosa a un índice lineal. Una periferia cerrada limita el recorrido a la suma de los cruces posibles por eje. Cada visita hace una búsqueda segmentada en el terreno y comprueba la identidad completa de las entidades. La VM optimizada agrupa desplazamientos y transferencias. Un intérprete convencional también debe ejecutar los desplazamientos individuales de cinta, incluidos los saltos de cabecera de una fila a la siguiente. Las cuatro esquinas de colisión se calculan sobre coordenadas completas antes de consultar terreno y ocupantes. El margen del perímetro y los pasos existentes mantienen cada consulta dentro de sus celdas asignadas.

### Contratos de emisión

- `WordMath` usa dos operandos adyacentes por palabra y exige direcciones disjuntas entre entradas y salida. Inicialización, copia, suma, resta y desplazamiento firmado de byte operan módulo 65536. Comparación, igualdad y cero son sin signo. `scale_byte` y `index` convierten bytes a palabra, usando multiplicación constante y suma con acarreo. Los temporales se limpian al salir de su ámbito. Cada rutina acepta cualquier posición inicial conocida por el emisor y deja el puntero en la posición registrada por él.
- `SegmentedBytes` requiere fila y columna dentro del mapa y carriles de recorrido inicialmente en cero. Lee, escribe o limpia el plano indicado y vuelve al índice de la primera cabecera antes de entregar el resultado. El camino se limpia en el retorno. Las pruebas convencionales y optimizadas comparan el puntero final, la cinta completa y la salida.
- `TileColumns` escribe los dos componentes en tablas paralelas por columna de pantalla. La agrupación de superficies compara ambos componentes y conserva el escalado de Glyph Geometry al cruzar segmentos.

## Mapas y trazabilidad

| Mapa | Evidencia |
| --- | --- |
| Boundary Lab · 24 × 24 | Cruce del índice 255, munición, llave, puerta cerrada y apertura, salto, agachado y victoria mediante replay |
| Extended Arena · 32 × 32 | Cruce de la coordenada subcelda 255, combate con arma adquirida, recarga, victoria y derrota |
| Stress World · 48 × 48 | Perfil experimental. La regresión prueba el tercer segmento subcelda y un muro lejano en un rectángulo 48 × 24 |
| Rectangulares 16 × 32, 32 × 16, 24 × 32 y 32 × 24 | Identidades 255 y 256, último índice, lectura, escritura, borrado y equivalencia de las dos VM |
| Rayos anchos | Puerta y enemigo oculto después del límite de distancia. Catorce direcciones sobre un mapa 32 × 24 comparadas con el oráculo independiente |

Los replays viven en `bfdoom/beyond_routes.py`. El oráculo genera y ordena intersecciones geométricas mediante fracciones exactas en las pruebas. Las reglas de juego y de visibilidad se ejecutan en Brainfuck. La regresión histórica volvió a aprobar 83 pruebas. Los artefactos Doom, Realtime, Glyph, Immersion, Expansion y Combat & Momentum conservan sus SHA-256 históricos.

Las ocho pruebas nuevas aprobaron tras optimizar las distancias del DDA. La suite histórica tardó 404,614 s y la suite nueva 47,836 s. La comparación con la VM convencional se limita a las sondas acotadas de direccionamiento. Los replays de campaña se ejecutaron con la VM Python optimizada. Se reutilizó el binario Windows x64 MSVC de v0.9.1, con cinco pruebas Rust aprobadas en su validación original. El código Rust queda fuera del cambio.

## Artefactos

| Archivo en `build/` | Bytes | SHA-256 |
| --- | ---: | --- |
| `beyond-256-small.bf` | 32922497 | `40affb6bcf7cc0ee70722253157b732465642b9b077c97e45c4ff281f5bae96b` |
| `beyond-256-medium.bf` | 33065833 | `94b27e3d9fd712b96b109da9fd26959b9e34282ec6d86c59e17e3ba92d9294b4` |
| `beyond-256-large.bf` | 33418776 | `cde8fcca24638527ca0b57a151747f1f4be2c82203511888950cc4d9ce6b5e7d` |

El benchmark vuelve a generar y comparar byte por byte los tres artefactos y comprueba su alfabeto de instrucciones. La primera disposición de tablas separaba los búferes de pantalla de las celdas que los consultan. La distribución definitiva coloca el mapa después de esos búferes. Eso redujo el artefacto Medium de 82,7 MB a 33,1 MB. La segunda optimización mantiene constante la separación inicial de cada eje y suma un cruce por iteración. La conversión a distancia de proyección ocurre una vez por impacto.

## Rendimiento

Se usó el mismo ejecutable Windows x64 MSVC de Combat & Momentum, con el controlador SDL dummy y presentación software, 33 × 21 y escenas iniciales sin entrada. Las pruebas cortas duran cinco segundos. Simulación y presentación aparecen como P95. VM indica memoria retenida por la VM, sin incluir el proceso completo.

| Mundo | FPS | Render mediana / P95 / máximo (ms) | Simulación P95 (ms) | SDL P95 (ms) | VM (bytes) | Generación (ms) | Pulsos descartados |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 16 × 16 | 29,99 | 14,00 / 22,04 / 25,56 | 0,065 | 1,49 | 73467200 | 292 | 0 |
| 24 × 24 | 30,00 | 20,11 / 28,22 / 32,20 | 0,044 | 1,16 | 73573952 | 387 | 0 |
| 32 × 32 | 30,00 | 18,98 / 27,35 / 33,91 | 0,047 | 1,38 | 111353024 | 400 | 0 |
| 48 × 48 | 29,99 | 22,15 / 34,21 / 51,69 | 0,044 | 1,58 | 111437360 | 457 | 0 |

El tiempo adicional de arranque y cierre fue de 173, 176, 185 y 193 ms, respectivamente. Se estima restando la duración informada por SDL del tiempo de pared del proceso. La CLI existente no instrumenta la inicialización por separado. El P95 de render de Medium fue 32,17 ms antes del cambio al contador de cruces y 27,35 ms después en dos muestras cortas. La variación del host impide atribuir toda la diferencia a la optimización. [Datos completos](bfengine-v0.10.0-sdl-benchmark.json)

Boundary Lab completó 60,018 segundos activos, 1790 fotogramas, 29,82 FPS y un pulso descartado. Su P95 de render fue 35,19 ms. En la primera prueba sostenida de Extended Arena, los enemigos terminaron la partida ociosa a los 38 segundos. El objetivo de render P95 inferior a 25 ms queda pendiente. Large mantiene carácter experimental, y la aceptación física de esta iteración corresponde al fundador.

Conservar Medium como perfil de prueba recomendado. Antes de subir la resolución o el área de mapa, medir un recorrido físico de 60 segundos con combate y comparar las búsquedas segmentadas y la composición con el presupuesto de render.

## Ejecución

Desde la raíz del repositorio, usa el ejecutable Windows x64 de Combat & Momentum autorizado en tu entorno.

```powershell
python -m bfdoom.build --map beyond-256 --world-size medium
& .\bfsdl.exe --combat-input .\build\beyond-256-medium.bf
```

`--world-size` acepta `small`, `medium` y `large`. La selección del mapa es independiente de `--profile`, que ajusta el viewport. Los artefactos presentados usan 33 × 21. Las pruebas permanecen accesibles con:

```powershell
python -m unittest discover -q
python tools/benchmark_beyond.py .\bfsdl.exe --sustained --report build\beyond-benchmark.json
```

## Recuperación

| Checkpoint local | Commit |
| --- | --- |
| `restore/bfengine-v0.9.1-combat-momentum` | `4af8107` |
| `restore/bfengine-v0.10.0-multibyte` | `c64f6f8` |
| `restore/bfengine-v0.10.0-world-addressing` | `308a104` |
| `restore/bfengine-v0.10.0-raycasting` | `06e18d7` |
| Final | `restore/bfengine-v0.10.0-beyond-256` y `feature/beyond-256` |

El bundle `build/bfengine-v0.10.0-beyond-256.bundle` permite recuperar la rama y los checkpoints. Los artefactos se regeneran desde las fuentes. La rama de trabajo previa conserva sus cambios de validación nativa y su índice.

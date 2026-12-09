# Arquitectura y verificación de BFDOOM

## Componentes

| Archivo | Responsabilidad |
| --- | --- |
| `bfdoom/vm.py` | Compilador genérico y máquina virtual Brainfuck. Resuelve saltos, agrupa movimientos y sumas, y reduce bucles lineales con decremento unitario. Conserva los límites de cinta al optimizar. |
| `bfdoom/emitter.py` | Emite las ocho instrucciones. Administra direcciones, celdas temporales, bifurcaciones, transferencias y lecturas indexadas. |
| `bfdoom/build.py` | Describe los dos mapas y emite el estado inicial, los turnos, los rayos y la salida de pantalla. |
| `bfdoom/__main__.py` | Lee bytes, vacía la salida antes de pedir entrada y convierte el byte 12 en un redibujado de terminal interactiva. |
| `doom.bf` | Programa completo del mapa predeterminado. Se ejecuta sin cargar el generador. |
| `tests/` y `benchmark.py` | Pruebas unitarias, de integración y de sistema, y medición repetible. |

La VM usa 30 000 celdas de 8 bits inicializadas a cero, índices de cinta desde cero y EOF representado por cero. El programa usa las primeras celdas para el jugador, los centinelas y el framebuffer. Las coordenadas se representan mediante el índice lineal `y * 8 + x`. Cada casilla del mapa tiene cuatro celdas que contienen el valor, un contador, una marca y un resultado temporal. Una lectura consume una copia del índice desplazándose hacia la derecha, copia el valor y lleva el resultado de vuelta por las marcas, que borra al retroceder. El borde de paredes asegura que los índices de las consultas permanezcan dentro del mapa.

## Rayos y turnos

Cada fotograma activa 17 rayos desde el centro de la casilla del jugador. Las pendientes laterales son los enteros de −8 a 8, con velocidad longitudinal común de 8 unidades por pulso. Una casilla mide 32 unidades. El primer cruce longitudinal llega tras dos pulsos y los siguientes separados por cuatro. El contador lateral empieza en 16 y se descuenta según la pendiente de la columna. Al llegar a cero, avanza una casilla lateral y se recarga con 32. Se procesa primero el cruce lateral cuando ambos ocurren en el mismo pulso, incluidos los empates de esquina. Brainfuck actualiza estos contadores y consulta cada casilla cruzada hasta encontrar la primera superficie. El mismo número de pulsos longitudinales que determina la altura de la columna selecciona el carácter de la pared. El rayo central guarda el centinela visible para resolver un disparo en el siguiente turno.

El juego dibuja el estado actual y lee una acción válida. Después de aplicar la acción, cada centinela vivo intenta patrullar horizontalmente cada tres turnos. Si tiene el paso bloqueado, invierte su rumbo. Un centinela causa un punto de daño por turno si está junto al jugador en una dirección cardinal. El juego vuelve a dibujar y evalúa la salida y la salud. Las teclas no asignadas consumen entrada sin avanzar el turno.

El ejecutor y el compilador son genéricos. Las dos rutas de victoria, la derrota y el HUD se verifican usando los bytes producidos por la VM. La prueba sin optimizaciones compara todos los bytes de partidas completas de victoria y derrota ejecutando las operaciones Brainfuck de una en una.

## Trazabilidad

| Funcionalidad | Prueba automatizada |
| --- | --- |
| Instrucciones, bucles, EOF, desbordamiento y límites | `VirtualMachineTests` |
| Aritmética del emisor y lectura indexada del mapa | `test_indexed_reads_preserve_values_and_trail` |
| Artefacto reproducible y alfabeto Brainfuck puro | `test_artifact_is_reproducible_and_pure` |
| Raycasting, ASCII, rotación y orientación en HUD | `test_rendering_and_turns`, `test_vm_equivalence_through_victory_and_defeat`, `RaycastTests` |
| Movimiento, paredes y ocupación de casillas | `test_wall_collision_and_reverse`, `test_strafing_and_enemy_collision` |
| Mapas 2D | `test_alternate_map_is_playable`, `test_wall_collision_and_reverse` |
| Patrulla y daño de los centinelas | `test_enemy_patrol_uses_turns`, `test_strafing_and_enemy_collision`, `test_defeat` |
| Disparos, impactos, fallos y munición | `test_shot_hit_miss_and_ammo_floor` |
| Victoria, derrota y fin de entrada | `test_exit_is_locked_until_enemies_are_defeated`, `test_defeat`, `test_ignores_unknown_bytes_and_exits_on_eof_or_x` |
| Ejecución del artefacto mediante CLI de Windows | `test_cli_runs_artifact_via_byte_streams` |

## Rendimiento hist?rico de la auditor?a

Medición local en Windows AMD64 con Python 3.15.2. El artefacto ocupa 1 890 854 bytes. La VM optimizada lo compila a 33 493 operaciones internas. La latencia mide la ejecución hasta la siguiente lectura de entrada, o hasta la salida final, con entrada y salida en memoria.

| Ejecución | Fotogramas | Compilación mediana | Fotograma mediano | P95 |
| --- | ---: | ---: | ---: | ---: |
| `py benchmark.py` | 84, siete partidas | 471,4 ms | 10,86 ms | 32,33 ms |
| `py benchmark.py --plain --rounds 1` | 1 | 1 673,4 ms | 2 851,50 ms | — |

El máximo de la serie optimizada fue 34,19 ms. La prueba sin optimización mide un solo primer fotograma y sirve como referencia para el coste de ejecutar las instrucciones individualmente. Las cifras dependen del equipo y excluyen el repintado de la terminal.

## Límites de la primera versión

- Movimiento por casillas, cuatro orientaciones y turnos discretos.
- Vista de 17 × 11 caracteres con alturas discretas, techo vacío y suelo punteado.
- Dos mapas fijos de 8 × 8 seleccionables al generar el artefacto. Ambos comparten el esquema de posiciones iniciales.
- Los centinelas se proyectan como superficies de casilla. El marcador de salida es opaco al raycasting y se puede pisar antes de desbloquear la victoria.
- Al agotar la munición con centinelas vivos, la partida sigue en curso y se puede salir con `x`.

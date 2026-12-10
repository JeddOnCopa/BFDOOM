# Arquitectura y verificación de BFDOOM

Consulta la [separación de BFEngine en v0.3.0](engine-separation.md) para la arquitectura actual.

## Campaña

El artefacto predeterminado incluye tres niveles. El generador emite una sola copia del bucle de juego y del raycaster. Al avanzar, Brainfuck sobrescribe la tabla activa de 64 casillas, inicializa las dos ranuras de enemigos y reinicia posición, orientación, llave, objetivo y relojes del nivel. Las armas, la salud, la munición, el color y las estadísticas persisten. Las dos variantes de v0.2.0 se siguen generando mediante `--map base` y `--map crossing`.

`campaign.py` emite las reglas de la campaña y `levels.py` contiene las tres configuraciones estáticas. Las casillas mutables guardan un byte de terreno. Quitar un objeto o abrir una puerta borra su byte mediante el recorrido indexado, sin mover ni copiar el mapa entero. La llave de cada nivel abre todas las puertas de ese nivel y se conserva hasta el cambio de mapa. Las reservas y los contadores finales saturan en 99. La escopeta se recoge con dos cartuchos cargados y mantiene su propia reserva.

El disparo usa el primer objetivo del rayo central. Paredes, puertas cerradas y salidas son opacas. Los objetos permiten el paso del rayo y se dibujan debajo del centro. El minimapa muestra terreno, objetos y orientación del jugador. La vista muestra enemigos vivos con sus glifos. Brainfuck genera el HUD, los mensajes, el color opcional y las estadísticas. La VM sigue ejecutando el mismo lenguaje de ocho instrucciones.

### Orden de un turno

1. Se aplica la acción del jugador. Un disparo resuelve el daño antes de que pueda actuar un enemigo. La selección de un arma distinta, la recarga que transfiere munición y la apertura de una puerta con llave consumen un turno. Las teclas de inventario inválidas y el cambio de color no lo consumen.
2. Las ranuras de enemigos se actualizan en orden de mapa. Cada intento consulta la ocupación actualizada por las ranuras anteriores. Una pared, puerta, salida, enemigo vivo o jugador bloquea su paso y provoca una inversión de sentido. Cada movimiento del acechador se comprueba por separado.
3. Los centinelas prueban un paso horizontal cada tres turnos y atacan por adyacencia cardinal con un punto. Los acechadores intentan dos pasos horizontales cada turno y atacan con un punto. Los tanques intentan un paso vertical cada cuatro turnos y atacan con dos puntos. Cada enemigo ataca a lo sumo una vez, tras su movimiento. Al caer el jugador, se omiten las ranuras restantes.
4. THE COMPILER permanece inicialmente fijo y puede atacar por adyacencia cada tres turnos. Al quedar con 1 a 6 HP activa una sola vez la segunda fase, donde intenta un paso horizontal cada dos turnos y ataca por adyacencia cada turno. Ambas fases hacen dos puntos.
5. Se dibuja el estado nuevo. Una casilla de salida activa la transición cuando no quedan enemigos y el jugador sigue vivo. La primera y segunda salida cargan otro nivel. La tercera muestra la victoria y las estadísticas.

El motor actual genera niveles de 8 × 8 con dos ranuras de enemigos simultáneos. La orientación es cardinal y la vista es de 17 × 11. Consulta el [informe de campaña](campaign-report.md) para las pruebas y mediciones.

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

## Cargador y reserva de v0.2.0

El cargador empieza lleno con seis balas. La reserva empieza con doce. Una recarga transfiere una bala a la vez hasta llenar el cargador o agotar la reserva. Si se transfiere al menos una bala, se ejecuta el turno de los enemigos. Recargar sin espacio o sin reserva, o disparar con el cargador vacío, no avanza el turno.

Cada mapa tiene una recogida `A`. La casilla es transitable y no detiene los rayos. Al entrar, una celda de disponibilidad se borra y se añaden seis balas a la reserva. La casilla sigue siendo transitable y deja de dibujarse como `A`. El HUD convierte la reserva a decimal en Brainfuck.

Las rutas de regresión son `ffddffrwwwww` para victoria en el mapa base, `ffddffrwwwwwd` en el alternativo y `fddwwwwr............` para derrota. El artefacto de v0.2.0 usa 490 celdas y contiene 2 061 968 instrucciones.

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
| Disparos, impactos y límite inferior del cargador | `test_shot_hit_and_magazine_floor` |
| Conservación, recarga parcial y reserva insuficiente | `test_reload_conserves_rounds_and_handles_insufficient_reserve` |
| Recarga inválida y ataque enemigo durante una recarga válida | `test_reload_full_magazine_does_not_advance_enemy_turn`, `test_reserve_exhaustion_rejects_reload_without_advancing_turn`, `test_valid_reload_allows_adjacent_enemy_to_attack` |
| Recogida visible y de un solo uso | `test_pickup_is_visible_and_collectible_once` |
| Victoria, derrota y fin de entrada | `test_exit_is_locked_until_enemies_are_defeated`, `test_defeat`, `test_ignores_unknown_bytes_and_exits_on_eof_or_x` |
| Ejecución del artefacto mediante CLI de Windows | `test_cli_runs_artifact_via_byte_streams` |

## Verificación de v0.2.0

Las 28 pruebas pasaron en Windows 11 con Python 3.15.2. Las partidas completas de victoria y derrota produjeron la misma salida en la VM optimizada y en la convencional. El SHA-256 reproducido de `doom.bf` es `17579f608e97ee96541698d8399e56cb6e0614fad2fdd82075097b722dd4ce5d`.

Con `python benchmark.py --workload victory --rounds 3 --warmup 1`, la VM optimizada registró una mediana de 9,00 ms por fotograma y un P95 de 12,19 ms. Con `--workload defeat` y los mismos parámetros, la mediana fue 5,25 ms y el P95 fue 10,97 ms. La medición usa E/S en memoria.

## Rendimiento histórico de v0.1.0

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

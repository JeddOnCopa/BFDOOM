# Combat Intelligence & Feedback

## Arquitectura

BF conserva salud, munición, cadencia, guardia, daño, muerte y finales. Con `--combat-intelligence-preview`, Rust elige el objetivo de navegación del centinela BFN v3 y mantiene la autoridad existente sobre su cuerpo continuo. La coordenada discreta del core queda como objetivo histórico de patrulla. Consultas de impacto, colisión y presentación siguen leyendo el mismo cuerpo. BFN y BFS conservan su contrato y los artefactos históricos no cambian.

La navegación distingue patrulla, alerta, persecución, búsqueda, recuperación y muerte. Un impacto corroborado en un centinela vivo abre la alerta. La detección usa línea de visión a cinco casillas sin cono orientado. Al perder contacto, se conserva la última posición durante 150 ticks. BFS de cuatro direcciones usa desempate fijo y reutiliza la siguiente celda. El barrido existente valida paredes, puertas, jugador y otros actores. Brainfuck inicia y resuelve el ataque histórico. Durante su fase confirmada, la navegación mantiene la posición.

## Parámetros y trazabilidad

| Requisito | Cambio y evidencia |
| --- | --- |
| AW-054 | Límite anterior de 18 subunidades por eje y tick, 4,22 casillas/s en un eje. E experimental usa un presupuesto Manhattan de 6/8/5 en patrulla/persecución/búsqueda, 1,41/1,88/1,17 casillas/s en un eje. El turno enemigo se emite cada 30 ticks. E cambia meta discreta cada tres turnos, S puede cambiar dos veces por turno y T cambia cada cuatro. S, T y Z conservan su comportamiento. |
| AW-055/056 | Mayor amplitud de piernas proporcional a la distancia. Ejecución de ataque reforzada y retorno según el temporizador BF. La fase se publica después del daño, por lo que una preparación sincronizada sigue pendiente. Captura del ataque desde la partida headless. |
| AW-057/058 | Bordes con desvanecimiento. La dirección procede del contacto BFS y exige descenso confirmado de salud en la cinta. Daño sin contacto observado produce solo la franja general. |
| AW-059/061 | Hitmarker de siete ticks con desvanecimiento al confirmar descenso de HP del objetivo BFS. Incluye armas de fuego y cuchillo. Banda estable a un HP. Pruebas de bloqueo, fallo, impacto, caducidad y centro visible. |
| AW-062 a AW-065 | Prueba de persecución, rodeo, memoria, recuperación y muerte. Replay por perfil con la misma cinta, salud, munición, posiciones y respuestas espaciales a 30/60/120 presentaciones por segundo. |

Editar `bfsdl/src/navigation.rs` para velocidades, detección y búsqueda. Los tiempos, colores e intensidad están en `bfsdl/src/combat_feedback.rs` y las poses en `bfsdl/src/hostility.rs`. El indicador respeta `--reduced-effects` y admite alternativa acromática mediante `--mono`.

## Reproducción

Compilar `bfsdl` con Cargo release y preparar Gunplay Lab y los fixtures Nightfall del workflow manual. Ejecutar `cargo test --locked --release --manifest-path bfsdl/Cargo.toml -- --include-ignored` con `BFENGINE_NATIVE_FIXTURES` apuntando a los fixtures. Para el banco headless optimizado activar `BFENGINE_BENCH_PACED`, `BFENGINE_BENCH_GUNPLAY`, `BFENGINE_BENCH_INTELLIGENCE`, `BFENGINE_BENCH_REPEAT` y `BFENGINE_BENCH_HOSTILITY=4`, y pasar `gunplay-lab-550.bf native960 3602 -`.

La pasada headless duró 60,03 s a 960 × 540, 60,01 FPS de media, P50 5,83 ms, P95 7,55 ms, P99 9,18 ms, máximo 12,42 ms. Sin inicios tardíos y sin descartes por diseño del banco. Reinició cuatro rondas tras derrota. RSS máximo muestreado 63,72 MB. Consultas espaciales agregadas P95 0,016 ms por frame y etapa de actores P95 0,637 ms. Las mediciones disponibles no aíslan navegación, detección ni efectos. El workload y el entorno difieren de Windows SDL dummy.

La aceptación anterior cerró AW-BUG-001 y aceptó AW-048, AW-049 y AW-060. AW-044 y GENESIS-REPLAY-01 siguen abiertas. El [perfil y la ejecución Windows](genesis-combat-intelligence-run.md) quedan preparados para validación separada. Se conserva el sprite próximo a 0,35 casillas.

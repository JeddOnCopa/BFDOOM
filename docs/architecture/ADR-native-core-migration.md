# ADR — Migración incremental del núcleo

**Estado:** aprobado por el fundador. Implementación parcial.

Arithmetic Warfare pasó del FPS ASCII de BFDOOM a descriptores binarios, raycasting Rust y un puente espacial. La cinta todavía gobierna gran parte de la partida. Sustituir todo a la vez eliminaría la referencia necesaria para detectar divergencias. Mantener indefinidamente BF como autoridad conservaría la dependencia entre cambios de reglas y generación de programas masivos.

Se adopta un núcleo Rust tipado integrado por incrementos, con BF como referencia independiente. El primer contrato diferencial normaliza únicamente campos comparables y devuelve el primer tick divergente. No adapta la cinta histórica a las estructuras internas de Rust. La selección de núcleo en la CLI quedará disponible cuando exista un escenario jugable completo. El launcher histórico mantiene su ruta actual en esta fase.

El primer corte separa reloj lógico, estado de armas y daño verificado de la presentación. Antes de migrar física y campaña se necesitan replays que cubran los límites de cada responsabilidad. Se mantienen BFVM, BFN, BFS, BFG y los generadores. Revertir consiste en seleccionar la ruta histórica o recuperar la referencia anterior. No hay una mejora de rendimiento demostrada en esta fase.

## Matriz de migración

| Responsabilidad | Autoridad y contrato actual | Validación y estrategia |
| --- | --- | --- |
| Reloj y entrada | SDL acumula tiempo con `bfvm/src/live.rs`. `bfdoom/realtime.py` consume pulsos y acciones, aplica pausa y avanza ticks. | Reusar entrada y reloj de plataforma. Contrato de tick determinista, sin tiempo de pared en reglas. |
| Jugador y física | `bfdoom/realtime.py`, `bfdoom/native.py` y generadores de movimiento conservan posición, postura y velocidades en cinta. BFS consulta huellas en `spatial_protocol.rs`. | Reusar barrido `spatial.rs`. Probar salto 450/550/650 ms, crouch, slide y techos antes de sustituir. Riesgo alto por orden de acciones. |
| Armas, salud y cadencia | `realtime.py`, `combat.py`, `native.py` mantienen cargadores, reservas, temporizadores y residuos por actor. BFS devuelve ID y banda de distancia. | Comparar por tick HP, munición y cadencia. Separar daño confirmado de consulta. Preservar residuos 41/40 por objetivo. |
| Entidades e IA | `campaign.py` aplica turnos y ataques. `spatial_protocol.rs` gobierna cuerpos y `navigation.rs` el objetivo del centinela para el perfil experimental. | Transferir decisiones BF después de validar un encuentro completo. Reutilizar barrido, navegación y orden estable. |
| Eventos | `combat_feedback.rs` correlaciona respuestas BFS con deltas de cinta. Las fases de actor salen por BFN. | Emitir eventos al confirmar el cambio, con ID y tick. Evitar deducir daño de efectos. |
| Mundo y campaña | Generadores Python emiten contenido y lógica BF. BFN lee casillas y nivel. La cinta conserva puertas, recogibles, derrota y victoria. | Convertir recursos existentes y validar Nightfall y transiciones. GENESIS-REPLAY-01 sigue abierta. |
| Presentación | `bridge.rs` proyecta cinta a `World`. `native.rs`, `hostility.rs`, `viewmodel` y `hybrid.rs` renderizan. `main.rs` y `interface.rs` administran SDL, menú y preferencias. | Separar la fuente de casillas y HUD de BFN antes de conectar el nuevo núcleo. Comparar fotogramas controlados. |
| Patrimonio | BFVM controla cinta y puntero. BFG transporta celdas visuales, BFN descriptores de lectura y BFS consultas. Python genera y verifica artefactos. | Ejecutar herramientas históricas sin mover archivos. Preservar hashes, bundles, replays y ejecutables validados. |

## Actualización Phase II

| Responsabilidad | Transferida o preparada | Contrato pendiente |
| --- | --- | --- |
| Jugador | Estado de movimiento, postura y tiempo de salto tipado. Huella y barrido compartidos. Replay de 270 ticks con BFN como fixture. | Salud entrante, interacción con entidades y reloj de sesión completo. |
| Combate | Inventario, cambio de arma y bloqueo de disparo ligados al jugador. Cobertura diferencial por arma con las dependencias descritas en la guía. | Dispersión nativa y equivalencia de partidas completas. |
| Mundo | Mapa AWMAP v1 con casillas y spawns de Gunplay Lab. Python genera el recurso fuera de ejecución. | Mutaciones de puertas y objetos, progresión y IA funcional. |
| BF Heritage | BFVM y los protocolos conservan su lugar. | Terminales Brainfuck aisladas y validadas por Rust en una fase futura. |

## Actualización Phase III

| Responsabilidad | Autoridad nativa en Gunplay Lab | Paso siguiente |
| --- | --- | --- |
| Casillas, llave y objetos | `native_map.rs` conserva terreno, `native_world.rs` aplica cambios de escenario y `native_core.rs` conserva el inventario. Diferencial de 112 ticks. | Validar transición entre mapas y objetivos de campaña. |
| Impactos y enemigos | Resolución espacial Rust, dispersión compartida y daño en `CombatCore`. Navegación, patrulla, contacto y derrota en `Lab`. Diferencial acotado para fusil y cuchillo. | Replays de navegación largos, cobertura de guardia y esquinas, jefe y campaña. |
| Presentación | `LabSnapshot` y `WorldEvent` forman la superficie de lectura. | Adaptar raycaster, HUD y animaciones. Mantener selección histórica predeterminada. |

## Actualización Phase IV

| Responsabilidad | Integración | Pendiente |
| --- | --- | --- |
| Presentación | LabSnapshot presta terreno y estado al renderizador histórico. WorldEvent activa animaciones e indicadores por tick. Se verificó el framebuffer sin .bf. | Validar presentación SDL/MSVC, paridad del minimapa y golpe visual de guardia. |
| Entrada | Perfil experimental con Controls, Bindings, reloj de 60 Hz y planificador SDL3. | Sesión física de controles y pantalla completa. |
| IA | DDA compartido con el contrato histórico de empate X primero. | Replays extensivos de campaña, sin cambiar dificultad. |

## Actualización Phase V

| Responsabilidad | Autoridad y avance | Pendiente |
| --- | --- | --- |
| Sesión | Navigation gobierna pausa, confirmación, salida y resultado; Lab conserva la simulación y los contadores. | Validar la interacción SDL del candidato nuevo. |
| Presentación | LabSnapshot conserva el HUD y WorldEvent activa el impacto de guardia. Descubrimiento con DDA y terreno mutable. | Aceptación visual y equivalencia completa del mapa. |
| Campaña | Tres recursos Nightfall convertidos y jefe identificado por familia en AWMAP. | Transiciones, fases nativas del jefe y replay de victoria equivalente. |

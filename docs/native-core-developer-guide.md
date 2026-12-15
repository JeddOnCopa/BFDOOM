# Guía de desarrollo del núcleo Rust

## Estado actual

El núcleo histórico sigue siendo el ejecutable jugable. El nuevo `bfsdl/src/native_core.rs` es un primer corte del núcleo funcional. Tiene reloj lógico a 60 Hz, entrada por tick, munición, recarga, cadencia, daño, salud de objetivos y eventos tipados. Tiene un resolver que acepta cuerpos, obstáculos y una cámara de punto fijo. Comparte la proyección de disparo y las intersecciones aceptadas. Las posiciones de la cámara y los cuerpos aún las aporta el llamador.

`CombatCore::step` recibe entradas y una consulta de puntería, aplica reglas y emite los eventos en orden. `Snapshot` ofrece los campos comunes del corte. Una comparación se detiene en el primer tick con diferencias. Si se confirma el objetivo, la simulación aplica el daño y emite eliminación solo cuando la salud llega a cero. El fusil guarda el residuo por objetivo. Una inicialización nueva parte de residuos cero.

La prueba diferencial de pistola usa el programa histórico Gunplay Lab durante 160 ticks. El host BF entrega la consulta de impacto como fixture compartido para aislar cadencia, munición, recarga y daño. El resolver nativo se prueba por separado con volúmenes y obstáculos sin BFVM. Por ahora la CLI, el HUD y el render siguen leyendo la partida histórica. La salud del jugador solo se inicializa en el nuevo corte y la simulación nativa todavía carece de ataques enemigos, movimiento, puertas, pickups, inventario completo y campaña.

## Dónde realizar cambios

- `bfsdl/src/native_core.rs` contiene los tiempos y las reglas migradas. Sus valores replican la referencia y requieren una prueba diferencial antes de ajustarse.
- `bfsdl/src/spatial.rs` contiene huellas, barridos e intersecciones. Las coordenadas usan 256 subunidades por casilla.
- `bfsdl/src/spatial_protocol.rs` contiene alcance, distancia de caída de daño y adaptación BFS. Se comparte el cálculo de extremo del disparo.
- `bfsdl/src/navigation.rs` conserva la persecución y búsqueda del centinela usada por la ruta histórica experimental.
- `tools/visual_benchmark.rs` contiene el replay comparativo `native_pistol_slice_matches_brainfuck_tick_by_tick`. Para depurar una diferencia, inspeccionar el tick, la entrada y los dos snapshots antes de modificar reglas.

## Compilación

```powershell
cargo test --locked --release --manifest-path bfsdl/Cargo.toml
$env:BFENGINE_NATIVE_FIXTURES = (Resolve-Path ..).Path
cargo test --locked --release --manifest-path bfsdl/Cargo.toml --test native_replay native_pistol_slice_matches_brainfuck_tick_by_tick -- --ignored
```

Ejecutar desde el worktree. Ajustar `BFENGINE_NATIVE_FIXTURES` si los artefactos están en otro directorio. El workflow histórico de Combat Intelligence contiene los comandos exactos de generación de los fixtures. Para reproducir la partida histórica usar la distribución validada, su `RUN.md` y el checkpoint `c4a69b2`.

## Patrimonio Brainfuck

BFDOOM comenzó como un FPS ASCII con las ocho instrucciones de Brainfuck y celdas de ocho bits. BFVM agrupó instrucciones y resolvió saltos. BFG transportó celdas de representación. BFN añadió una vista de solo lectura del mundo para el raycaster Rust y BFS permitió que la cinta pidiera consultas espaciales. Así se conservaron reglas, replays y artefactos, a costa de mantener un contrato de memoria y reconstruir programas voluminosos al cambiar reglas. Esta migración separa esas reglas mediante tipos explícitos. Python conserva generación, verificación histórica, captura de evidencias y empaquetado.

[Registro de decisión y matriz](architecture/ADR-native-core-migration.md)

## Phase II — Jugador y contenido

`native_player.rs` migra entrada, orientación, movimiento horizontal, velocidades, resto firmado histórico, postura, sprint, slide, recuperación, guardia, ADS y arco vertical. Usa la misma huella de jugador y el barrido Rust por ejes. En cada eje rechaza el desplazamiento completo si el barrido no llega al destino, como la consulta histórica. Conserva los perfiles de 27, 33 y 39 ticks y la altura de 160 subunidades. `CombatCore::step_player` entrega el ojo anterior al avance vertical a la consulta de combate y aplica el bloqueo de disparo. El inventario conserva munición por arma y un cambio pendiente de 15 ticks.

El replay de jugador compara 270 ticks de 550 ms, posiciones y alturas, giro horizontal y vertical, movimiento lateral y diagonal, choque y desplazamiento tangencial, sprint, slide, crouch, recuperación, ADS, guardia y munición durante Sprint-to-Fire. Usa las casillas de BFN como fixture de comparación. Además, las pruebas sin BFVM cubren tres duraciones, techo bajo y movimiento determinista sobre el mapa AWMAP. El diferencial de combate cubre pistola; escopeta usa respuestas BFS para cuatro distancias; fusil y cuchillo comparan selección, cadencia, consumo y recarga aplicable. No compara todavía una secuencia de impactos de fusil o cuchillo desde puntería nativa con el host histórico. La dispersión dependiente de movimiento sigue en el host histórico.

`native_map.rs` valida la conversión AWMAP v1 de Gunplay Lab, generada por `tools/export_native_lab.py`. Lee las casillas y spawns, y representa puertas, llaves y recogibles como tipos. La prueba verifica el barrido contra el límite del mapa sin ejecutar Brainfuck. Todavía faltan mutaciones de puertas y objetos, ataques enemigos, salud entrante, navegación autoritativa del mundo, progreso y render. El perfil de CLI queda pendiente de un escenario jugable.

### Patrimonio interactivo

Se preserva BFVM para un futuro subsistema de terminales, acertijos y mensajes que ejecute programas auténticos con límites independientes de memoria e instrucciones. Rust deberá validar los resultados y programar la ejecución fuera del camino crítico de simulación. Esta fase conserva la infraestructura histórica y no incorpora terminales ni acertijos.

Verificación de este bloque: 76 casos de biblioteca, 79 del banco con cobertura compartida, 8 pruebas de semántica BFVM compiladas directamente contra sus módulos y ocho hashes históricos. El Cargo completo de BFVM no enlazó con la toolchain GNU local porque falta `dlltool.exe`. El chequeo offline del frontend pasó. No hay comparación equivalente de rendimiento ni evidencia gráfica del núcleo nuevo.

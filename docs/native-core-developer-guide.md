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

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

## Phase III — Gunplay Lab con autoridad Rust

`native_world::Lab` inicializa el recurso AWMAP de Gunplay Lab y avanza cada tick sin BFVM, cinta ni archivos .bf. `Map` conserva las casillas mutables. `Player` posee la posición y la postura. `CombatCore` conserva HP, armas y munición, y los actores poseen sus cuerpos y objetivos espaciales. La eliminación quita inmediatamente la huella del actor de las consultas. El mapa y los cuerpos se reutilizan para movimiento, línea de visión y disparos.

Las puertas se abren en la casilla cardinal adyacente y requieren llave, que se conserva. Las balas suman seis, los cartuchos cuatro y el botiquín cura hasta dos puntos. Una escopeta nueva llega con dos cartuchos. Llaves y recogibles consumidos se borran al entrar en su casilla; el botiquín se conserva si la salud ya está al máximo. Las reservas conservan el límite de 99.

El centinela reutiliza el navegador histórico. Reacciona a un impacto válido, persigue y busca su última posición conocida. Stalker y Tank usan metas discretas de sus patrullas históricas, con posiciones continuas limitadas por huellas, paredes y puertas. Los ataques de proximidad aplican daño en el turno de 30 ticks y respetan la guardia frontal. La derrota congela la simulación. El jefe y la progresión de campaña quedan fuera de Gunplay Lab.

La dispersión comparte el entero `Precision` con el host Gunplay. El fusil y el cuchillo resuelven el impacto desde los cuerpos Rust. El fusil conserva el perfil 41/40 por objetivo. En el diferencial ambos núcleos ejecutan sus consultas: Rust usa sus cuerpos y mapa nativo, y BFVM usa el host histórico. Se comparan HP y munición hasta una eliminación comprobada. La ruta de interacción compara 112 ticks de posición, arma, munición, llave y casillas hasta abrir la puerta. Estos ensayos acotados no prueban equivalencia de todas las decisiones enemigas o encuentros. Para línea de visión se reutiliza la prueba de segmentos y volúmenes. Los empates de esquina frente al DDA histórico aún requieren comparación dedicada.

`Lab::snapshot` ofrece terreno prestado, estado del jugador, armas, actores y fase de ataque para presentar. El renderer SDL sigue conectado al perfil histórico. No hay captura Windows ni benchmark gráfico comparable de Phase III. La siguiente integración debe conectar el snapshot a raycasting y HUD y comparar el contenido visual sin cambiar el menú predeterminado.

Los tests `native_world::tests` ejecutan Gunplay Lab sin la VM. El banco repite ambos diferenciales con `BFENGINE_NATIVE_FIXTURES` y `--include-ignored`. La suite Cargo completa BFVM sigue limitada localmente por la falta de `dlltool.exe`. Se conserva BFVM para patrimonio y futuros terminales aislados.

## Phase IV — Native Awakening

La ruta `--native-core-preview` conecta el laboratorio al renderizador sin pasar por BFVM. La ruta heredada sigue siendo la predeterminada. Consulta [ejecución, pruebas y benchmark](genesis-native-awakening-run.md).

## Phase V — Consolidation

El adaptador experimental usa la navegación de sesión histórica. Lab emite el resultado y conserva estadísticas a partir de eventos confirmados. El minimapa y la reacción de guardia se actualizan desde datos del juego. [Defectos, campaña y validación](genesis-native-consolidation.md)

## Precisión de entrada

El perfil Rust comparte el giro fraccionario entre cámara y disparo. El flujo histórico sigue procesando los paquetes enteros. [AW-BUG-007 y validación](genesis-input-precision.md)

## Movement Evolution

El perfil nativo lee los parámetros de movilidad y resistencia al iniciar. Usa `--movement-config FILE` para replays o comparaciones con un perfil fijado. Conserva en la evidencia la línea `movement-v1` de la sesión junto con la ruta y el archivo utilizado. Los diferenciales de posición contra BFVM usan el integrador histórico de prueba. [Diseño y trazabilidad](genesis-movement-evolution.md) · [Guía de ajuste](movement-tuning-guide.md)

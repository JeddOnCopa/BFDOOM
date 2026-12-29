# Ballistic Ascension · Checkpoint II

Base local `66fba44`. El laboratorio experimental usa los mapas y la simulación nativa existentes. La salud de enemigos se almacena en centésimas de HP. El perfil histórico conserva sus unidades, reglas de disparo y residuos.

| Arma | Daño en HP | Stalker 75 | Sentinel 150 | Tank 375 | Compiler 8.000 |
|---|---:|---:|---:|---:|---:|
| Umbral | 18,75 | 4 | 8 | 20 | 427 |
| Estrato | 37,50 | 2 | 4 | 10 | 214 |
| Sima | 75,00 | 1 | 2 | 5 | 107 |
| MP5 | 25,00 | 3 | 6 | 15 | 320 |
| Linde | 70,00 | 2 | 3 | 6 | 115 |

Las 20 combinaciones se prueban hasta el último impacto. Para Sima, la fila supone un disparo con todos los perdigones acertados. El código histórico resuelve un solo trazo y bandas de daño. El nuevo perfil propone seis perdigones editables. Cada ataque reserva el grupo antes de emitirlo. Si el daño total en centésimas es D y hay N perdigones, cada índice recibe `D / N` por división entera más una centésima si el índice es menor que `D % N`. Para seis perdigones son 12,50 HP por acierto, 37,50 HP por tres y 75,00 HP por seis contra objetivos con salud suficiente. No se agregó pérdida por distancia, daño crítico ni bonificación por familia.

## Uso local previsto

```powershell
& .\ArithmeticWarfare.exe --ballistic-combat-lab --resolution 1280x720 --fps 60
& .\ArithmeticWarfare.exe --ballistic-combat-lab --ballistic-armed --resolution 1280x720 --fps 60
& .\ArithmeticWarfare.exe --ballistic-combat-lab --ballistic-compiler --resolution 1280x720 --fps 60
& .\ArithmeticWarfare.exe --ballistic-study --ballistic-config .\config\ballistics.toml
& .\ArithmeticWarfare.exe --ballistic-combat-lab --dump-effective-config
```

4 equipa Estrato y 5 MP5. La variante `--ballistic-mp5` inicia equipando la MP5. Se intercambian bancos de munición separados al cambiar de arma. 1–3 conservan las otras armas. La recarga experimental de MP5 usa 42 ticks en el perfil inicial. El ADS espera la duración configurada antes de usar dispersión ADS. Se reutiliza la pose de manos del rifle como anclaje inicial, con miras y geometría MP5 originales de Blender. El stream envía vértices con color y normales; los atlas horneados, deformaciones individualizadas de manos y alineación física están pendientes. Los renders son de Blender.

El laboratorio de Stalker armado usa el mismo pool para jugador y enemigo. El enemigo tiene cargador de seis, doce de reserva y recarga de 45 ticks en esta variante. Solo emite si el blanco está dentro del alcance y es visible en el instante de disparo. La colisión posterior resuelve el impacto y conserva emisor y vector aunque el actor ya haya muerto. La variante aplica la unidad histórica de daño del Stalker como 20 HP al jugador a 100 HP. La guardia puede bloquearlo en función del vector de llegada. La recuperación usa el sistema histórico de 282 + 102 ticks y el vector alimenta el indicador del frontend.

## THE COMPILER

La inmovilidad anterior se reproduce por código: en fase 1 se salta el movimiento; en fase 2 se solicita un paso discreto y se puede revertir al topar con salida o jugador. El laboratorio balístico activa persecución continua dentro de Compiler Court, reutiliza navegación con colisiones y conserva alcance y dos cadencias históricas. El umbral experimental equivale a la mitad de los 8.000 HP y la velocidad de persecución es editable. La prueba local verifica movimiento limitado por tick, paredes y 8.000 HP intactos. Las transiciones esqueléticas, apariencia y trayectorias alrededor de obstáculos complejos requieren revisión física. AW-BOSS-001 y AW-BOSS-002 siguen abiertos.

La dotación inicial de 90 cartuchos por arma automática no alcanza los 214 impactos de Estrato ni los 320 de MP5. Linde permite una victoria teórica con 115 contactos pero su viabilidad bajo presión está pendiente. Las alternativas son provisiones finitas autorizadas o un diseño de arena que permita sostener el combate. Se conservan salud, daños y recursos actuales.

## Decisiones de producto registradas

- Los accesorios futuros podrán cambiar estabilidad, retroceso, visibilidad, ergonomía, peso, ADS y cargador. El daño base queda separado de estos modificadores. Rareza, nivel y attachments no aportan multiplicadores.
- Ch4t6pt se reserva como doppelgänger final con las mismas estadísticas, arsenal, accesorios, capacidades y restricciones que el jugador. Su papel es preparar el juego competitivo.
- Armas adquiridas en campaña y multijugador, almacenamiento en puntos de guardado y posible pérdida al morir forman la dirección de diseño. La transferencia entre modos y el alcance exacto de la pérdida siguen pendientes.
- La arquitectura candidata es semiabierta, con regiones conectadas y carga dinámica de sectores. Battle Royale se reserva como posible expansión posterior.


## Resultados de esta intervención

Se compararon Stalkers estacionarios y en movimiento a dos, cuatro y dieciséis casillas, en cadera y ADS. El movimiento de la prueba se captura de la IA nativa y se vuelve a ejecutar como una pista de volumen; el control de puntería es un guion común. Es una prueba de seguimiento y no un enfrentamiento interactivo completo. A cuatro casillas y de cadera, Estrato logró 38/51 impactos y MP5 58/69, con 19 bajas cada uno. La primera eliminación fue en los ticks 12 y 16, respectivamente. A dos casillas Estrato obtuvo más bajas; a dieciséis la MP5 del perfil quedó fuera de alcance. El perfil base no se reajustó para forzar la expectativa táctica.

El A/B/A con el mismo ejecutable de sonda cambió el daño MP5 de 25 a 26 HP y restauró el archivo inicial. El daño aplicado de un recorrido cambió de 1.550 a 1.552 HP al saturar cada baja a 75 HP. La salida de A y A restaurado coincide byte por byte.

La sonda CPU aislada reportó medianas de 7,1 / 28,2 / 113,9 / 480,3 microsegundos por tick con 16 / 64 / 256 / 1.024 proyectiles. La referencia a 1.024 fue 458,8 microsegundos con la misma sonda; una sola secuencia por checkpoint no separa la variabilidad ambiental del cambio observado. Quedan pendientes transferencia, memoria del frontend, FPS, espera de GPU y estabilidad prolongada.

El chequeo SDL3 y la compilación de shaders DXBC se ejecutaron localmente. La compilación release GNU sigue bloqueada por dlltool.exe. Las capturas provienen de Blender y las pruebas de combate son headless. Quedan pendientes D3D12, ajuste de manos y recarga, materiales horneados de MP5 y aceptación del jefe en partida.

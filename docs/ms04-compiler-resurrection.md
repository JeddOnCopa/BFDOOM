# MS-04 · THE COMPILER Resurrection

Base `4641937`. El laboratorio experimental abre con `--compiler-combat-lab`. Usa el escenario histórico Compiler Court con el punto inicial de Boss Arena y el jefe como único enemigo. El resto de Gunplay Lab conserva sus reglas. Rust gobierna cada tick a 60 Hz y SDL3 recibe instantáneas y eventos para presentarlos.

## Equivalencia histórica

| Aspecto | Evidencia histórica | Integración nativa |
|---|---|---|
| Aparición | `bfdoom/expansion.py` coloca Z en (12, 8); `bfdoom/visual.py` conserva solo Z y abre en (11, 8). | `compiler-court.awmap` deriva de BOSS_ARENA. Un actor con identificador propio y 12 HP. |
| Salud y fase | `ENEMY_HEALTH` en `bfdoom/levels.py` asigna 12 HP. `campaign.py:hit_target` activa fase 2 al quedar entre 1 y 6 HP. | Mismo umbral predeterminado; aviso funcional emitido una vez. Un impacto letal no activa la fase. |
| Reloj y daño | `realtime.py` despacha turnos cada 30 ticks. `campaign.py:enemy_turn` aplica 2 puntos cada 3 turnos en fase 1 y cada turno en fase 2. | 90 y 30 ticks respectivamente. Daño relativo al máximo de salud, 40 por contacto válido con salud máxima de 100. |
| Contacto | Classic usa vecindad ortogonal. La variante histórica más reciente usa BFS v1, con distancia de una casilla y oclusión. | Reproduce el contacto espacial de la variante nativa histórica, con la guardia del núcleo actual. |
| Patrulla | Fijo en fase 1. En fase 2 intenta avanzar una casilla horizontal cada 2 turnos y revierte dirección si el paso está bloqueado. | Misma cadencia y distancia. Los volúmenes actuales comprueban obstáculos, jugadores y actores. Los pasos autoritativos siguen siendo discretos. |
| Progresión | El último escenario exige llegar a la salida despejada. | El laboratorio conserva la victoria en la salida después de eliminar al jefe, derrota por daño letal y pausa sin avance de ticks. La progresión entre mapas sigue pendiente. |
| Arsenal | Boss Arena histórico utiliza el arsenal histórico. | El laboratorio habilita las cuatro armas modernas y concede munición inicial de escopeta para probarla. El cálculo de daños, dispersión, ADS y residuos del rifle sigue en el núcleo existente. |
| Preparación y armas del enemigo | Las fuentes históricas no especifican una ventana de preparación ni armamento adicional para el jefe. | La animación de ataque responde al evento confirmado. Los anclajes se preservan para una futura decisión del fundador. |

## Recursos y configuración

Se reutilizan la familia 4 de la geometría AWE1, el esqueleto AWS1, las UV AWU1 y el atlas con mipmaps de MS-01. El flujo de armas y actores conserva el búfer y el atlas persistentes. El material usa la ruta compartida de color, mapas de superficie y normales; conserva la prueba de profundidad. El estudio visual sigue disponible por separado.

`config/enemies.toml` contiene `[compiler]`. Los parámetros de cadencia se expresan en turnos de 30 ticks. `attack_range`, `half_width` y `height` se expresan en subunidades de 1/256 de casilla. `phase_health` debe quedar por debajo de `health`. El techo de 150 % sigue siendo provisional. El perfil de 100 % sigue disponible para la referencia; en el laboratorio el cargador exige altura de techo suficiente para el jefe.

`config/combat-identity.toml` acepta `material = "industrial_atlas"` o `"face_color"` y asociaciones `clip_<estado>` a los nueve clips AWS1. Los estados activos y terminales se validan por separado. `defeat_hue_shift` admite −1 a 1; cero conserva el gris violeta anterior. El perfil efectivo se puede consultar en formato TOML sin SDL.

```powershell
& .\ArithmeticWarfare.exe --compiler-combat-lab --dump-effective-config
& .\ArithmeticWarfare.exe --compiler-combat-lab --resolution 1280x720 --fps 60
```

WASD mueve, 1–4 selecciona arma, clic izquierdo o F ataca, R recarga, clic derecho aplica ADS o guardia según arma, Escape pausa, R reinicia desde pausa o resultados y X sale. Para ganar, elimina al jefe y alcanza la salida al este.

## Evidencias

Los replays locales de la biblioteca ejecutan la simulación sin SDL. El workflow Windows ejecuta el perfil D3D12 por separado, recoge capturas y registra arranque, estado terminal, reinicio y liberación de fences. Los tiempos de simulación, preparación de actores, codificación y envío registrados por el frontend son tiempos CPU; no se dispone de timestamps GPU ni se deduce el rendimiento de Iris Xe a partir del runner.

Los registros locales y el bundle incremental se depositan en `build/genesis-ms04-compiler-resurrection/`. La aprobación física y artística corresponde al fundador.

## Resultado local

Pasaron 121 pruebas Rust y se omitió el benchmark manual. Las cuatro armas provocaron impactos confirmados contra el jefe. La traza reproduce victoria en el tick 139 y derrota en el 270, con el mismo resultado a 30, 60 y 120 FPS. El A/B/A con TOML externo restauró HP 12 → 14 → 12 y daño efectivo 40 → 20 → 40 con el mismo binario de prueba.

Los ocho hashes históricos coinciden. Las trazas Configuration First y regeneración coinciden byte por byte con MS-03. Se verificó el tipado de SDL3 y se compilaron los shaders DXBC con el compilador de Windows. La sonda CPU incluye la creación de trazas: 57,77 µs de media para el replay de victoria y 20,15 µs para el de derrota, en 100 ejecuciones de cada uno.

La revisión automática rechazó el push de la rama propuesta `validation/arithmetic-warfare-compiler-resurrection` a `JeddOnCopa/BFDOOM`. El ZIP, las capturas D3D12 nuevas, la presentación completa y sus métricas siguen pendientes.

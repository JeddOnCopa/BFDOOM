# Native Ascension — Consolidation

## Backlog y causas

Los identificadores AW-BUG-002 a AW-BUG-006 estaban libres en la documentación de desarrollo.

| Incidencia | Causa y corrección | Evidencia |
| --- | --- | --- |
| AW-BUG-002 | Escape cambiaba una bandera de entrada sin activar Navigation. Ahora abre el menú histórico, suspende los ticks y libera el cursor. Resume reconstruye entradas y rearma la captura; reiniciar aplica las preferencias y Main Menu devuelve el control al launcher. | Transiciones Navigation y prueba de pausa durante recarga. Interacción real SDL pendiente. |
| AW-BUG-003 | La ruta Rust carecía de contadores y no pasaba estadísticas al menú de resultado. El estado tipado registra turnos de enemigos, disparos efectivos de armas de fuego y eliminaciones confirmadas, con el límite histórico de 99. | Se comparan los conteos con los eventos y se verifica el texto de ambas pantallas. |
| AW-BUG-004 | El estado terminal detenía el mundo y cambiaba el título, dejando el fotograma de juego visible. Victoria y derrota ahora pasan al menú de resultados existente sobre fondo negro, con Main Menu, Restart y Exit. | Prueba de evento único y render de filas del menú. |
| AW-BUG-005 | Solo se revelaba la casilla pisada. El minimapa mantiene la geometría estática y descubre objetos visibles hasta la primera superficie, con el DDA compartido. Los objetos consumidos se borran de la misma fuente de terreno. | Escena reproducible con recogible a la vista y otro ocluido. Sin equivalencia exhaustiva rayo por rayo con BFG. |
| AW-BUG-006 | El bloqueo frontal no emitía información de presentación. GuardImpact identifica al atacante, alimenta ocho ticks de reacción del arma y respeta efectos reducidos. | Bloqueo confirmado sin daño. Legibilidad física pendiente. |

Los contadores omiten intentos de disparo en vacío y ataques de cuchillo del total de disparos. Una eliminación con cuchillo cuenta como eliminación. La pausa no avanza recargas, ataques ni temporizadores; las preferencias del menú se aplican en la siguiente sesión como en el perfil histórico. Métricas como precisión, tiempo activo o golpes bloqueados podrían añadirse posteriormente.

## Campaña y jefe

Se exportaron los tres niveles existentes de Nightfall a AWMAP v1. Un segundo pase del exportador reprodujo sus hashes y una prueba valida dimensiones, salida, orden y familia de enemigos, incluido el jefe del tercer nivel. La partida nativa continúa siendo Gunplay Lab. Persistencia entre niveles, condiciones de los objetivos y fases funcionales del jefe aún requieren autoridad nativa. Se preserva la campaña histórica jugable.

GENESIS-REPLAY-01 se reprodujo desde ambos artefactos conservados. En el byte 89, tick 473, la consulta 3 de escopeta devuelve el enemigo 3 en Nightfall y cero en BFN v3. Su centro está a 7,5 casillas, fuera del alcance experimental de siete casillas. El tercero queda a 2 HP en Nightfall y 5 HP en BFN v3. Nightfall completa victoria (39 turnos, 24 disparos, 12 eliminaciones) y el replay experimental termina sin final. La divergencia sigue abierta y no se alteró el alcance.

## Verificación y próximo candidato

Se ejecutaron 86 pruebas de biblioteca, 91 del banco con cobertura compartida, ocho hashes históricos y chequeo offline del frontend. La prueba del laboratorio independiente y los replays a 30/60/120 se conservaron. El banco manual de rendimiento y el diagnóstico de densidad quedaron fuera de esta regresión. Los datos Windows de First Native Contact se conservan como referencia, sin una nueva medición comparable de Phase V.

El ejecutable de Phase V y la validación SDL dummy y física siguen pendientes. El entorno GNU local continúa sin dlltool.exe. La siguiente compilación deberá verificar pausa, ratón, reinicios y resultados con la CLI existente:

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --resolution 960x540 --fps 60
```

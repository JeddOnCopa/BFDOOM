# Gunplay Evolution

## ADR. Separar reglas de impacto, dispersión y presentación

El perfil de dispersión es optativo mediante `--native --gunplay-preview` y solo se aplica a BFN v3 con consultas espaciales activas. Se reutilizan los segmentos, obstáculos y volúmenes del host. El arma emite la misma cantidad de consultas por disparo. La escopeta conserva un resultado virtual por consulta y su atenuación existente. Nightfall histórico usa sus consultas originales.

El radio comparte la unidad horizontal del segmento, 1/256 por unidad. La vertical usa el factor del protocolo de consultas. Los perfiles de reposo son 5, 26 y 4 para pistola, escopeta y fusil. El desplazamiento por tick, el aire, el slide, la postura y el ADS cambian el radio. La acumulación se conserva por slot y decae por tick, sin depender de las presentaciones. La secuencia entera se reinicia al cargar nivel y reproduce los mismos tiros para la misma entrada. El crosshair proyecta ese radio según el FOV, con mínimos para legibilidad. Se oculta durante recarga, sprint o ADS estable. El cuchillo utiliza un punto y mantiene su consulta original. Los parámetros permanecen experimentales.

## ADR. Daño exacto en Brainfuck

RN-AW-COMBAT-001 compara 40 unidades para la pistola y 41 para el fusil. El artefacto `gunplay-lab-550.bf` guarda un residuo por enemigo en una celda. La vida representable es `max(0, 40 × HP - residuo)`. Tras un impacto del fusil se acumula una unidad fraccionaria y se aplica la rutina com?n de un punto entero. Al llegar a 40 se resta un punto adicional antes de la rutina com?n, con saturaci?n en cero, y se limpia el residuo. La rutina com?n sigue emitiendo una sola notificaci?n de impacto o muerte. El contador nunca supera 40. La lógica existente satura la salud en cero, aplica muerte y conserva el HUD entero como techo de la salud exacta. La diferencia puede quedar fuera de la granularidad visible para enemigos de poca salud. La política de residuo no cambia los impactos enteros de pistola, escopeta y cuchillo.

El generador solo activa esta regla con `--gunplay-balance` en el laboratorio experimental. BFN mantiene su representación pública y el artefacto se distingue por nombre y hash. Python emite Brainfuck. La ejecución de la regla ocurre exclusivamente en la VM.

## Validación y trazabilidad

| Requisito | Evidencia |
|---|---|
| AW-032 y AW-033 | Mira diferenciada, radio proyectado y capturas comparativas |
| AW-034 a AW-036 | Prueba de límites de dispersión, recuperación y secuencias con diferente cadencia de lectura |
| AW-037 y AW-042 | Pruebas que ejecutan Brainfuck para 1, 39, 40, 41 y 80 impactos, fallo y saturación en cero |
| AW-038 a AW-041 | Refinamiento visible de puños, anclaje de mano al componente de recarga y curvas separadas. El acabado de las cuatro mallas y materiales requiere otra iteración |
| AW-043 | Suites headless y reproducción de Nightfall, ocho hashes históricos y laboratorio Genesis 550 de control |

Trazabilidad de calidad según [ISO/IEC 25010:2023, edición 2](https://www.iso.org/standard/78176.html). Adecuación mediante los casos de daño y retícula, compatibilidad mediante hashes y replays, eficiencia mediante percentiles headless y capacidad de interacción pendiente de aceptación en el candidato Windows.

GENESIS-REPLAY-01 continúa abierta. El workflow Windows está preparado para una validación autorizada. La compilación estática local sigue limitada por las herramientas nativas ausentes. La galería compara el motor headless de Arsenal Evolution y Gunplay Evolution. Los pases headless carecen de memoria residente, presentación y transferencia SDL.

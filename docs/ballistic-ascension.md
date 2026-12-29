# Ballistic Ascension · Primer checkpoint local

Se partió de `7cd6424`. Frente a `b2844e1`, este ancestro añade solamente el workflow Windows y el harness de MS-05. El núcleo nuevo, su configuración y el estudio de seguimiento son rutas aisladas.

| Bloque | Estado |
|---|---|
| BA-00 a BA-03 | Auditoría, pool de vuelo finito, barrido continuo, colisión relativa de actores móviles y precisión entera de décimas. El daño fraccionario aún no alimenta la regeneración del juego ni sus HUD históricos. |
| BA-04 a BA-05 | Umbral, Estrato y MP5 se pueden ejercitar en la sonda. La reserva atómica acepta grupos del mismo ataque de Sima; la regla de daño queda pendiente. Faltan migración en partida, contacto de Linde con daño experimental y arte original de MP5. |
| BA-06 a BA-08 | Los eventos incluyen posición, tipo de contacto, vector entrante e identidad del emisor. Pendientes integración GPU, indicador, enemigo armado y reutilización funcional del inventario. |
| BA-09 a BA-10 | El estudio de seguimiento usa un objetivo móvil de 2 HP y repite el mismo recorrido entre armas. El laboratorio gráfico, la IA de Stalker y la movilidad del jefe siguen pendientes. |
| BA-11 a BA-12 | Sonda CPU para 16–1024 proyectiles. El contador de ticks descartados del frontend suma los ciclos anteriores. Pendientes benchmark GPU y replays gráficos. |
| BA-13 a BA-14 | Checkpoint y evidencia local. Validación remota y candidato Windows dependen de integrar un escenario jugable. |

Los valores son virtuales. La sonda permite comparar tasas de impacto y bajas por separado. El estudio muestra ventajas de seguimiento para MP5, pero la combinación de salud existente y daño de Estrato conserva una ventaja de eliminación en esta trayectoria. El perfil histórico sigue como referencia. La ruta nueva no se activa durante la partida.


La mediana de cinco repeticiones locales del trabajo CPU por tick fue 7,2 / 28,9 / 113,7 / 458,8 microsegundos con 16 / 64 / 256 / 1.024 proyectiles. Cada sonda usa 32 volúmenes estáticos y cuatro entradas de objetivo. Las cifras incluyen barrido y expiración; son tiempos de CPU sin SDL. La traza balística compara posiciones, IDs y munición en cada tick.

# Hostility Ascension

La vista experimental `--native-core-preview --hostility-ascension-preview` presenta Gunplay Lab con enemigos, retículas, indicadores y efectos ambientales. Escape pausa, R reinicia desde pausa o resultados y X sale. `--gpu-exploration` conserva una sesión sin enemigos.

## Recuperación histórica

El laboratorio nativo contiene Sentinel, Stalker y Tank. Se reutilizan las piezas y las poses originales de Hostility Evolution. Los modelos procedurales se componen sobre posiciones confirmadas, con locomoción por desplazamiento, ataque por temporizador, reacción por evento de daño y derrota por salud. El buffer persistente se comparte con los efectos. Los actores se dibujan con la misma profundidad que el escenario, antes del arsenal y del HUD. Se mantiene la simulación de combate.

THE COMPILER se conserva en el perfil histórico. El laboratorio nativo rechaza explícitamente su progresión, por lo que el candidato GPU no lo habilita. Tampoco altera inteligencia, cadencia, velocidades o reglas de daño. El backlog incluye los recursos Blender definitivos, la exportación de piel y animaciones, los atlas y el TOML de parámetros de enemigos. Esas piezas requieren una validación separada.

## Rendimiento

El runner registra tiempo CPU de codificación y envío, fotogramas enviados y omitidos, ticks descartados y fences pendientes. Esta medición no incluye temporización GPU ni certifica rendimiento en Intel Iris Xe.

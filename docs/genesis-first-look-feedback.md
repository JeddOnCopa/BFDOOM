# Genesis First Look — Correcciones de aceptación

## GENESIS-VIS-01

Reprodujimos la orientación vertical aparente del rifle con la captura
en reposo, cargador 30/60 y sin temporizador de recarga. La proyección
anterior dibujaba la longitud del cañón como una columna centrada. La
proyección nueva conserva las capas originales y aplica escorzo, reducción
del ancho hacia el extremo y convergencia desde la mano dominante.
La transición ADS centra el eje. El giro de sprint y slide, el recoil,
la iluminación reactiva y las fases de recarga conservan sus estados
autorizados. Las manos y el arma pasan por la misma transformación.

En build/genesis-first-look-feedback/index.html quedan las comparaciones
con la misma entrada y artefacto en 320 x 200 y 640 x 360. El ángulo se
revisó visualmente en el motor sin SDL. Queda pendiente volver a probarlo
en una ventana y con controles físicos.

## GENESIS-UX-01

En la ejecución nueva de perfiles espaciales, context=hold,mouse:right
envía ADS con armas de fuego y guardia con cuchillo. Alt izquierdo mantiene
ADS alternativo. ADS y guardia se escriben como una sola actualización
de los bits de postura. El adaptador relee el arma confirmada por BFVM
tras cada tick mientras se mantiene la acción contextual. Incluso si
el reloj entrega varios ticks juntos, el cambio de arma remapea el botón
antes del tick siguiente. Pausa y pérdida de foco limpian la acción.
Para una configuración antigua que asigna explícitamente el clic derecho
a guardia se conserva esa elección. El ejecutable Nightfall archivado y
los artefactos Brainfuck no cambian.

Las pruebas ejercitan cambios de arma durante una pulsación, liberación,
pausa, foco y la coexistencia con Alt izquierdo. Una prueba de integración
cambia de pistola a cuchillo y comprueba ADS y guardia leyendo la simulación.
Las pruebas previas de Sprint-to-Fire, slide y recarga pasan con los mismos
artefactos. Los tres perfiles de salto y el balance siguen intactos.

Se requiere una compilación SDL3/MSVC del frontend nuevo para la segunda
prueba física. El ZIP First Look publicado sigue siendo el corte 3fbeccf.

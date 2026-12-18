# Presupuesto gráfico

El atlas incrustado ocupa 709.632 bytes. El buffer RGB requiere 1.555.200 bytes a 960 × 540. Estas cifras son tamaños de recursos y se registran por separado de RSS y memoria gráfica.

El banco headless compara ambos perfiles en una secuencia de 130 ticks con movimiento y disparo. Registra 120 tiempos de dibujo tras 10 rondas iniciales. A 960 × 540 se midió P95 de 3,061 ms para referencia y 4,491 ms para industrial en una misma sesión. P99 industrial fue 5,045 ms. A 640 × 360 los P95 fueron 2,001 y 3,135 ms. La comparación excluye subida GPU y presentación.

El Lens actual admite hasta 960 × 540 de rasterizado interno. SDL puede escalar la presentación. Quedan pendientes rasterizado interno a 1280 × 720, benchmarks sostenidos a 60 y 120 FPS, RSS, memoria de GPU, tiempos de animación y skinning, y mediciones físicas RH-001.

## Anatomía D–E

El banco de anatomía usa el rasterizador de viewmodel y los paneles del atlas en un lienzo de 512 × 512. La malla compartida usa 115.608 B de datos CPU. El rig usa 13.352 B y el buffer de skinning usa 77.088 B por instancia. La reflexión permite conservar una única malla y un único rig. Las asignaciones de carga y el buffer de profundidad son independientes de estas cifras.

La medición local registró P95 de 3,060 ms de dibujo estático, 0,062 ms de skinning y 2,792 ms de dibujo de la malla deformada. Se midió una mano a la vez. No se extrapola el coste de ambos brazos, composición con armas ni rendimiento de una partida.

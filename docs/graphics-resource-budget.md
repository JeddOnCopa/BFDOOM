# Presupuesto gráfico

El atlas incrustado ocupa 709.632 bytes. El buffer RGB requiere 1.555.200 bytes a 960 × 540. Estas cifras son tamaños de recursos y se registran por separado de RSS y memoria gráfica.

El banco headless compara ambos perfiles en una secuencia de 130 ticks con movimiento y disparo. Registra 120 tiempos de dibujo tras 10 rondas iniciales. A 960 × 540 se midió P95 de 3,061 ms para referencia y 4,491 ms para industrial en una misma sesión. P99 industrial fue 5,045 ms. A 640 × 360 los P95 fueron 2,001 y 3,135 ms. La comparación excluye subida GPU y presentación.

El Lens actual admite hasta 960 × 540 de rasterizado interno. SDL puede escalar la presentación. Quedan pendientes rasterizado interno a 1280 × 720, benchmarks sostenidos a 60 y 120 FPS, RSS, memoria de GPU, tiempos de animación y skinning, y mediciones físicas RH-001.

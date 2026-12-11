# BFEngine v0.10.2 — Perspective & Scale

## Auditoría previa

Visual Evolution distribuye 33 rayos a intervalos angulares uniformes dentro de un FOV nominal de 60°. El DDA conserva la distancia al primer cruce de eje y la magnitud de la dirección en ese eje. La proyección aplica una corrección coseno para obtener profundidad perpendicular. Los rayos extremos y el centro quedan corregidos en profundidad, pero intervalos angulares iguales no representan posiciones equidistantes de un plano rectilíneo.

La altura no se deriva de la focal. Las bandas de profundidad comparan distancias con múltiplos enteros de baldosa. Cada banda selecciona un radio fijo, inicialmente 10 filas a cada lado del horizonte. Una pared cercana puede llenar las 21 filas. Los enemigos comunes usan esencialmente el mismo intervalo vertical que la pared y los pickups usan aproximadamente la mitad. Cambiar el FOV por sí solo no modifica esos tamaños. La combinación explica las proporciones excesivas y la profundidad escalonada.

El renderer abre un viewport 16:10 con escalado uniforme y bandas exteriores cuando la ventana tiene otra relación. Reserva 12 píxeles internos para el HUD, de modo que el área efectiva de proyección a 320 × 200 mide 320 × 188. La ampliación conserva proporciones del búfer y no explica por sí sola el tamaño de los objetos. Visual Evolution separa el pitch del DDA y mueve la cobertura en filas discretas. El salto y la postura cambian la altura de cámara física y la prueba de impacto. La proyección anterior aproxima esa elevación mediante desplazamientos uniformes, sin corrección de paralaje por profundidad.

El punto inicial es `f078802`. La rama local incorpora los cambios de compilación y pruebas de `7205696` en `e11d922`. El bundle anterior se verificó y permanecen disponibles el paquete MSVC, la campaña híbrida y los artefactos históricos.

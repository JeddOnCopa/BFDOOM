# ADR · Unidades visuales y físicas

Una baldosa equivale a 16 subunidades internas y representa 2 m en la referencia artística. El DDA, el radio de colisión 2, la altura corporal 16/9, los ojos 12/7, la gravedad, la velocidad, el techo de 48 y el volumen de impacto 0–16 conservan sus unidades y valores.

La escena proyecta paredes de 1,5 baldosas, puertas de 1,2, enemigos comunes de 0,95, The Compiler de 1,5 y pickups de 0,30. Los sprites se anclan al suelo. La cobertura horizontal sigue el tramo visible de la baldosa y su máscara. No se cambian los volúmenes de contacto o de impacto al ajustar estos tamaños artísticos.

La elevación visual usa ojos de 7, 12, 20, 28 o 36 subunidades según la altura física, con error máximo de cuatro subunidades. La mira permanece centrada. El chequeo de impacto conserva la altura física exacta y el pitch exacto, con cuantización de fila y de banda en la presentación.

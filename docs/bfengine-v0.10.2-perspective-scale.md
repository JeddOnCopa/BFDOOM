# BFEngine v0.10.2 — Perspective & Scale

## Auditoría previa

Visual Evolution distribuye 33 rayos a intervalos angulares uniformes dentro de un FOV nominal de 60°. El DDA conserva la distancia al primer cruce de eje y la magnitud de la dirección en ese eje. La proyección aplica una corrección coseno para obtener profundidad perpendicular. Los rayos extremos y el centro quedan corregidos en profundidad, pero intervalos angulares iguales no representan posiciones equidistantes de un plano rectilíneo.

La altura no se deriva de la focal. Las bandas de profundidad comparan distancias con múltiplos enteros de baldosa. Cada banda selecciona un radio fijo, inicialmente 10 filas a cada lado del horizonte. Una pared cercana puede llenar las 21 filas. Los enemigos comunes usan esencialmente el mismo intervalo vertical que la pared y los pickups usan aproximadamente la mitad. Cambiar el FOV por sí solo no modifica esos tamaños. La combinación explica las proporciones excesivas y la profundidad escalonada.

El renderer abre un viewport 16:10 con escalado uniforme y bandas exteriores cuando la ventana tiene otra relación. Reserva 12 píxeles internos para el HUD, de modo que el área efectiva de proyección a 320 × 200 mide 320 × 188. La ampliación conserva proporciones del búfer y no explica por sí sola el tamaño de los objetos. Visual Evolution separa el pitch del DDA y mueve la cobertura en filas discretas. El salto y la postura cambian la altura de cámara física y la prueba de impacto. La proyección anterior aproxima esa elevación mediante desplazamientos uniformes, sin corrección de paralaje por profundidad.

El punto inicial es `f078802`. La rama local incorpora los cambios de compilación y pruebas de `7205696` en `e11d922`. El bundle anterior se verificó y permanecen disponibles el paquete MSVC, la campaña híbrida y los artefactos históricos.

## Implementación P0

`bfdoom/perspective.py` genera 33 coeficientes de plano rectilíneo y 19 intervalos de profundidad. El DDA emite comparaciones con los umbrales de `(gap + 16 × crossings) × cos(offset) / speed`. La distancia conserva cruces más allá de 255 y el redondeo angular es de hasta 0,703125° por rayo. Las tablas se calculan al construir el artefacto. La selección, comparación, proyección, recorte y oclusión se ejecutan en Brainfuck.

La proyección vertical usa una focal equivalente a `320 / (2 × tan(FOV/2)) × 21 / 188` filas. Los límites de un elemento se calculan sobre el plano de pantalla mediante `focal × altura / profundidad`. Los intervalos de profundidad usan una muestra armónica, salvo la primera que usa el plano cercano de 0,25 baldosa. La cuantización puede cambiar la escala en hasta el 50 % dentro de la primera banda antes de recortar. En el resto de bandas activas el error relativo de escala debido al muestreo es de hasta un tercio, antes de redondear a filas. Las bandas lejanas suelen ocupar una o dos filas.

Cada muro, puerta y sprite usa su propia altura visual y posición de ojos. La máscara se recorta contra los límites del framebuffer sin volver a escalar el fragmento visible. La continuidad de una pared frontal, la posición de ojos agachado y los cruces de distancia de palabra se compararon con referencias independientes. El pitch desplaza el horizonte en filas proporcionales a la focal. La escena sigue siendo 2.5D y a inclinaciones extremas el desplazamiento no reconstruye geometría recortada fuera de la cobertura inicial.

El retículo sigue centrado. La comprobación vertical de impactos usa los estados reales de altura y pitch de Visual Evolution. La versión conserva los daños, la cadencia, el alcance, las reglas de colisión y la posición de The Compiler en el tercer nivel. Se conservaron las armas independientes del FOV del mundo y el HUD y minimapa del frontend. Classic usa el artefacto histórico. Hybrid transmite el mismo formato BFG v1 y no cambia el binario validado de v0.10.1.

- [Proyección rectilínea](adr-perspective-projection.md)
- [Configuración de FOV](adr-perspective-fov.md)
- [Dimensiones visuales y físicas](adr-perspective-units.md)
- [Densidad de rayos](adr-perspective-ray-density.md)

## Ejecución y recuperación

Desde la raíz del checkout de Perspective & Scale, con un `bfsdl.exe` compatible con BFG v1:

```powershell
python -m bfdoom.build --map perspective-scale --fov 90
python -m bfdoom.build --map perspective-scale --scenario campaign --fov 90
python -m bfdoom.build --map perspective-scale --scenario lab --fov 90
& .\bfsdl.exe --hybrid --resolution 320x200 .\build\perspective-scale-hybrid-campaign.bf
```

`--fov` acepta 60, 75, 90, 100 y 110. `--visual-mode classic` genera Classic para `bfsdl.exe --combat-input`. Las variantes de FOV incluyen el ángulo en el nombre cuando difiere del predeterminado.

Se aprobaron las seis pruebas nuevas, incluidas victoria y derrota de la campaña con 90°. La primera ejecución nativa del Lab mantuvo 150 fotogramas durante 5,024 segundos con cero pulsos descartados y un P95 de fotograma de 35,43 ms. Este resultado inicial usó SDL dummy. La aceptación física y artística sigue pendiente.

`tools/measure_perspective.py` compara la misma posición, orientación y mapa con Visual Evolution y los cinco FOV, usando el frontend MSVC existente a 320 × 200. `.github/workflows/perspective-scale.yml` deja preparada la validación en un runner autorizado. No se publicó la rama ni se fusionó con main.

Checkpoints de auditoría `f89c4f9`, FOV `f196268` y escala `c932ba3`. El perfil de densidad permanece en 33 rayos por prioridad P0.

# BFEngine v0.10.0 — Beyond 256

## Auditoría del checkpoint 4af8107

- `GridEngine` reserva un byte para cada posición de entidad y para el jugador. `Campaign.tile_index` calcula `y * ancho + x`. La cinta de `IndexedBytes` puede reservar más de 256 entradas, pero su argumento sigue siendo un byte.
- `AngularGrid` guarda X e Y en Q4.4 de un byte. Cada eje desborda al cruzar 16 baldosas. El cálculo de candidatos y sus cuatro esquinas ocurre antes de comprobar muros, puertas y ocupantes. Las fracciones y los residuos de movimiento tienen rangos propios.
- El DDA presenta dos límites independientes. La posición lineal y las distancias acumuladas `dx/dy` son bytes. El residuo de decisión compara productos cruzados incrementales y está acotado por la dirección, con independencia de la longitud del rayo. Los límites de proyección se saturan en 255 incluso cuando la geometría requiere mayores distancias.
- Las posiciones también aparecen en el último avistamiento, efectos de puerta, marcadores del minimapa y agrupación de superficies de Glyph Geometry. Dos baldosas con el mismo byte bajo pueden compartir por error una máscara. Las búsquedas de enemigos y los impactos adyacentes necesitan identidad completa.
- El cálculo angular de daño convierte el desplazamiento en magnitud con signo de un byte. Los enemigos aplican daño en contacto cardinal, lo que permite conservar ese cálculo sobre los residuos de coordenadas si la adyacencia se comprueba primero con posiciones completas.
- Los ángulos de 256 pasos, estados de armas, salud, clases de entidades, alturas verticales y temporizadores tienen dominios independientes del tamaño del mapa. La validación y las tres tablas del mundo asumen mapas cuadrados.

La auditoría precede a los cambios del motor. El bundle de recuperación de v0.9.1 se verificó con Git. El árbol de trabajo contiene los cambios válidos de validación Windows de v0.9.1, que quedan fuera del alcance de Beyond 256.

## Decisión

Véase [ADR de direccionamiento espacial](adr-beyond-256-spatial-addressing.md).

# Revisión de la anatomía

Abre `assets/source/viewmodels/founder-hand-review.blend` en Blender 4.5 LTS. En modo edición se puede inspeccionar la jaula conectada, editar proporciones con los anillos y comparar el resultado con y sin el modificador **Review subdivision**. El catálogo contiene cuatro renders. Para un cambio reproducible de las secciones, edita `profiles`, las estaciones de los dedos o `sections` del pulgar en `tools/blender/reconstruct_hand.py`.

La perspectiva original D–E amplificaba el cierre facetado por el muestreo implícito y el sombreado por triángulo. La revisión usa una jaula con anillos de articulación, extremos cerrados y redondeados por subdivisión Catmull–Clark, normales suaves y luz de área. Las proporciones son una interpretación estilizada de las vistas anatómicas.

La revisión temprana todavía muestra escasa definición de nudillos y pliegues palmares, falta de uñas y un cierre estilizado del antebrazo. La siguiente revisión debe decidir la forma de la palma y del pulgar antes de autorar pesos y detalles. La escena usa un material de arcilla para evaluar el volumen.

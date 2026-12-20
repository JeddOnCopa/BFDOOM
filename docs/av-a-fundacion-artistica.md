# AV-A — Fundación artística

La escena editable `assets/source/viewmodels/arsenal-art-foundation.blend` abre con **Umbral**, la pistola virtual candidata. En el Outliner se puede alternar entre `01 | Pistola provisional` y `02 | Pistola candidata - Umbral`. Las cuatro vistas de arma usan cámaras y luces comunes. El encuadre FPS presenta el arma aislada para evaluar su silueta antes de articular un nuevo agarre.

| Área | Diagnóstico y cambio |
| --- | --- |
| Geometría | El provisional depende de prismas con grandes caras planas, especialmente desde atrás. Umbral usa perfiles facetados, un marco inferior abierto, biseles selectivos y un mango con cambios de contorno. Es una escultura gráfica exterior. |
| Materiales | Grafito oscuro, acero satinado, negro mate, polímero óxido y esmalte mineral. Cinco materiales procedurales originales con variación moderada de rugosidad. La colección `08 | Muestras de materiales` permite revisarlos bajo la misma luz del estudio. |
| Anatomía | Las imágenes privadas se usaron como referencia cualitativa de la transición muñeca–antebrazo. Se verificó la disponibilidad de ocho JPEG. La versión artística candidata añade volumen gradual al antebrazo y usa una flexión de revisión más moderada. La palma y los dedos conservan su geometría base. |
| Rigging | La prueba neutral/flexión conserva 18 articulaciones por muestra y los pesos originales. El volumen del antebrazo se ajusta en una copia de la jaula. Quedan por juzgar la silueta en agarre y la naturalidad de las articulaciones bajo poses específicas. |
| Cámara e iluminación | La composición rechazada de AAP-C se conserva en la fuente histórica. AV-A separa arma y anatomía, mantiene la cámara FPS existente y añade vistas auxiliares con luz neutra, sin posprocesamiento. |

## Inventario

| Recurso | Vértices evaluados | Triángulos | Materiales |
| --- | ---: | ---: | ---: |
| Provisional | 96 | 144 | 12 |
| Umbral | 1.248 | 2.428 | 5 |
| Anatomía original, por muestra | 2.094 | 4.184 | 1 |
| Anatomía candidata, por muestra | 2.094 | 4.184 | 1 |

La estimación de Umbral es de 54.504 bytes de geometría con 32 bytes por vértice e índices de 16 bits, antes de duplicar vértices por costuras. El arma utiliza nodos procedurales. Un posible atlas de 512 × 512 RGBA8 ocuparía 1 MiB sin mipmaps. La piel histórica ya dispone de un horneado de 512 × 512. Estas cifras son una referencia para una futura integración. El rendimiento en Iris Xe queda pendiente de una fase posterior.

## Reproducción

Desde el worktree, con Blender 4.5.18 LTS:

```powershell
& ..\blender-portable\blender-4.5.18-windows-x64\blender.exe --background --python-exit-code 1 --python tools/blender/arsenal_art_foundation.py -- ..\genesis-av-a-studio
```

El directorio de salida contiene `index.html`, las capturas y `inventario.json`. Las fotografías privadas quedan fuera de la escena y del repositorio. Quedan pendientes la aprobación del diseño y la revisión del agarre con ambas manos.

# AV-C — Composición anatómica de Umbral

La escena `assets/source/viewmodels/umbral-anatomical-composition.blend` conserva el arma, las miras y material procedimental AV-B. Los dos atlas permanecen empaquetados. El catálogo actualizado compara ambas composiciones en primera persona, ADS, lateral e inferior oblicua con las mismas cámaras, iluminación y materiales.

- **A · Envolvente**. Las manos forman una silueta bilateral alrededor del mango.
- **B · Apoyo bajo**. La mano de apoyo se desplaza hacia la parte inferior, con una orientación más abierta y asimétrica.

Activa una colección `AV-C A | Envolvente` o `AV-C B | Apoyo bajo` y oculta la otra en visor y render. Los objetos `Anclaje | A Dominante`, `Anclaje | A Apoyo`, `Anclaje | B Dominante` y `Anclaje | B Apoyo` se editan en Object Mode. Los objetos `Rig | …` permiten modificar muñeca y dedos en Pose Mode. La clave de forma `Continuidad de antebrazo AV-C` se puede reducir o desactivar en cada copia.

En primera persona, A deja más visibles los dedos de apoyo y una separación entre palma y mango. B recoge la mano de apoyo y deja una silueta más compacta. En la vista inferior aún se distingue el contacto por segmentos de los dedos, por lo que queda por confirmar si el peso visual resulta convincente.

## Diagnóstico

Las vistas neutral y flexión de AV-A muestran que el volumen del antebrazo cambia la silueta incluso con la mano abierta. La flexión excesiva y el montaje con sesgo de AAP-C agravaban el aspecto de garra. AV-C usa anclajes ortogonales de escala uniforme, simetría para la mano de apoyo y flexiones graduadas por dedo. Los pesos y la geometría base de la candidata AV-A se conservaron. La extensión visual de antebrazo se añadió mediante una clave de forma en las copias, lejos de muñecas y palmas. El resultado acota el problema previo al volumen, la pose y la transformación de montaje. La revisión no identifica una pérdida de pesos.

| Pose | Profundidad máxima dominante | Profundidad máxima apoyo | Muestras por encima de 0,010 |
| --- | ---: | ---: | ---: |
| A | 0,008644 | 0,009144 | 0 |
| B | 0,002678 | 0,007140 | 0 |

Se mantuvieron los umbrales de inspección de AAP-C. La distancia firmada se aproxima en la superficie evaluada de cada pieza con un BVH, en unidades locales del viewmodel. Se midieron muestras de vértices contra el arma. El método puede omitir cruces entre triángulos y entre manos, y puede ser ambiguo cerca de aristas. La puntuación acompaña la revisión visual, especialmente el cierre de dedos, contacto de palma y continuidad de muñecas.

## Reproducción

```powershell
& ..\blender-portable\blender-4.5.18-windows-x64\blender.exe --background -t 6 --python-exit-code 1 --python tools/blender/umbral_anatomical_composition.py -- ..\genesis-av-a-studio
```

Las imágenes y el detalle por pieza quedan en el directorio del catálogo. Ambas poses son estáticas y quedan pendientes de aprobación artística.

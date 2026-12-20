# AV-A.7 — Mira de hierro de Umbral

La candidata `assets/source/viewmodels/umbral-iron-sights.blend` añade dos piezas en la colección `02A | Mira decorativa de Umbral`. El elemento trasero de grafito enmarca la pieza delantera de acero satinado. La pequeña cara superior de esmalte mineral retoma el acento del cuerpo. Los tres materiales ya pertenecen a la paleta de Umbral.

La revisión utiliza las cámaras existentes para perspectiva, lateral y primera persona. `AV-A.7 | ADS de revisión` es una copia de la cámara ADS del estudio ajustada para inspeccionar la lectura de ambas piezas en la misma imagen. Ese encuadre pertenece a la escena artística.

| Geometría evaluada | Vértices | Triángulos |
| --- | ---: | ---: |
| Umbral aprobado | 1.248 | 2.428 |
| Incremento de las dos miras | 88 | 168 |
| Umbral con miras | 1.336 | 2.596 |

El archivo base conserva su hash y la colección aprobada conserva su presupuesto geométrico. La escena candidata retiene las dos piezas como objetos editables separados. El catálogo local AV-A se amplió con cuatro capturas y el inventario de la mira.

Desde el worktree, con el catálogo AV-A ya generado:

```powershell
& ..\blender-portable\blender-4.5.18-windows-x64\blender.exe --background --python-exit-code 1 --python tools/blender/umbral_iron_sights.py -- ..\genesis-av-a-studio
```

La siguiente revisión es artística. El recurso permanece en Blender.

# AV-C.1 — Estudio anatómico de movimiento

La escena independiente `assets/source/viewmodels/anatomical-motion-studio.blend` contiene el original y la candidata, con el mismo modelo neutral, sus rigs y tres cámaras. No contiene armas ni geometría del arsenal. En el dorso y en el vídeo, el original aparece a la izquierda. La cámara de palma invierte el orden visual.

## Causa y corrección

La auditoría original se ejecutó antes de cambiar las poses. La cadena `forearm → wrist → palm` y las continuidades entre falanges están conectadas en sus pivotes. Las raíces de los dedos conservan sus posiciones independientes en la palma. Los ejes locales son ortogonales, los pesos de la jaula suman uno con error máximo de 3,65 × 10⁻⁸, hay hasta cuatro influencias y el modificador preserva volumen. No se encontró un fallo de bind pose o de conectividad que justificara reconstruir el rig.

La deformación se concentra al acumular flexión en las falanges medias y distales y al oponer el pulgar. La muñeca aislada, probada en flexión y extensión de ±0,55 rad, no reprodujo el estiramiento acusado de AV-C. Los resultados señalan la pose y el montaje como factores predominantes, aunque no aíslan toda la deformación que se observaba en la composición.

La candidata reduce flexión distal, deja la flexión media como contribución principal y limita la oposición del pulgar. El canal de la muñeca, los pivotes, la topología, los pesos y el modificador se conservaron. La pose abierta coincide vértice a vértice dentro de una tolerancia de 2 × 10⁻⁶ unidades Blender.

| Pose | Aristas fuera de 0,65–1,35 veces su longitud neutral, original → candidata | Volumen global relativo, original → candidata |
| --- | ---: | ---: |
| Puño cerrado | 49 → 31 | 0,9809 → 0,9841 |
| Extensión del índice | 21 → 18 | 0,9931 → 0,9943 |
| Oposición del pulgar | 21 → 11 | 0,9938 → 0,9952 |
| Flexión de muñeca | 0 → 0 | 0,9969 → 0,9972 |
| Extensión de muñeca | 0 → 0 | 0,9956 → 0,9959 |

Son mediciones de la superficie evaluada. La estimación de volumen corresponde a toda la mano y el antebrazo. El recuento BVH no detectó cruces entre las regiones aisladas de los dedos en la trayectoria de la candidata. Se excluyen caras compartidas del tejido entre dedos y cruces con la palma, por lo que esta prueba no reemplaza la revisión visual.

## Edición

Selecciona `Rig | Original` o `Rig | Candidata` en **Pose Mode**. El **Action Editor** contiene 12 poses y un clip por rig. Incluye las extensiones individuales de los cinco dedos, el pulgar en oposición y la muñeca en ambos sentidos. Cada clip recorre abierta, relajada, flexión parcial, puño, flexión parcial y abierta, con interpolación Bézier de asas limitadas. La escena guarda los clips activos. El vídeo dura cuatro segundos a 24 FPS y usa las mismas acciones, con encuadre lateral oblicuo.

Desde el worktree, con Blender 4.5.18 LTS:

```powershell
$blender = '..\blender-portable\blender-4.5.18-windows-x64\blender.exe'
& $blender --background -t 6 --python-exit-code 1 --python tools/blender/anatomical_motion_studio.py -- ..\genesis-avc1-motion --audit
& $blender --background -t 6 --python-exit-code 1 --python tools/blender/anatomical_motion_studio.py -- ..\genesis-avc1-motion
```

El catálogo local reúne nueve renders y el MP4. La candidata aún presenta compresiones localizadas en el puño. El cierre de dedos y la naturalidad de la silueta quedan para aprobación artística.

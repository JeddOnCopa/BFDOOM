# AV-C.2 — Refinamiento anatómico localizado

La escena editable `assets/source/viewmodels/anatomical-deformation-refinement.blend` conserva dos colecciones de revisión, AV-C.1 de referencia y AV-C.2 como candidata. Ambas reproducen el mismo clip de 96 fotogramas a 24 FPS, con iluminación, escala y cámaras iguales. El MP4 aplica el clip en tres vistas consecutivas, cuatro segundos por vista. La evaluación se realiza sin elementos del arsenal.

## Cambios seleccionados

- Se mantuvo **Preserve Volume**. Ambas manos conservan los 534 vértices de control, la topología, los pesos y las 18 articulaciones. La verificación al reabrir confirmó igualdad de la geometría base y cero activación de correctivas al abrir la mano y al retornar a neutral.
- Se añadieron nueve Shape Keys reversibles. Añaden relieve dorsal y un ensanchamiento leve en las bisagras de falange. Cada una afecta entre 8 y 16 vértices de la jaula. La intensidad se activa gradualmente según la rotación local y se edita desde **Object Data → Shape Keys**. Pueden silenciarse en la candidata para compararla con la referencia.
- Se moderó el giro de oposición del pulgar en la base y se repartió una torsión menor hacia la siguiente articulación. Los demás canales del clip permanecen iguales.

| Indicador en el puño | AV-C.1 | Solo correctivas | AV-C.2 |
| --- | ---: | ---: | ---: |
| Volumen global relativo a neutral | 0,984144 | 0,987041 | 0,987422 |
| Aristas fuera de 0,65–1,35 veces la longitud neutral | 31 | 32 | 31 |
| Pares de caras de regiones de dedos en cruce | 0 | 0 | 0 |

En flexión parcial, el volumen global pasó de 0,993860 a 0,996485. El clip candidato no detectó cruces BVH entre regiones separadas de los dedos en los 96 fotogramas. La prueba excluye cruces con la palma o entre caras de la misma región. En el detalle lateral se conserva un perfil ligeramente más lleno en las bisagras. La diferencia es sutil y persisten compresiones locales en el puño. El cierre y el pulgar quedan pendientes de revisión artística.

## Exportación futura

La topología común permite exportar deltas de morph en el espacio local de la malla y muestrear sus pesos junto con las rotaciones. La futura integración deberá aplicar los deltas antes del skinning y comprobar paridad con Blender. Si el runtime conserva su mezcla lineal, deberá medirse la diferencia respecto al resultado de Preserve Volume. Los drivers son controles de autoría de Blender. Una exportación futura puede convertirlos en curvas o pesos muestreados.

Desde el worktree:

```powershell
& ..\blender-portable\blender-4.5.18-windows-x64\blender.exe --background -t 6 --python-exit-code 1 --python tools/blender/anatomical_deformation_refinement.py -- ..\genesis-avc2-refinement
```

El catálogo local reúne 13 capturas, el MP4 y el informe completo. La escena guardada conserva únicamente el clip original de cuatro segundos. Las repeticiones para las distintas cámaras pertenecen al vídeo.

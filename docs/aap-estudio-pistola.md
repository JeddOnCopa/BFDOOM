# Estudio anatómico de la pistola

Abre `assets/source/viewmodels/pistol-anatomical-studio.blend` en Blender 4.5.18 LTS y guarda una copia con **Save As** antes de editar.

1. En el Outliner, abre `03 | Pose candidata editable`. Selecciona `Anclaje | Dominante` o `Anclaje | Apoyo` en **Object Mode**. Usa **G** para trasladar el antebrazo completo y **R** para girarlo respecto a la pistola.
2. Para editar dedos o muñeca, selecciona `Rig | Dominante` o `Rig | Apoyo` y cambia a **Pose Mode**. Los huesos `forearm`, `wrist` y `palm` controlan antebrazo, muñeca y palma. Cada dedo tiene una cadena de tres articulaciones desde `.0` hasta `.2`, con los prefijos `thumb`, `index`, `middle`, `ring` y `little`. Rota las articulaciones en ejes locales. Ajusta `thumb.0` para la oposición del pulgar.
3. Usa las cámaras `FPS | reposo`, `FPS | ADS`, `Inspección | lateral` e `Inspección | superior`. Para comparar el agarre anterior, activa la colección `02 | Referencia AW-GPU-BUG-005` y oculta `03 | Pose candidata editable` en el visor y el render. La colección `00 | Original conservado` retiene el rig y la jaula originales.
4. Si quieres volver a la candidata inicial, abre otra copia del archivo del checkpoint. La inspección puede ejecutarse sobre cualquier copia guardada que conserve los nombres indicados.

Los anclajes y articulaciones usan controles FK nativos. IK queda para una fase de animación si las transiciones lo requieren. La cámara ADS cambia el punto de vista sobre el mismo agarre estático. La revisión usa el material procedural de la jaula y conserva la textura horneada de ejecución como imagen empaquetada. Sus UV de ejecución pertenecen al recurso AWT1.

Desde el worktree de desarrollo, ajusta la ruta del ejecutable si tu instalación está en otro sitio.

```powershell
$blender = '..\blender-portable\blender-4.5.18-windows-x64\blender.exe'
& $blender --background --python-exit-code 1 --python tools/blender/pistol_studio.py -- ..\genesis-aap-studio
& $blender --background --python-exit-code 1 --python tools/blender/pistol_studio.py -- ..\genesis-aap-studio assets/source/viewmodels/pistol-anatomical-studio.blend
```

El primer comando regenera la escena, renders y métricas. El segundo mide la escena guardada. La herramienta obtiene la distancia firmada mínima a los planos de cada pieza convexa. Un valor interior positivo indica profundidad. Los umbrales de revisión son 0,002 para proximidad superficial y 0,010 para penetración profunda, en unidades locales del viewmodel. El recuento es por pieza y un vértice puede contar en más de una.

| Mano y pieza | Vértices interiores a más de 0,002 antes → candidata | Profundidad máxima antes → candidata |
| --- | ---: | ---: |
| Dominante, cuerpo principal | 658 → 0 | 0,073904 → 0 |
| Dominante, empuñadura | 439 → 5 | 0,088285 → 0,005252 |
| Apoyo, cuerpo principal | 779 → 0 | 0,073805 → 0 |
| Apoyo, todas las piezas | 789 → 4 | 0,073805 → 0,007759 |

La candidata tiene cero vértices por encima de 0,010. Persisten contactos y penetraciones poco profundas. La métrica muestrea vértices frente al arma y no comprueba todos los cruces entre triángulos o entre manos. Las vistas auxiliares permiten evaluar el cierre de los dedos y la continuidad visual, que quedan sujetos a aprobación artística. Los renders corresponden a Blender. En esta fase el motor sigue utilizando su pose existente.

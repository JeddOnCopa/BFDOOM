# AAP-C.1 — Proporciones del mango

La escena `assets/source/viewmodels/pistol-proportion-experiment.blend` contiene tres colecciones de arma independientes. Se abre con `01A | Original` visible. Para alternar, habilita en el Outliner la colección deseada para visor y render y oculta las otras dos. Los rigs y la pose candidata AAP-C son compartidos. La escena original se conservó como archivo independiente.

El experimento escala las dos piezas del mango desde su borde superior. El ancho se mide en el eje transversal. La profundidad longitudinal y las otras diez piezas se conservan. Las manos, poses, materiales, luces y las cuatro cámaras son idénticos entre variantes. Se verificaron las proporciones geométricas y los 12 renders de 960 × 540.

| Variante | Longitud × anchura | Penetración máxima | Vértices profundos por pieza, dominante / apoyo |
| --- | --- | ---: | ---: |
| A · Original | 100 % × 100 % | 0,007759 | 0 / 0 |
| B · Extended | 120 % × 100 % | 0,021714 | 21 / 35 |
| C · Extended Wide | 130 % × 110 % | 0,040698 | 74 / 72 |

Los recuentos suman muestras por pieza con profundidad mayor que 0,010 unidades locales. La prueba mide vértices dentro de volúmenes convexos del arma. Las mallas anatómicas conservan la misma deformación en las tres variantes.

**Observaciones visuales.** B alarga la silueta en primera persona y ocupa más espacio entre los antebrazos. La vista lateral todavía muestra dedos curvados por delante del mango. C hace más dominante el bloque inferior, especialmente en ADS, y agrava la intersección con la pose fija. Ninguna variante resuelve por sí sola la naturalidad del agarre. La comparación queda para revisión del fundador. La decisión artística previa sobre AAP-C sigue vigente.

Para regenerar la escena y el catálogo desde el worktree:

```powershell
& ..\blender-portable\blender-4.5.18-windows-x64\blender.exe --background --python-exit-code 1 --python tools/blender/pistol_proportions.py -- ..\genesis-aap-c1-proportions
```

El catálogo local `build/genesis-aap-c1-proportions/index.html` reúne las cuatro vistas y enlaza las mediciones completas.

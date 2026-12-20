# AV-B — Evolución de materiales de Umbral

La escena editable `assets/source/viewmodels/umbral-material-evolution.blend` abre con los cinco acabados procedurales. Conserva la silueta, la geometría y ambas miras del checkpoint AV-A.7. Las colecciones `AV-B | Horneado 512` y `AV-B | Horneado 1024` permiten revisar cada atlas sobre una copia evaluada. Para alternar, habilita una colección y oculta las otras en visor y render.

La autoría retiene grafito pavonado, acero satinado, negro mate, polímero óxido y esmalte mineral. Se añadieron una variación cromática tenue y microtextura de normales. El horneado reutiliza el enfoque de emisión ya empleado para la piel. Cycles hornea Base Color en sRGB, Roughness y Metallic lineales, y Normal lineal en espacio tangente +Y. Los ocho PNG están empaquetados en la escena y también se entregan como archivos individuales. Son candidatos de evaluación para una posible integración.

## UV y comparación

La copia de horneado usa un atlas compartido con un margen de 4 texeles a 512 y 8 a 1024. La auditoría a 512 midió **63,27 % de cobertura** y cero solapamientos muestreados. Separó 72 triángulos degenerados o casi degenerados del bevel aprobado, sin borrarlos. La prueba muestrea al centro de texel y no certifica solapamientos subpíxel.

| Resolución | Base Color | Roughness | Metallic | Normal | Total PNG |
| --- | ---: | ---: | ---: | ---: | ---: |
| 512 × 512 | 135.736 B | 148.213 B | 17.729 B | 340.675 B | **642.353 B** |
| 1024 × 1024 | 363.975 B | 411.499 B | 44.490 B | 1.109.349 B | **1.929.313 B** |

Ambos atlas conservan la diferencia de materiales en la vista general. En detalle, 512 suaviza la microtextura y muestra más irregularidad en los bordes pequeños. 1024 retiene mejor el relieve fino y ocupa aproximadamente tres veces el tamaño comprimido. El mapa normal muestra la mayor diferencia al reducir 1024 a 512. El error absoluto medio por canal en escala 0–1 fue 0,004595 en Normal, 0,001131 en Roughness, 0,000278 en Base Color y 0 en Metallic. El inventario guarda también el P95. La resolución final queda pendiente de aprobación artística.

La estimación sin compresión ni mipmaps para Base Color RGB8, Roughness R8, Metallic R8 y Normal RGB8 es de 2 MiB a 512 y 8 MiB a 1024. Es un cálculo de referencia. Los formatos de GPU quedan para una futura integración.

## Reproducción

Desde el worktree, con el catálogo AV-A ya generado:

```powershell
& ..\blender-portable\blender-4.5.18-windows-x64\blender.exe --background -t 6 --python-exit-code 1 --python tools/blender/umbral_materials.py -- ..\genesis-av-a-studio
```

La verificación reabrió la escena, comparó mallas y transformaciones con AV-A.7, y cotejó los ocho PNG externos con los bytes empaquetados. El catálogo incluye seis renders con cámaras e iluminación comunes.

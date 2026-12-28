# MS-01 — Materiales de enemigos

Base Windows `ca19f312937142f76077443e62ff1906076a497d`. El fundador aprobó físicamente el Hitmarker Hotfix y cerró AW-VIS-007 y AW-BUG-008. MS-01 conserva las retículas, el hitmarker, las cinco poses AWE1, los ocho anclajes de autoría y la simulación existente.

## Inventario

| Familia | Vértices por pose | Triángulos por pose | Representación de partida |
|---|---:|---:|---|
| Sentinel | 2.736 | 912 | AWE1, color por cara |
| Stalker | 2.772 | 924 | AWE1, color por cara |
| Tank | 2.808 | 936 | AWE1, color por cara |
| THE COMPILER | 3.072 | 1.024 | AWE1, estudio artístico |

AWE1 conserva 512.544 bytes y la geometría y las poses existentes. AWU1 aporta 45.572 bytes de UV por esquina, compartidas por las cinco poses. Los vértices se exportan como triángulos expandidos, con el mismo orden de AWE1. Los límites de familia, el número de vértices, la pertenencia a cada celda y la integridad del atlas se comprueban al inicializar. El exportador coteja las posiciones cuantizadas con el fotograma base de AWE1.

La UV se proyecta localmente por cara. Los solapamientos dentro de una celda son deliberados para reutilizar el acabado en piezas con el mismo material. Hay siete celdas ocupadas de dieciséis, un 43,75 %, con un margen de 12 texeles por celda. Los polímeros, el metal mecanizado y el sensor se comparten. Cada blindaje tiene su propia celda. El catálogo y los hashes finales están en `build/genesis-ms01-enemy-materials`.

## Horneado y ejecución

El script de Blender evalúa los acabados de material, crea los cuatro mapas y genera un atlas compartido de 512 × 512 en dos capas RGBA8. La primera contiene Base Color sRGB y Roughness lineal en alfa. La segunda contiene Normal lineal y Metallic en alfa. Los cuatro niveles mip se generan por promedio en espacio lineal y se renormalizan las normales antes de cuantizarlas. La escena conserva una UV explícita `MS01`. Blender invierte el canal verde de normal en su nodo de autoría por el cambio de origen de UV.

SDL3 usa una textura persistente y un sampler propio compartidos por todos los enemigos. La subida inicial usa el mismo contrato de fence. El material se marca en los vértices de la pasada de mundo existente. El shader usa dos muestras para el material, descodifica RGB y calcula la base tangente por derivadas. El acabado utiliza roughness y metallic en una aproximación especular. La normal usa la modulación tangente, con una contribución limitada. La iluminación recibe el nivel ambiental y el pulso de combate. La evaluación conserva el filtrado del sampler UNORM sobre RGB codificado antes de la descodificación. Los valores de cada nivel mip sí se promedian linealmente. El muestreo y la iluminación del arsenal conservan su ruta anterior.

El atlas ocupa 2.785.280 bytes de texeles, aproximadamente 2,66 MiB, más el coste de asignación del driver. El staging del mismo tamaño se libera tras el fence inicial. No hay copias de textura por enemigo, asignaciones nuevas por fotograma ni pases nuevos. Los estudios locales de preparación CPU usaron 3.796 triángulos por muestra, con medianas de 0,031 ms para color por cara y 0,060 ms con UV. Excluyen SDL, codificación GPU, sombreado y presentación. No se midieron FPS físicos.

## Reproducir

Desde el worktree de Operation Genesis, usando las herramientas locales ya autorizadas.

```powershell
$blender = Resolve-Path ..\blender-portable\blender-4.5.18-windows-x64\blender.exe
$source = Resolve-Path ..\genesis-hostility-combat-identity\combat-identity-studio.blend
$out = (New-Item -ItemType Directory -Force ..\genesis-ms01-enemy-materials).FullName
$assets = (Resolve-Path bfsdl\assets\gpu).Path
& $blender --background -t 6 --python-exit-code 1 --python tools\blender\ms01_enemy_materials.py -- $source "$assets\combat-identity.awe" $out $assets
py -3 tools\gpu\compile_industrial.py combat_arsenal
```

Cuando exista un ejecutable D3D12 autorizado, `--native-core-preview --enemy-material-study` presenta juntas las cuatro familias. `--enemy-material-reference` selecciona color por cara en ese mismo estudio. THE COMPILER se dibuja como modelo independiente de diagnóstico y no participa en la simulación. Para capturar ambas rutas bajo el mismo encuadre se preparó este comando.

```powershell
py -3 tools\gpu\capture_enemy_materials.py .\ArithmeticWarfare.exe ..\genesis-ms01-enemy-materials
```

## Matriz de cierre

| Componente | Estado |
|---|---|
| Sentinel, Stalker y Tank | Atlas y UV integrados en el flujo de dibujo de Combat Identity. Muestreo D3D12 pendiente de ejecución. |
| THE COMPILER | Exportación y flujo de diagnóstico de cuatro modelos comprobados en CPU. Ejecución D3D12 pendiente. |
| Cuatro canales y UV | Dos generaciones idénticas para los recursos de ejecución. Comparativa con la misma cámara e iluminación en Blender. |
| Rust y shaders | Validación de datos, rechazo de recursos corruptos, comprobación de tipos y compilación DXBC aprobados. |
| Regresión | 15 pruebas focalizadas aprobadas, un benchmark manual omitido. Los 3.077 registros de Configuration First y la traza regenerativa a 30, 60 y 120 FPS coincidieron. |
| Evidencia GPU | Pendiente. La compilación estática local se detuvo en `dlltool.exe` ausente. Solo está disponible la toolchain GNU y Visual Studio Installer no enumeró una instalación MSVC. La comprobación de tipos con SDL dinámica y D3DCompiler independiente no genera un ejecutable de validación. |

La validación GPU y física queda pendiente para la siguiente compilación autorizada. Las evidencias de Blender y CPU no certifican la presentación D3D12. MS-02 a MS-05 quedan fuera de este checkpoint.

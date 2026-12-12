# Operation Genesis — Overdrive

## Decisión técnica

Se mantiene el rasterizador CPU y el compositor 2D como referencia. La cámara del viewmodel usa el centro del área jugable en píxeles, convertido a la cuadrícula de muestreo. Su focal equivale a unos 61,5° verticales y se calcula sin depender del FOV del mundo. La muesca trasera y el punto delantero comparten eje en ADS estable. El clipping contra el plano cercano conserva la parte visible de los triángulos sin asignaciones temporales. La malla de pistola sigue siendo experimental. El trabajo pendiente del pipeline incluye recursos indexados independientes, articulaciones y herramientas de inspección.

La interfaz separa transiciones de sesión y efectos de plataforma. `bfsdl/src/interface.rs` valida las transiciones y emite órdenes, mientras el adaptador SDL será responsable de la ventana, los eventos y la vida útil de la VM. El catálogo reutiliza los nombres de los cuatro artefactos de First Look. Las acciones destructivas de una partida pausada requieren confirmación. El modelo queda probado de forma independiente. La integración visual, el arranque por doble clic, las preferencias y la persistencia siguen pendientes.

## GENESIS-REPLAY-01

La traza por byte registra posición, orientación, salud, coordenadas de enemigos y respuestas de las consultas espaciales. El byte 89, tick 473, produce el primer desacuerdo de salud. Ambos programas tienen al jugador en (3, 8,5), mirando al este con pitch neutro, y al tercer enemigo en (10,5, 8,5). La escopeta equipada emite la consulta 3. Nightfall responde 3 y baja la salud de 5 a 2. Genesis responde 0 y deja la salud en 5. El punto medio está a 7,5 casillas. Los volúmenes del enemigo quedan fuera del nuevo alcance de siete casillas. El byte 93 registra la primera discrepancia del contador de enemigos. Nightfall gana y Genesis agota el replay. Se conserva la grabación original y la campaña distribuida. Queda pendiente una nueva grabación de victoria de Genesis y la comprobación de divergencias posteriores al primer fallo.

Comando desde el worktree, con el banco headless optimizado compilado:

```powershell
& ..\genesis-overdrive-bench.exe --trace-replay ..\genesis-first-look\genesis-campaign-550.bf ..\victory.input ..\genesis-overdrive-evidence\genesis-victory.csv
```

Repetir con `kinetic-spatial-continuous-campaign.bf` para obtener la referencia Nightfall.

## Trazabilidad del checkpoint

| Requisito | Implementación o evidencia | Estado |
|---|---|---|
| 5, 7, 10. Proyección, clipping y ADS | Pruebas geométricas, prueba de visibilidad de la mira y capturas a tres resoluciones | Verificado en headless. Aceptación física y artística pendiente |
| 18, 22, 40. Ciclo de sesión | Máquina de estados y pruebas de pausa, confirmación, reinicio, final y fallo de carga | Verificado como modelo. Integración SDL pendiente |
| 37–38. Replay experimental | Comparación CSV Nightfall y Genesis, consulta 3 al byte 89 | Primer fallo explicado. Nuevo replay pendiente |
| 42. Regresión | Biblioteca Rust y banco con fixtures, incluidos replays de campaña histórica | Verificado en headless. Suites completas vía Cargo y validación SDL pendientes |
| 45–51. Rendimiento | Banco headless con referencia desde 9e44ed7, mismas entradas y plataforma | Medición de CPU. Presentación SDL y RSS pendientes |
| 57–60. Distribución | Artefactos históricos y checkpoints conservados | Ejecución SDL/MSVC y nuevo ZIP pendientes |

El perfil de calidad usa los atributos del proyecto como criterios internos. Este checkpoint cubre adecuación funcional mediante pruebas de geometría y transiciones, compatibilidad mediante los replays históricos, mantenibilidad mediante separación de plataforma y fiabilidad mediante recuperación de carga en el modelo de interfaz.

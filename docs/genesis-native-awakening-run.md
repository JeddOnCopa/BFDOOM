# Native Awakening — Phase IV

## Ejecución experimental

Desde una compilación Windows x64 de Arithmetic Warfare con SDL3:

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --resolution 960x540 --fps 60
& .\ArithmeticWarfare.exe --native-core-preview --resolution 640x360 --fps 60 --reduced-effects --mono
```

La variante carga Gunplay Lab desde AWMAP embebido. Acepta resolución, FOV, número de rayos, límite de FPS, archivo de controles, sensibilidad, modo de ventana y opciones visuales. Conserva el perfil de cuchillo estándar. Ejecutar sin argumentos sigue abriendo el menú histórico. La ruta histórica continúa aceptando su artefacto .bf.

WASD mueve, el ratón apunta, Q/E gira, Shift activa sprint, C agacha/desliza, Espacio salta, clic izquierdo o F dispara, R recarga, O interactúa y 1–4 seleccionan arma. El botón derecho activa ADS con arma de fuego y guardia con cuchillo. Escape pausa, M alterna minimapa, F6/F7 ajustan FOV, F8 muestra volúmenes, F11 alterna pantalla completa y X sale.

## Presentación y evidencias

`native_preview.rs` usa los controles y bindings existentes, el reloj de 60 Hz y el planificador de presentación SDL3. El flujo experimental se selecciona antes de abrir una fuente BF o instanciar la VM. `native_presentation.rs` consume `LabSnapshot` y `WorldEvent` para adaptar terreno, entidades, HUD y pose al raycaster y a los compositores existentes. Los efectos de disparo, impacto y eliminación envejecen por tick. El minimapa nativo muestra la geometría estática y la casilla recorrida; la revelación histórica de contenido y el golpe visual de guardia quedan pendientes de equivalencia.

La prueba de framebuffer corrió desde un directorio sin archivos .bf y generó escenas inicial y de impacto a 960 × 540. Otra captura del banco usa las fuentes reales del HUD. SDL pasó la comprobación de tipos. El enlace GNU local se detuvo en dependencias Windows porque falta `dlltool.exe`. La prueba SDL dummy del nuevo perfil está preparada y pendiente. Tampoco se validaron todavía entrada física, pantalla completa, RSS Windows ni tiempos de presentación SDL.

IA y raycasting comparten ahora el recorrido DDA histórico. En igualdad de distancia de frontera se visita X primero. La prueba fija el comportamiento en ambos sentidos de una esquina real de Gunplay Lab. La trayectoria de proyectiles sigue utilizando intersecciones de volúmenes y prioridad de obstáculos.

## Medición headless

Banco optimizado a 960 × 540, 120 muestras tras 10 de calentamiento, mismo artefacto lógico, escena en reposo, reloj virtual de 60 Hz, mismo renderizador y estado de actores verificado por tick. Los datos son coste de procesamiento, sin SDL, espera, FPS efectivos ni estimación de memoria.

| Ruta | Simulación P95 | Render P95 | Total P50 | Total P95 | Total P99 | Total máx. |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| BFVM | 0,066 ms | 4,006 ms | 2,540 ms | 4,041 ms | 4,391 ms | 37,050 ms |
| Rust | 0,008 ms | 3,979 ms | 2,473 ms | 3,987 ms | 4,555 ms | 5,894 ms |

Una repetición concurrente con las pruebas elevó los percentiles de render de ambos perfiles y cambió su orden. El banco corto no demuestra una aceleración gráfica sostenida. Para reproducirlo ejecutar `native_awakening_headless_benchmark --ignored --nocapture` de forma aislada con `BFENGINE_NATIVE_FIXTURES`.

La campaña y el jefe todavía dependen del perfil histórico. GENESIS-REPLAY-01 continúa abierto. El candidato MSVC y la aceptación física siguen pendientes, sin publicación ni workflow remoto en Phase IV.

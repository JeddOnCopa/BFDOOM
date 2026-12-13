# Operation Genesis — Overdrive II

## Arquitectura y trazabilidad

| Requisito | Implementación y verificación | Estado |
|---|---|---|
| Arranque, navegación y escenarios | `bfsdl/src/interface.rs` crea filas, resuelve el foco y traduce selección en efectos. `bfsdl/src/main.rs` adapta SDL, resuelve recursos junto al ejecutable y recupera errores de carga | Pruebas headless y comprobación de tipos contra SDL3 |
| Sesión, pausa y final | La VM permanece viva al pausar. El adaptador deja de emitir ticks y libera el ratón. Las salidas confirmadas consumen la sesión y el lanzador crea otra VM y sus recursos. La CLI conserva su ruta original | Modelo probado. Enlace y sesión SDL pendientes |
| Ajustes | Resolución, límite de FPS, efectos reducidos y pistola 2D/3D. Los cambios se aplican al iniciar o reiniciar una sesión | Probado en el modelo. FOV, modo de ventana, HUD, VSync, cámara y controles desde interfaz pendientes |
| Persistencia | Esquema 1, valores predeterminados, validación estricta y reemplazo mediante archivo temporal sincronizado. Se guarda al cargar, terminar o salir tras un cambio | Pruebas de archivo y recuperación. Verificación de Windows empaquetado pendiente |
| Distribución | Workflow manual `genesis-overdrive-preview.yml` y opción `--overdrive` del empaquetador. Usa Nightfall y los tres laboratorios de First Look con hashes conocidos | Preparado localmente. Windows MSVC y ZIP pendientes |
| GENESIS-REPLAY-01 | Se conserva la traza del byte 89 y el replay histórico. La distribución apunta a Nightfall | La victoria experimental sigue abierta |

Se reutiliza el compositor de caracteres SDL y la fuente bitmap de `font8x8 0.3.1`, con metadatos y licencias recogidos por el empaquetador. Las dependencias no cambian. La descarga bloqueada por Cargo.lock en la caché local resolvió la ausencia de `font8x8`. La comprobación de tipos usó un manifiesto temporal con SDL dinámico y las mismas versiones. El binario de distribución mantiene SDL estático. El build GNU y las pruebas Cargo completas de BFVM se detienen por `dlltool.exe` ausente. El target MSVC y una toolchain MSVC funcional no están disponibles localmente.

## Verificación nativa pendiente

Al autorizar CI, ejecutar manualmente el workflow desde un ref que contenga este checkpoint. El workflow compila con MSVC y SDL estático, ejecuta las pruebas BFVM/BFSDL (incluida la presentación SDL dummy del menú), empaqueta y ejecuta cada escenario desde el directorio extraído.

En una máquina Windows autorizada, abrir el ejecutable extraído desde un directorio de trabajo ajeno al paquete. Entrar al Lab 550, abrir pausa y cancelar un reinicio. Reanudar, verificar que un clic de menú no dispara, probar pérdida de foco y volver al menú. Repetir con el Lab 450 y la campaña. Cambiar resolución y pistola, salir y abrir el ejecutable otra vez. Verificar recuperación al retirar temporalmente un artefacto en una copia de prueba. La sesión física, estabilidad nativa, reevaluación de rendimiento y aceptación artística permanecen pendientes.

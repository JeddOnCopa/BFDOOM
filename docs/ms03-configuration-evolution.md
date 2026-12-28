# MS-03 · Configuration Evolution

Base `0106f17` en `feature/genesis-ms03-configuration-evolution`. Los valores iniciales de combate y regeneración conservan la referencia aprobada. El techo al 150 % es una propuesta de presentación de Combat Identity pendiente de confirmación física del fundador.

| Área | Estado local |
|---|---|
| A–B · Inventario y enemigos | Salud, daño, patrulla, alcance, cadencia y cuerpo conectados a Rust. Búsqueda y persecución editables para Sentinel. THE COMPILER conserva su alcance de estudio visual. |
| C · Animaciones | Reproducción, mezclas, duración, repetición y escala configurables. Claves de selección de clips, materiales y estados siguen ligadas a los recursos aprobados. |
| D · Salud | Máximo y tiempos editables. Se preservan prioridad letal, guardia y pausa. |
| E · Presentación | Umbrales, intensidad, transiciones, opacidad y perfil reducido editables. El matiz de derrota continúa ligado al shader. |
| F · Entorno | 100/125/150/175 % conservados. 150 % provisional en el perfil moderno. |
| G–H · Configuración efectiva | Carga tipada, precedencia y volcado previo a SDL. Las entradas del volcado incluyen un resumen por perfil y sus fuentes. |
| I–K · Evidencias, regresión y recuperación | Siete comparaciones A/B/A en una sonda nativa local. La prueba CLI integrada y la comprobación gráfica de D3D12 quedan pendientes. |

La sonda A/B/A solo cambia un parámetro de cada vez, ejecuta los consumidores Rust y restaura cada perfil sin recompilar. Las métricas de animación son coordenadas de una articulación. Las de color son valores calculados antes de entrar al shader. Los resultados no equivalen a una inspección visual. Los scripts, archivos de perfil, CSV y registros se conservan en `build/genesis-ms03-configuration-evolution/`.

El compilador local comprobó SDL mediante `cargo check` en el proyecto auxiliar con dependencias en caché. La compilación release del ejecutable normal se detuvo porque la toolchain GNU no encontró `dlltool.exe`. La próxima validación Windows deberá comprobar los argumentos CLI, capturas del techo y secuencia de daño, y confirmar que la configuración externa se aplica desde la distribución sin recompilar.

La [guía editable](gameplay-configuration-reference.md) documenta unidades, límites, restauración y precedencia.

La traza de Configuration First reproduce los 3.077 registros de referencia, SHA-256 `0820665418b32755378cc41dc051b18e6a4e5ad644889df984913665141e9bf5`. La traza de salud es idéntica a la referencia a 30, 60 y 120 FPS tras normalizar los finales de línea (la evidencia anterior usa CRLF).

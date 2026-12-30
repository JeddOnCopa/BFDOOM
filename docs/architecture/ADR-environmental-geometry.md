# ADR · Geometría ambiental

**Decisión experimental EA-00.** Usar mallas estáticas con instancias en la escena Blender y en GLB. El primer consumidor Rust admite OBJ triangulado con transformaciones horneadas y materiales remapeados al atlas industrial. Una AABB global y rangos por objeto permitan auditar el coste y preparar la siguiente etapa. La GPU reutiliza el búfer persistente, profundidad y atlas actuales. No se añade un formato binario ni dependencias de runtime.

| Dependencia actual | Estrategia |
| --- | --- |
| `native_map::Map` y AWMAP | Mantener la cuadrícula y su autoridad histórica. Separar los recursos visuales nuevos. |
| `gpu_scene::Environment::from_map` | Adaptar la entrada de vértices estáticos. Conservar los rangos dinámicos de puertas históricas. |
| `industrial::Surface` | Reutilizar el atlas y sus mips en el prototipo. GLB conserva materiales de autoría. |
| `spatial::Body`, altura y proyectiles | Mantener barridos, techo y colisiones de cuadrícula. Evaluar proxies de colisión y un índice compartido antes de admitir escenas jugables. |
| Navegación, entidades y puertas | Mantener celdas, estados autoritativos y posición de actores. Diseñar vínculos explícitos de objeto a entidad antes de integrar puertas nuevas. |
| Cámara | Reutilizar proyección y uniformes. Usar encuadre fijo sin asociar la posición de la cámara al mapa de simulación. |
| Minimapa | Mantener descubrimiento de celdas en perfiles históricos. Un mapa por planta requiere la futura representación de navegación. |

Los objetos visuales arbitrarios incluyen escaleras y alturas superpuestas. Una cuadrícula de alturas o sectores de una planta pierde parte de esa geometría. Portales requieren segmentación confiable y una BVH solo se justifica al incorporar consultas o medir problemas de visibilidad. El coste inicial de aplanar instancias es memoria proporcional a los triángulos **colocados**. Se revisará en Checkpoint II con contadores antes de incorporar instancias GPU. Para colisiones, evaluar proxies convexos y AABB antes de introducir triángulos o un índice jerárquico.

El baseline Windows aprobado `e80785e` desciende de `76f0d87`. La diferencia toca únicamente el workflow y dos validadores GPU. La rama ambiental parte de `e80785e` para preservar ambos estados y la evidencia de validación.

Para Checkpoint II, medir primero el pase estático a 720p sobre Iris Xe y revisar el estudio artístico. Después decidir si merece la pena retener instancias e índices hasta el GPU y diseñar proxies separados. El modo ambiental de este checkpoint carece de interacción espacial con la malla. Permanecen como backlog independiente MP5, anatomía, prueba física de una futura relación de velocidad del 60 % del jefe, ataques energéticos y suite Python general. Se conserva el 50 % actual y la política de jefes sin regeneración. Ch4t6pt permanece sin implementar y se reserva como futura excepción con la política del jugador.

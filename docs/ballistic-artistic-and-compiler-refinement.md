# Ballistic Ascension · Refinamiento artístico y persecución

Base funcional aprobada `18116ce`, con validación complementaria en `8bc4376`.

## AW-VIS-008

La MP5 utilizaba la geometría de su estudio original y las coordenadas de ambas manos de Estrato. La candidata acerca la mano dominante a la empuñadura y lleva la mano de apoyo hacia la cubierta delantera, con un desplazamiento propio de recarga que sigue la curva de la pose. Las manos y el arma reciben la misma transformación de reposo, ADS y recoil. Se conservan el rig, la prueba de profundidad y las estadísticas de la MP5.

El estudio Blender incluye acero pavonado, polímero, esmalte y acero expuesto. Los detalles de autoría por nodos permanecen en Blender. El recurso AWM1 conserva el contrato de posiciones, normales y color por vértice. Los anclajes frontal y superior son marcadores de escena sin efectos en el juego.

`tools/blender/ballistic_mp5_study.py` reconstruye la escena editable y el AWM1 con Blender. `tools/ballistic_refinement_probe.rs` exporta las poses de reposo, ADS y recarga desde el compositor Rust. `tools/blender/ballistic_viewmodel_comparison.py` genera comparativas de la geometría resultante con cámara e iluminación iguales. Estas imágenes aproximan la presentación del recurso y permiten revisar contactos y oclusión. La comprobación D3D12 y la aceptación artística quedan pendientes.

## AW-BOSS-003

El perfil anterior configuraba una velocidad absoluta de 5 subunidades por tick. El jefe nacía a 256 subunidades del jugador y el navegador común detenía la marcha al tocar ese umbral de ataque. Sin una posición recordada, el comportamiento volvía al punto inicial.

El perfil balístico obtiene la velocidad del `patrol_step` efectivo de Stalker. El valor predeterminado de `stalker_speed_percent` en `config/ballistics.toml` es 50. A 60 Hz y con Stalker a 18 subunidades por tick, el desplazamiento cardinal libre del jefe es de 9. Con un paso impar se acumula el resto entre ticks. En diagonal la dirección se normaliza y se guarda el resto por eje para reducir la pérdida por cuantización. Las velocidades medidas en colisión o en la distancia de combate dependen de la trayectoria.

El jefe adquiere una posición por visibilidad del mapa, se aproxima hasta el margen del alcance de ataque y puede continuar la marcha durante la pose de ataque. Al perder visibilidad, busca la última posición conocida usando la búsqueda de celdas existente, con recorrido estable y rutas cacheadas. Al agotar la búsqueda, espera contacto. Las consultas del mapa y el barrido del volumen siguen siendo autoritativos. El jefe mira al jugador durante persecución confirmada y conserva las poses esqueléticas de marcha, búsqueda y ataque.

`stalker_speed_percent` reemplaza la antigua clave experimental `chase_step` en la sección `[compiler]` de `ballistics.toml`. Para un perfil personalizado previo, sustituya la clave en esa sección. `enemies.toml` conserva sus claves. La modificación queda restringida al jefe balístico.

Se conservan 8.000 HP, ausencia de regeneración, transición de fase, munición, ataques, daño y condiciones de victoria y derrota. Los replays de un encuentro con IA más agresiva pueden requerir nuevas entradas.

## Validación local

- Con el jugador quieto, la distancia pasa de 256 a 238 subunidades y los dos perfiles registran dos ataques en 180 ticks. La prueba de desplazamiento libre verifica perfiles de Stalker de 7, 18 y 23 subunidades por tick. La prueba de navegación cubre adquisición, pérdida de contacto, desvío alrededor de un obstáculo y readquisición.
- El replay anterior termina en derrota con ambas armas. Un recorrido de evasión por la sala central logra victoria con Estrato en 1.691 ticks y con MP5 en 1.769, con una transición de fase en cada caso. Estos tiempos corresponden a la simulación.
- El modelo pasa de 2.152 a 2.656 triángulos. El AWM1 añade 54.432 bytes. Un sondeo local de CPU midió 0,405 → 0,499 ms por composición y 0,36 → 0,37 µs por tick en el escenario estacionario. Los valores son observaciones del sondeo y pueden variar con la carga del equipo.
- La biblioteca BFSDL aprobó 145 pruebas y el harness Rust aprobó 133, con cobertura compartida. Quedaron omitidas 1 y 15 pruebas optativas, respectivamente. La prueba de campaña comprobó los finales, la cinta y la cadencia de presentación. La traza de Configuration First coincide con las 3.077 líneas del checkpoint III. Los ocho hashes históricos se regeneraron con el resultado esperado.
- Las trazas de victoria fueron idénticas con 30, 60 y 120 lecturas de presentación por segundo. Son pruebas de simulación a 60 Hz. Las 11 pruebas focalizadas de Python pasaron. La suite Python general se interrumpió por duración, con un antecedente local de más de diez horas.
- Los PNG, la escena editable, el catálogo y las trazas están en `build/genesis-ballistic-ascension/artistic-refinement/` desde la raíz del repositorio anfitrión. Las comparativas muestran mayor cercanía entre manos y arma. Los extremos visibles de antebrazo y el contacto en las transiciones de recarga siguen pendientes de revisión artística. AW-VIS-008 y AW-BOSS-003 siguen abiertos hasta la prueba física.

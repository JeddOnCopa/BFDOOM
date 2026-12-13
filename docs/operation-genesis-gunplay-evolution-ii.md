# Gunplay Evolution II

## Estado técnico

Continúa el candidato desde 2652cf0. El artefacto experimental y los protocolos Brainfuck conservan sus bytes. Nightfall mantiene sus reglas históricas, Genesis Lab 550 ms conserva su balance original y el perfil experimental requiere el laboratorio Gunplay y `--gunplay-preview` para activar dispersión y miras. La geometría de armas y manos se comparte entre escenarios Native compatibles. Se conserva `--layered-viewmodel`.

## Auditoría de salud

Cada enemigo posee su propio residuo de 0 a 39. Un impacto de fusil suma una unidad fraccionaria y aplica un punto. En el acarreo, se resta el punto adicional antes de ejecutar la rutina común de impacto y muerte. Si el entero ya es uno, la rutina común satura a cero. Otras armas restan enteros y conservan el residuo del objetivo vivo. La salud matemática es `max(0, 40 × HP - residuo)` en unidades de 1/40. HUD y descriptor siguen usando el entero. El residuo puede permanecer en una celda de un enemigo eliminado, pero carece de efecto en salud cero y el host no devuelve ese objetivo en una consulta posterior. La carga de nivel limpia todas las celdas. Una sesión nueva usa cinta nueva y pasa por la misma carga.

Las pruebas ejecutan Brainfuck y verifican la razón 41/40, los límites de acarreo, muerte, fallo, una consulta por disparo, gasto de un cartucho, aislamiento entre enemigos, mezcla de armas y limpieza al cargar nivel. El incremento de un impacto a menudo no cambia el número de disparos para eliminar a un enemigo de poca salud. El parámetro de salud conserva sus valores.

## Mira y dispersión

Los extremos cardinales de los segmentos de la escopeta se proyectan con la focal de cámara y el radio horizontal de consulta, comprobados en las tres resoluciones y FOV de 60°, 75°, 90° y 105°. Los trazos se separan para mejorar legibilidad. La escopeta sigue emitiendo una consulta por disparo dentro del radio. El arco indica incertidumbre de ese resultado. Un disparo individual puede fallar aunque el objetivo esté dentro del arco. Los volúmenes, el alcance y el daño conservan sus valores.

## Refinamiento visual

- Pistola. Empuñadura con veta propia, base rematada e inserto en la corredera.
- Escopeta. Perfil de madera más estrecho, cantonera oscura e inserto del cuerpo.
- Fusil. Perfil posterior ampliado con dos piezas y guardamanos con grano de polímero.
- Cuchillo. Bisel de acero, remate del mango y una pose de guardia con giro propio.
- Manos y brazos. Palmas y mangas ahusadas, volumen estilizado de dedos, puños y textura de tela. La mano secundaria se acerca a la pieza de recarga y se retira mediante suavizado cúbico. El tiempo de juego define el progreso de cada arma.
- Materiales. Cuatro patrones procedurales sobre coordenadas baricéntricas, cuatro intensidades calculadas por triángulo y sombreado por caras. Los efectos reducidos suprimen el destello. El tamaño del búfer de profundidad se conserva. La rotación raíz se calcula una vez por pose. Los patrones por triángulo pueden mostrar discontinuidades en algunas aristas. La luz sigue siendo estilizada, sin muestreo de iluminación del mundo.

La comprobación de continuidad en recarga y encaje de manos incluye fotogramas del motor. El ajuste final de intersecciones y de las poses requiere valoración física y artística.

## Trazabilidad

| Identificador | Evidencia | Estado |
|---|---|---|
| AW-032 y AW-033 | Identidad de cuatro miras y arco a cuatro FOV y tres resoluciones | Técnicamente verificado |
| AW-034 a AW-036 | Replay de 240 pasos de entrada a 30, 60 y 120 presentaciones simuladas, con consultas, radios, cinta y puntero idénticos | Verificado en el replay. Sensación en partida pendiente |
| AW-037 y AW-042 | Cinco pruebas Python que ejecutan Brainfuck y un replay integrado | Exactitud y aislamiento verificados |
| AW-038 a AW-041 | Modelos originales, manos, recargas y galería comparativa a 640 × 360 y 960 × 540 | Implementado, pendiente de aceptación artística |
| AW-043 | Victoria y derrota Nightfall, hashes históricos, laboratorio 550 y compositor 2D | Regresión headless verificada. Arranque y retorno desde el próximo ZIP pendientes |

El replay de Gunplay usa entradas de disparo, ADS, movimiento, recarga, sprint, slide, cambio de arma y pausa. Comprueba que el reloj se mantiene en pausa. Cada cadencia arranca con una VM y un host nuevos. Las pruebas existentes de navegación comprueban reinicio y retorno como transiciones del modelo de interfaz. El recorrido completo desde SDL queda pendiente.

La referencia de calidad es ISO/IEC 25010:2023, edición 2. La validación Windows conserva el mismo manifiesto de artefactos y añade smoke tests Native de 960 × 540, Nightfall y alternativa 2D con efectos reducidos.

GENESIS-REPLAY-01 sigue abierta. Se mantienen las incidencias de fixtures en CI general, replay Hybrid opcional, PTY Linux y firma pendiente. El estado local permite verificar tipos SDL. El enlace MSVC y la aceptación física requieren un entorno autorizado.

## Cierre de la validación local

Pasaron 62 pruebas Rust de biblioteca, 63 del banco headless con fixtures y cinco pruebas Python de daño Brainfuck. Las suites Rust comparten casos. La galería de 210 capturas compara Arsenal, Gunplay y Gunplay II a 640 × 360 y 960 × 540.

A 960 × 540, el primer pase de 60 segundos registró P95 de 10,594 ms y 15 plazos tardíos. La repetición trazada registró P95 de 10,849 ms y 12 plazos tardíos. El máximo de la repetición fue de 48,929 ms, con 35,380 ms de simulación, 13,103 ms de rasterización y 0,311 ms de viewmodel, incluido en rasterización. No creció el búfer en ese fotograma. Los temporizadores de pared no aíslan la causa del pico. La VM mantuvo 36 904 096 bytes retenidos. No se midieron presentación SDL ni memoria residente del proceso.

Los registros completos están en `build/genesis-gunplay-evolution-ii-evidence`. El candidato conserva los hashes de los artefactos. Windows, el recorrido interactivo empaquetado y la aceptación artística quedan pendientes.
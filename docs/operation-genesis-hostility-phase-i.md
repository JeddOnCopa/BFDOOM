# Hostility Evolution — Fase I

Base 030adb4. El prototipo se activa con `--native --hostility-preview` y se limita al primer centinela. La ruta predeterminada conserva los sprites. La corrección de mira se aplica al perfil experimental de Gunplay donde ya existía la mira dinámica.

## Auditoría y decisión

BFN expone posición, clase, salud, fase y temporizador. Las fases disponibles son desplazamiento, ataque, daño y eliminación. La posición que recibe el dibujo procede de la autoridad espacial BFS o de la interpolación Native existente. El protocolo carece de una orientación corporal autoritativa y de fases independientes de preparación y recuperación. El prototipo infiere el giro del desplazamiento y usa el evento de ataque como señal de pose. Classic y Hybrid conservan sus rutas.

El cuerpo reutiliza los índices de caras del viewmodel. Usa 13 piezas ahusadas, 104 vértices y hasta 156 triángulos antes de descarte. Los apoyos de extremidades comparten anclajes corporales, con fase de paso derivada de distancia recorrida, amortiguación al detenerse y una reducción estilizada de altura al morir. Se conserva la ventana de desaparición del actor. La reacción de ataque y el acento de daño consumen los temporizadores existentes.

El rasterizador de mundo necesita oclusión contra las columnas de pared y profundidad por muestra. Usa un búfer bidimensional local al rectángulo proyectado y conserva su asignación. El modo muy cercano vuelve al sprite. El orden entre actores sigue siendo por profundidad del centro como en la ruta histórica. Los volúmenes funcionales y el protocolo Brainfuck permanecen intactos. La coincidencia de la piel con todas las poses y el solapamiento entre actores siguen pendientes de evaluación.

## AW-BUG-001

Una prueba reproduce el corte anterior. Tres muestras de sprint 0,64, 0,65 y 0,66 activaban visible, oculto y oculto. El radio de consulta también puede cambiar a saltos por su representación entera. La mira ahora interpola su radio de presentación por tiempo transcurrido y funde el tramo final de sprint. Se conserva la dispersión y la cuantización de píxel. La prueba de regresión verifica la curva alrededor del umbral y la recuperación equivalente a dos cadencias. La reproducción cubre el mecanismo identificado. El informe del fundador requiere confirmación física con el siguiente candidato.

## Alcance de la validación

Se valida el volumen, la altura, la oclusión y la transición básica de movimiento. El replay de Gunplay compara salida, cinta, puntero y consultas a 30/60/120, con el prototipo activado en la variante de 120. Se conservan los replays de Nightfall. El resto de enemigos permanece en sprites y el coste de varias mallas simultáneas sigue pendiente.

Para las capturas, el banco Native acepta `BFENGINE_BENCH_HOSTILITY=1`. La galería local usa el mismo Gunplay Lab y replay por pareja. Los pases locales miden headless. La referencia de 5,925 ms y 61,11 MB de Gunplay II se obtuvo con SDL dummy en Windows y se mantiene separada.

El siguiente paso es revisar físicamente legibilidad, contacto de pies y siluetas con hitboxes activadas. AW-044 queda pendiente de referencias artísticas. GENESIS-REPLAY-01 permanece abierta.

## Resultado de Fase I

Pasaron 65 pruebas Rust de biblioteca y 66 del banco headless con fixtures, con casos compartidos. La comprobación de tipos del frontend SDL pasó con el manifiesto local. El artefacto experimental conserva SHA-256 d28a95da226d19967310ec4efc6a7d0af40def31f28435ec2b5fc586579464ca. No se regeneraron los demás artefactos.

En dos pases cortos por modo a 960 × 540 con la misma secuencia, el P95 de la etapa de actores fue 0,508–0,699 ms con sprites y 0,914–1,057 ms con el prototipo. El P95 total osciló entre 17,703 y 33,279 ms en sprites, y entre 20,716 y 21,114 ms en volumen. La variabilidad y los plazos tardíos impiden sostener el objetivo de 60 FPS para el prototipo con estas mediciones. Registros en build/genesis-hostility-evidence/paired-*.txt.

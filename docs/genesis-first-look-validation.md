# Genesis First Look — Validación técnica

Base de desarrollo c40cdae. Verificados el bundle anterior de 22
referencias, el ZIP de Nightfall y las 102 capturas ya existentes.
El corte First Look añade preparación de distribución y medición. La
lógica y los recursos del arsenal quedan en el checkpoint aceptado.

## Compilación y distribución

Primero se intentó Cargo local en release, con dependencias bloqueadas
y el objetivo x86_64-pc-windows-msvc. La caché permite resolver SDL3.
Rust falla con E0463 porque falta la biblioteca estándar del target
MSVC. vswhere tampoco identifica herramientas C++ MSVC. El ejecutable
de Nightfall se preserva y permanece separado del candidato Genesis.

La rama propuesta es validation/arithmetic-warfare-genesis-first-look.
El workflow preparado valida BFVM y BFSDL, genera los cuatro artefactos
fijados por SHA-256, compila ArithmeticWarfare.exe con SDL3 y CRT
estáticos, inspecciona importaciones, empaqueta, verifica el manifiesto
desde el ZIP extraído y arranca cada entrada con SDL dummy. Incluye
cuatro mediciones de 61 segundos con SDL dummy, sin entrada física.
Ahora mismo el workflow solo existe localmente.

## Método de medición headless

Se repitió el escenario del rifle a 640 x 360 con el rifle seleccionado,
el mismo laboratorio y entrada inicial. Se midieron 2400 fotogramas sin
pausas, dos ticks por fotograma. Los CSV alinean el coste por fotograma:
simulación, llamadas espaciales (incluidas en simulación), snapshot,
DDA, dibujo de actores y viewmodel (incluidos en raster), raster y total.
Se registra en qué fotogramas crece la capacidad de los búferes
reutilizados del renderizador. Esto no equivale a rastrear el asignador
del proceso o la planificación de Windows.

El máximo original de 25,241 ms fue un agregado sin traza alineada.
La composición del arma, cuyo máximo original fue 3,121 ms, no explica
por sí sola ese fotograma. La repetición obtuvo 0/2400 fotogramas por
encima de 16,67 ms y 4/2400 por encima de 8,33 ms. El fotograma 287
duró 13,177 ms, de los cuales 13,018 ms corresponden a raster medido.
No creció ningún búfer observado en ese fotograma. En toda la repetición
solo hubo crecimiento en el primer fotograma. No se puede separar el
trabajo efectivo de raster del tiempo que el hilo no obtuvo CPU.
La simulación, el coste de las consultas espaciales y la carga de
recursos antes del bucle se registran aparte.

## Reproducibilidad

El banco conserva las trazas en disco después de la prueba. Los perfiles
con cadencia ejecutan la simulación a 60 Hz. El modo de 120 FPS renderiza
dos veces por tick. El benchmark sostenido usa el mismo laboratorio
BFN v3 de 550 ms y los mismos eventos a nivel de tick en cada perfil.
El guion de entrada recoge la escopeta y munición inicial antes de
medir, luego combina movimiento, enemigos activos, sprint, slide,
disparo, recarga y cambio de armas durante la sesión.

Variables del banco:

- BFENGINE_BENCH_PACED activa el reloj del banco.
- BFENGINE_BENCH_SCRIPTED inyecta las acciones a intervalos de simulación.
- BFENGINE_BENCH_120 selecciona 120 presentaciones planificadas por segundo.
- BFENGINE_BENCH_TRACE indica el CSV de salida.
- Los plazos tardíos miden inicios de fotograma con retraso de al menos
  un periodo. El banco procesa todos los ticks y frames programados.

## Elecci?n de la campa?a y regresi?n

El intento de ejecutar los replays Nightfall sobre una campa?a con salto
BFN v3 de 550 ms termin? sin alcanzar el final esperado. Se mantiene la
campa?a Nightfall cuyo hash coincide y cuyos replays pasan. El paquete
First Look re?ne esa campa?a y tres laboratorios BFN v3. No se retoca
el balance para recuperar una ruta anterior. El artefacto de la campa?a
experimental queda fuera de la distribuci?n.

## Resultados

Python: 6 pruebas focalizadas aprobadas. BFSDL: 41 pruebas Rust de
biblioteca y 41 del banco sin SDL aprobadas, incluidas las trayectorias
BFN v3, el techo bajo, los umbrales de daño, las animaciones y los
replays históricos. El archivo de ejemplo produce el mismo paquete de
postura para C y Ctrl. BFVM Cargo GNU queda bloqueado por dlltool.exe;
el banco sí ejecutó BFVM, el compilador y las consultas en las partidas
grabadas. Los ocho hashes históricos y los dos de Nightfall coinciden.

| Perfil | Duración s | FPS banco | P50 ms | P95 ms | P99 ms | Máx ms | Inicios tardíos | Frames sobre presupuesto |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 320 x 200 / 60 | 60,019 | 60,01 | 1,105 | 1,805 | 2,273 | 34,821 | 10 | 2 |
| 640 x 360 / 60 | 60,021 | 60,01 | 3,076 | 4,706 | 5,170 | 35,269 | 5 | 2 |
| 960 x 540 / 60 | 60,027 | 60,01 | 4,211 | 6,967 | 8,017 | 41,141 | 6 | 3 |
| 320 x 200 / 120 | 60,010 | 120,01 | 1,180 | 1,590 | 1,803 | 33,255 | 11 | 3 |

P95 del viewmodel por perfil: 0,085 / 0,107 / 0,100 / 0,080 ms.
P95 de dibujo de actores: 0,037 / 0,081 / 0,107 / 0,030 ms.
P95 de consultas espaciales: 0,017 / 0,014 / 0,011 / 0,014 ms.
P95 del retraso de inicio: 0,775 / 0,769 / 0,739 / 0,777 ms.
La VM retuvo 36.902.304 bytes. El primer frame amplió los buffers
observados en cada sesión, y los frames máximos no los ampliaron.
Cero descartes en el banco por construcción. Transferencia de texturas,
presentación, descartes reales de SDL y latencia física quedan
pendientes de los entornos correspondientes.

Las trazas y los cuatro SHA-256 de los artefactos de distribución están
en build/genesis-first-look. Recomendación inicial para el fundador:
320 x 200 y 60 FPS, laboratorio de 550 ms.

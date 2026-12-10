# BFEngine v0.4.1 — Validación del runtime nativo

## Resultado y alcance

El barrido de 256 vistas y las partidas completas de victoria y derrota coincidieron **byte por byte en la salida, la cinta completa y el puntero final** en Python optimizado y BFVM. La prueba local usó la **biblioteca Rust en modo release mediante el arnés de Cargo**. La CLI queda pendiente en runners autorizados.

Se preservaron las dos VM Python. En la [comparación anterior de 59 casos](bfvm.md#complete-three-way-equivalence), ambas VM de Python y la biblioteca Rust coincidieron en las dos rutas completas y en el oráculo de 256 rayos. El barrido nuevo mide **256 fotogramas completos del artefacto distribuido**. El oráculo previo medía un rayo por orientación. Python convencional no se cronometró en este nuevo barrido completo.

## Protocolo reproducible

Windows 11, build 26300, AMD64, Intel Core i5-1135G7 con 8 CPU lógicas, Python 3.15.2 y Rust 1.100.1. Todos los casos usan la misma máquina, una cinta de 30.000 celdas y el mismo `doom.bf`, con SHA-256 `4799ad278d8c89819f6cd77ffeabab8eb9659f13deb6a2bd7b2d4a7d9d4a664a`. Para cada carga, ambas implementaciones consumen idénticos bytes de entrada. Las referencias se ejecutan secuencialmente. La salida se recoge en memoria y los intervalos terminan en la línea de controles del juego. Se excluyen captura de eventos y repintado de terminal.

El barrido usa el tramo del nivel introductorio anterior a la primera recarga, que elimina sus enemigos, y después envía 255 giros finos a la derecha y la orden de salida. El arnés comprueba que la salida contiene las orientaciones 0 a 255 en orden. Excluye los fotogramas anteriores al giro inicial, conserva el fotograma ya preparado en el ángulo 0 y guarda la duración de cada ángulo. La victoria y la derrota usan las [rutas registradas](../bfdoom/routes.py). El arnés comprueba el resultado de cada partida y sus 75 y 60 fotogramas respectivos.

```console
python tools/bfvm_compare.py --library --render-benchmark --report render-validation.json
```

El [JSON de esta ejecución](bfvm-render-validation.json) contiene tiempos en nanosegundos en orden de ángulo, conteos de fotogramas y hashes de fuente, entrada, salida y estado final. El hash de estado incluye el puntero en los primeros ocho bytes y la cinta completa después. El P95 usa rango más próximo. Cada fila corresponde a una ejecución.

## Resultados locales

| Carga | Fotogramas | Python optimizado mediana / P95 / máximo | BFVM release mediana / P95 / máximo | Aceleración de mediana |
| --- | ---: | ---: | ---: | ---: |
| Barrido de 256 vistas | 256 | 154,072 / 239,118 / 332,983 ms | 4,157 / 5,154 / 6,847 ms | 37,1× |
| Victoria completa | 75 | 217,387 / 275,947 / 308,383 ms | 4,232 / 4,921 / 5,401 ms | 51,4× |
| Derrota completa | 60 | 237,683 / 283,376 / 320,136 ms | 4,219 / 5,095 / 5,815 ms | 56,3× |

La memoria retenida por el programa compilado y la cinta fue **56.831.713 bytes** en Python optimizado y **28.287.248 bytes** en Rust. BFVM visitó hasta **1.330 celdas**. Esta medición de almacenamiento retenido excluye el pico RSS, la terminal y las futuras colas de entrada y presentación. Los FPS obtenidos al invertir estos tiempos representan capacidad de cálculo con E/S en memoria.

## CLI nativa y runners

El [workflow](../.github/workflows/ci.yml) compila y comprueba la CLI release en matrices separadas de Windows y Linux. Ejecuta diferenciales cortos con ambas VM Python, el barrido de vistas y las dos rutas completas. Conserva los JSON por sistema. En ejecución manual incluye las dos campañas con Python convencional. La entrada opcional `conventional_views` añade el barrido de 256 fotogramas con esa VM.

La matriz remota **no se ejecutó**. Esta revisión está en una rama local que el runner remoto no tiene. No hay disponible aquí otro runner autorizado con acceso a ella. El [diagnóstico de Windows](bfvm-windows-security.md) documenta los rechazos locales de lanzamiento directo por Smart App Control. Las mediciones del arnés de biblioteca quedan separadas de la validación release de CLI. No se modificaron políticas ni se publicó la rama.

En un runner autorizado donde ya esté disponible esta revisión, la prueba directa equivalente es:

```console
cargo build --manifest-path bfvm/Cargo.toml --release --locked
python tools/bfvm_compare.py --native bfvm/target/release/bfvm --render-benchmark --report cli-render.json
python tools/bfvm_compare.py --native bfvm/target/release/bfvm --full --report cli-full.json
```

En Windows, usar `bfvm.exe` en las dos rutas del ejecutable. Para incluir el barrido convencional, añadir `--include-plain --only render-256` a la invocación de render y usar otro archivo de informe.

## Presupuesto de resolución y recomendación

A 30 FPS hay **33,33 ms** por presentación. El peor P95 de los tres bancos en memoria es **5,15 ms** y el máximo observado es **6,85 ms**. Quedan unos **28,18 ms** tras ese P95 para simulación, entrada, salida y variabilidad. Como presupuesto inicial, reservar **5 ms** para dos pasos de simulación, **5 ms** para entrada, transporte y terminal y **3,33 ms** de margen. Esto deja **20 ms** para render.

| Resolución | P95 estimado | Máximo estimado |
| --- | ---: | ---: |
| 17 × 11, medido | 5,15 ms | 6,85 ms |
| 25 × 11 | 7,58 ms | 10,07 ms |
| 33 × 11 | 10,01 ms | 13,29 ms |

Es una extrapolación lineal que multiplica el tiempo **completo** por el número de columnas relativo a 17. Conserva altura y supone un coste similar por rayo. El ancho cambia qué geometría atraviesan los rayos, y pueden cambiar las asignaciones, la presión sobre caché y el coste de terminal. Solo se midió 17 × 11. El tiempo de la terminal y el coste del nuevo paso de simulación siguen abiertos.

**Recomendación.** Iniciar v0.5.0 con simulación fija a 60 Hz y presentación a 30 FPS, manteniendo 17 × 11. Cerrar la prueba de CLI y medir la canalización completa con terminal y replay. Después ensayar 25 × 11 y considerar 33 × 11 si las colas y el máximo lo permiten. A 60 FPS, con 2,5 ms de simulación, 5 ms de entrada y salida y 3,33 ms de margen, quedarían **5,84 ms** para render. El máximo actual ya supera ese presupuesto, por lo que 60 FPS queda como objetivo de evaluación.

El [diseño de v0.5.0](bfengine-v0.5-design.md) define el protocolo, el orden de pasos, los temporizadores y el criterio para separar simulación y presentación.

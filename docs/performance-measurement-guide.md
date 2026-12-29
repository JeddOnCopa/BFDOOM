# MS-05 · Guía de medición

Use el mismo equipo y configuración efectiva para cada comparación. Mantenga la misma versión del controlador, resolución, objetivo de FPS, escenario e input. Registre perfil gráfico, frecuencia de pantalla, commit y modo de energía si están disponibles. Guarde el volcado con `--dump-effective-config` en cada perfil.

```powershell
& .\ArithmeticWarfare.exe --compiler-combat-lab --resolution 1280x720 --fps 60 --dump-effective-config
& .\ArithmeticWarfare.exe --compiler-combat-lab --resolution 1280x720 --fps 60 --gpu-timing --seconds 60
```

El empaquetado prepara `Play-Performance-540p-60FPS.bat`, `Play-Performance-720p-60FPS.bat`, `Play-Performance-720p-120FPS.bat` y tres lanzadores de observación `Benchmark-*.bat`. Los lanzadores acotan la sesión a 60 segundos y guardan el log. Para medir combate durante toda la ventana se requiere repetir un guion de inputs y reiniciar los finales. Un periodo en resultados no representa carga activa. Para comparaciones manuales separe las sesiones y anote inicio, calentamiento, actividad, pausa, resultado y cierre. Los resúmenes actuales acumulan desde que arranca el bucle, incluyendo finales y pausas.

`gpu_submit_interval_wall` mide el intervalo entre retornos de envío. `gpu_fence_observed_cpu_wall` mide desde ese retorno hasta el primer sondeo que constata la señal, excluida la espera final. Ninguno mide el escaneo de pantalla ni la ejecución exclusiva de GPU. El contador de frames significa envíos exitosos. La suma de omisiones por vencimiento acumulado, fence ocupado e imagen ausente explica `missed`. El muestreo opcional limita cada ventana estadística a 4096 observaciones y conserva el máximo histórico de la sesión.

Priorice 1280 × 720 a 60 FPS. Compare después 960 × 540 y 30 o 120 FPS con el mismo escenario. Repita A/B/A y compare contra la variación entre A. Registre RSS con una herramienta del sistema. Medir latencia física requiere observar simultáneamente input y pantalla. El diagnóstico no cambia sensibilidad, suavizado ni la frecuencia fija de simulación.

La sonda Rust `tools/ms05_endurance_probe.rs` ejecuta el núcleo sin SDL. Las duraciones son virtuales. `tools/ms05_actor_probe.rs` mide el estudio visual sin transferencias ni presentación.

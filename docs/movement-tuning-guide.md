# Ajuste de movimiento

Abre `config/movement.toml` junto al ejecutable desde VS Code con **Archivo → Abrir archivo**. Edita los números, guarda con Ctrl+S y vuelve a iniciar el perfil nativo. También puedes copiar el archivo y pasarle una ruta explícita al juego.

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --resolution 960x540 --fps 60 --movement-config .\config\movement.toml
```

Sin ese argumento se busca `config/movement.toml` junto al ejecutable. Si falta se anuncian los valores integrados. Una ruta explícita inexistente o un archivo inválido detienen el inicio con un diagnóstico. Prueba los valores originales con `--movement-config .\config\movement.default.toml` o conserva tu edición como copia y restaura `movement.toml` desde el archivo de referencia. El programa no escribe estos archivos. Los hashes del ZIP original incluyen el TOML editable y cambiarán al ajustarlo.

| Parámetro | Inicial | Rango y efecto |
|---|---:|---|
| walk_speed | 0.50 | 0.05–8 cuadros/s. Prueba 0.60 en un tramo recto |
| sprint_speed | 1.00 | 0.05–8 cuadros/s, superior a walk_speed. Prueba 1.10 |
| crouch_speed | 0.25 | 0.05–8 cuadros/s, hasta walk_speed |
| slide_initial_speed | 1.75 | 0.05–8 cuadros/s, superior a sprint_speed. Prueba 1.90 |
| slide_target_distance | 2.00 | 0.05–8 cuadros. Prueba 1.80 |
| slide_minimum_sprint_seconds | 1.00 | 1/60–60 s, hasta la autonomía máxima, redondeado hacia arriba |
| speed_curve | [1.0, 0.885714, 0.742857, 0.60] | Cuatro fases iguales. Empieza en 1.0 y desciende hasta un mínimo de 0.05. Prueba [1.0, 0.90, 0.75, 0.65] |
| maximum_sprint_seconds | 6.00 | 1/60–60 s. Prueba 5.0 |
| slide_recovery_seconds | 3.00 | 1/60–60 s. Prueba 2.0 |
| natural_recovery_seconds | 8.00 | 1/60–60 s. Prueba 10.0 |
| recovery_delay_seconds | 1.00 | 0–60 s después del esfuerzo |

Mantén `schema_version = 1` y las tres tablas originales. Usa números decimales con punto y la curva en una sola línea. Los tiempos restantes se redondean al tick más cercano. La distancia y la curva deben producir un slide de 4 a 255 ticks. El diagnóstico identifica la ruta y el parámetro que debes revisar. Al comparar dos sesiones, guarda la línea de configuración efectiva de cada una.

En el laboratorio, usa WASD, Shift para sprint, C o Ctrl para agacharte o deslizarte y Espacio para saltar. Mide tramos rectos sin ADS y repite cada recorrido desde el mismo punto. Prueba una pulsación de C a los 59 y 60 ticks de sprint, después de agotar los seis segundos y contra una pared. Al agotarte, suelta Shift antes de solicitar otro sprint. La recuperación por slide requiere completarlo. Mantén Shift y pulsa C de nuevo tras un segundo efectivo de sprint para encadenar maniobras. Guarda un perfil aprobado con otro nombre y conserva el predeterminado para comparaciones.

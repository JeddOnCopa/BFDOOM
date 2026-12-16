# AW-BUG-007 — Precisión del ratón

**Estado:** corrección local. La incidencia permanece abierta hasta la aceptación física.

## Diagnóstico y corrección

Los dos perfiles usan SDL3 relativo, Controls y las mismas sensibilidades predeterminadas horizontales y verticales, 1,0 y 0,12. ADS aplica el factor 1 − 0,35 × ADS visual, sin filtro del movimiento. El perfil Rust ya presentaba el giro entero pendiente antes del tick. La fracción se conservaba en Controls, pero cámara y consulta de impacto solo recibían pasos enteros. Eso reproduce tramos sin movimiento visible seguidos de saltos. El paso nominal de yaw es 360°/256 = 1,40625°, y pitch avanza en unidades discretas de proyección. El límite existe también en el perfil histórico, por lo que no explica por sí solo la diferencia de sensación percibida.

El perfil Rust comparte el residuo con el render y con la consulta de impacto del siguiente tick. La cámara usa el giro pendiente en el siguiente fotograma disponible. La simulación conserva 60 Hz y el giro funcional de locomoción conserva los pasos enteros históricos. Los rayos interpolan el arco entre vectores ya establecidos, con proyección vertical continua y límites de pitch de 0 a 16. El centro de la mira y el eje de impacto comparten dirección antes de dispersión y redondeo espacial. En el extremo vertical solo se descarta la fracción que apunta fuera del límite. Pause limpia entradas y residuos. Las entradas enteras conservan la consulta histórica exacta. El protocolo Brainfuck y su ruta histórica conservan su comportamiento.

## Evidencia

Las pruebas reproducen giros de 90°, 180° y 360° con incrementos lentos y rápidos, conservan los pasos emitidos y comprueban la continuidad en el giro circular, la reversión, los límites verticales y la limpieza al pausar. Los calendarios de 30, 60 y 120 FPS simulan la lectura de cámara sin modificar la entrada de simulación. Una prueba verifica que un objetivo fuera del eje entero recibe impacto cuando el eje fraccionario de cámara lo cubre. Los replays y pruebas de Phase V se reejecutaron.

La latencia física, sensibilidad percibida durante ADS, seguimiento manual y captura del cursor quedan por validar en Windows. No se repitió el benchmark SDL dummy de First Native Contact. Sus 6,260 ms P95, 7,284 ms P99 y 21,01 MB de RSS pertenecen al candidato anterior. El enlazado GNU sigue limitado por dlltool.exe. Cargo check offline comprueba los tipos del frontend. La campaña y el jefe quedan fuera de esta intervención.

## Validación Windows posterior

Usar el workflow autorizado de First Native Contact cuando exista autorización independiente. Ejecutar esta CLI desde el ZIP extraído y comparar el mismo recorrido, resolución y sensibilidad con el perfil histórico. Probar 30, 60 y 120 FPS, movimientos lentos y rápidos, ADS, disparo al seguir un objetivo y pausa con recuperación del cursor.

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --resolution 960x540 --fps 60
```

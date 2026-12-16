# Configuration First

Se usa Precision Update `c74f3c3face090e7a8566c0c8bf48e1e348d677b` como oráculo. El núcleo nativo conserva su paso de 60 Hz. Se recuperaron la resolución de rutas, validación, perfiles, diagnóstico y empaquetado TOML de Movement Evolution. La carga se realiza antes del bucle SDL. Los valores configurados se pasan a cada sesión nativa nueva.

## Auditoría de Precision Update

| Ruta en `native_player.rs` | Valor original y unidades | Comportamiento y editabilidad |
|---|---|---|
| `step`, intención | 64 unidades enteras por eje antes de sumar el resto | Seno y coseno por yaw de 8 bits más offsets de 32 o 64. La diagonal se aproxima mediante componentes redondeados. Estructural |
| `step`, avance base | Divisor 64 y paso de 16/256 de cuadro | 3,75 cuadros/s cardinales. Expuesto como porcentaje de caminata erguida sin ADS |
| `step`, sprint | Divisor 43 | 5,5814 cuadros/s cardinales teóricos. Expuesto. Requiere avance, suelo y ausencia de marcha atrás, crouch y guardia |
| `step`, crouch | Intención dividida entre 2 | 1,875 cuadros/s cardinales sin ADS. Expuesto. ADS resta primero un tercio entero de la intención |
| `step`, slide | 13 ticks, divisor 36 para los primeros 6 y 54 para los últimos 7 | 0,2167 s. Fases nominales de 6,6667 y 4,4444 cuadros/s. Expuestos duración total y divisores. El umbral de siete ticks permanece interno |
| `step`, inicio y fin de slide | Crouch tras un tick en sprint y en suelo. Cuenta regresiva o fase aérea | Depende de la entrada direccional. Un obstáculo puede detener el avance sin terminar la cuenta regresiva. Estructural |
| `step`, impulso horizontal | Cambio de divisor inmediato y resto con suma circular de 8 bits | Sin aceleración o frenado continuos. El resto se borra en transiciones de sprint o en ejes bloqueados. Barrido por ejes y retroceso del eje si queda bloqueado. Estructural |
| `vertical`, salto | Parábola discreta de 27, 33 o 39 ticks, pico de 160/256 de cuadro | Gunplay Lab elige 33 ticks, 550 ms y altura de 0,625 cuadros. Impulso y gravedad no son constantes independientes. El primer paso de 33 ticks alcanza 19/256 de cuadro. Se conserva la fórmula y el límite por techo |
| `vertical`, ojo y cuerpo | Ojo 192/256 erguido y 112/256 agachado sobre el piso del jugador. Cuerpo 256 o 144 subunidades | Integrado con altura y techo. Interpolación de cámara en `native_presentation.rs`; bob avanza por tick con movimiento. Internos para preservar transiciones y alineación |
| `step`, Sprint-to-Fire | Base 9 ticks para pistola/cuchillo, 17 escopeta y 13 fusil | Carga base + 1 durante sprint, y slide usa base + 2 antes del decremento. ADS y disparo dependen de la recuperación. Regla interna |

Al 100 %, la caminata usa la misma suma circular, cociente, resto y pasos que el oráculo. Solo el perfil explícitamente modificado usa un resto en centésimas de intención para que 110 % sea exactamente 10 % más en el ensayo cardinal de diez segundos. Se conserva la cuadrícula de 1/16 de cuadro y el barrido original. El resto específico de caminata personalizada se limpia al cambiar de modo o bloquear el eje.

La prueba diferencial compila el oráculo original y el candidato, y compara las trazas de posición, orientación, postura, velocidad, ojo, consulta de disparo, salud, munición, actores y eventos. Incluye un recorrido en Gunplay Lab a 30, 60 y 120 lecturas de presentación por segundo. En el banco de piso libre, los 13 ticks del slide recorren 288 subunidades tras el tick de sprint, equivalentes a 1,125 cuadros. La inercia, el salto y el combate conservan las reglas de Precision Update.

[Guía de ajuste](movement-tuning-guide.md)

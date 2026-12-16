# Ajuste de movilidad de Precision Update

Abre con VS Code `config/movement.toml` en la carpeta del ejecutable. Edita un valor, guarda con Ctrl+S y reinicia el laboratorio. La configuración se carga una vez al iniciar y se mantiene al reiniciar la partida desde el menú. El archivo usa el esquema 1, las tablas indicadas y enteros decimales. El perfil es exclusivo de `--native-core-preview`.

| Parámetro | Original | Rango | Efecto y ejemplo |
|---|---:|---:|---|
| `player.movement.walk_speed_percent` | 100 % | 50–150 | Solo caminata erguida sin ADS. `110` da 4,125 cuadros/s en línea recta frente a 3,75 |
| `player.sprint.divisor` | 43 | 16–64 | Divisor de intención por eje. `40` aumenta la velocidad recta teórica a 6 cuadros/s |
| `player.crouch.intent_divisor` | 2 | 1–8 | Divide la intención por eje después de ADS. Con `4`, el avance recto sin ADS pasa a 0,9375 cuadros/s |
| `player.slide.duration_ticks` | 13 ticks | 8–60 | Afecta la duración de la fase rápida. Se conservan los siete ticks finales lentos. `15` añade dos ticks rápidos |
| `player.slide.fast_divisor` | 36 | 16–64 | Un divisor menor aumenta la velocidad inicial. `40` reduce la velocidad inicial |
| `player.slide.slow_divisor` | 54 | 16–64 | Controla los últimos siete ticks. Debe ser igual o mayor que `fast_divisor` |

Los divisores pequeños aceleran el estado correspondiente. El slide requiere sprint en el tick anterior y C o Ctrl con contacto con el suelo. Mantén una dirección para que produzca desplazamiento. Distancia y velocidad medidas dependen de dirección, restos por eje y colisiones. Los ejemplos son ajustes de prueba.

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --resolution 960x540 --fps 60
& .\ArithmeticWarfare.exe --native-core-preview --movement-config .\config\movement.default.toml
& .\ArithmeticWarfare.exe --native-core-preview --movement-config .\config\mi-perfil.toml
```

La segunda orden prueba el perfil original y conserva tu edición. Para volver a los valores originales como perfil normal, copia primero tu archivo personalizado como respaldo y copia `movement.default.toml` sobre `movement.toml`. Si el TOML normal falta, el ejecutable informa que usa el perfil integrado. Una ruta explícita inexistente o un TOML inválido detienen el arranque con un diagnóstico. Conserva la línea de diagnóstico de configuración junto a las grabaciones que quieras comparar.

Haz cada prueba desde el mismo punto, con la misma dirección y la misma secuencia de teclas. Cambia un valor por vez. El manifiesto SHA-256 certifica la distribución original. Es normal que el hash de `movement.toml` cambie al editarlo.

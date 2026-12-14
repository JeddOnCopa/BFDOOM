# Arithmetic Warfare — Combat Intelligence & Feedback

Extrae la distribución a una sola carpeta. El menú se abre ejecutando `ArithmeticWarfare.exe` sin argumentos. Desde PowerShell, en la carpeta extraída:

```powershell
& .\ArithmeticWarfare.exe --native --gunplay-preview --hostility-preview --combat-intelligence-preview --resolution 960x540 --fps 60 .\gunplay-lab-550.bf
```

El perfil experimental del centinela, los indicadores y la animación reforzada requieren `--combat-intelligence-preview`. Puedes omitirlo para volver a la configuración Hostility aceptada. `--reduced-effects` reduce la intensidad y el ancho de los bordes de daño. `--mono` utiliza indicadores acromáticos. El sprite de proximidad se conserva a partir del umbral de 0,35 casillas de profundidad.

WASD mueve, el ratón apunta, Shift activa sprint, C controla crouch y slide, Espacio salta, clic izquierdo o F dispara, R recarga y O interactúa. El clic derecho activa ADS con armas de fuego y guardia con cuchillo.

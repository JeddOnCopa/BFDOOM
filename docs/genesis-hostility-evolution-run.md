# Arithmetic Warfare — Hostility Evolution Preview

Extrae todo el ZIP. Ejecuta `ArithmeticWarfare.exe` para abrir el menú con los escenarios históricos. Los enemigos volumétricos experimentales se activan mediante la CLI de Native.

```powershell
& .\ArithmeticWarfare.exe --native --hostility-preview --resolution 960x540 --fps 60 .\kinetic-spatial-continuous-campaign.bf
& .\ArithmeticWarfare.exe --native --hostility-preview --gunplay-preview --resolution 960x540 --fps 60 .\gunplay-lab-550.bf
```

Omite `--hostility-preview` para comparar los sprites históricos. Añade `--layered-viewmodel` para cambiar únicamente el arma de primera persona. F8 muestra los volúmenes de impacto donde BFS está activo. El perfil experimental de combate pertenece a Gunplay Lab y la campaña conserva sus reglas históricas.

WASD mueve, el ratón apunta, Shift activa sprint, C controla crouch y slide, Espacio salta, clic izquierdo o F dispara, R recarga y O interactúa. Las armas disponibles dependen del escenario.

## Prueba física

En Gunplay Lab, conserva el ejecutable y el resto de los archivos en la carpeta extraída. Compara las mallas con los sprites usando la misma resolución y escenario. Observa a varios enemigos desde ángulos distintos, especialmente junto a paredes y puertas. Por debajo de 0,35 casillas de profundidad se conserva el sprite. Prueba clic derecho para ADS con un arma de fuego y para guardia con el cuchillo. Comprueba la mira de escopeta al iniciar y terminar sprint, y al deslizarte con C. Registra resolución, FPS seleccionados y pasos de reproducción si detectas un salto visual, una pérdida de oclusión o un cambio abrupto de la mira.

GENESIS-REPLAY-01 y AW-044 siguen abiertas. Las mediciones SDL dummy y las capturas del framebuffer en CI corresponden a validación automatizada.

# Arithmetic Warfare — Genesis First Look

Abra PowerShell en la carpeta extraída del ZIP.

    & .\ArithmeticWarfare.exe --native --resolution 320x200 --fps 60 .\genesis-lab-550.bf
    & .\ArithmeticWarfare.exe --native --resolution 320x200 --fps 60 .\kinetic-spatial-continuous-campaign.bf

La campa?a incluida conserva las reglas y las armas de la distribuci?n
Nightfall validada. El laboratorio contiene los modelos Genesis.
El perfil de 550 ms es provisional. En el laboratorio, sustituya el archivo
por genesis-lab-450.bf o genesis-lab-650.bf para comparar el salto.
Use --extended-knife para probar 1,0 casilla en lugar de 0,75.
Use --resolution 640x360 para el perfil equilibrado, --resolution 960x540
para el perfil experimental o --fps 120 para la frecuencia experimental.
Puede reducir efectos con --reduced-effects o la vibración con
--weapon-vibration 0. F6/F7 ajustan el campo visual.

## Controles

WASD mueve al jugador y el ratón orienta la cámara. Q/E giran sin ratón.
Shift izquierdo activa sprint. C agacha o inicia un slide durante sprint.
Ctrl izquierdo es alternativo. Espacio salta. Clic izquierdo o F dispara.
En los perfiles espaciales, clic derecho apunta con armas de fuego o
activa guardia con el cuchillo. Alt izquierdo conserva ADS alternativo.
El ejecutable hist?rico de Nightfall conserva su control original. R recarga y O interactúa.
1 selecciona pistola, 2 escopeta tras recogerla, 3 cuchillo y 4 rifle
automático en el laboratorio. Esc pausa. F8 muestra hitboxes, M alterna
minimapa, F11 alterna pantalla completa y X sale.

Para probar otros controles, copie bindings.example.txt y añada
--bindings .\mis-controles.txt a la línea de inicio. El archivo permite
ajustar una o dos entradas por acción. Los modos hold y toggle controlan
acciones continuas y edge activa acciones puntuales.

## Aceptación física y artística

1. Compare los tres saltos en 320 x 200 a 60 FPS. Evalúe subida, caída y
   aterrizaje en reposo, al avanzar y al encadenar sprint, C y slide.
2. Pruebe el bloqueo Sprint-to-Fire, ADS y el recoil con las cuatro armas
   del laboratorio. Observe las manos, el estado de guardia y la
   sincronización de cada recarga con la munición del HUD.
3. Compare ambos alcances de cuchillo y los alcances de armas de fuego.
   Use F8 para inspeccionar impactos cercanos y oclusión por paredes.
4. Observe enemigos en movimiento, ataque y reacción al daño.
5. Repita en 640 x 360. Registre caídas perceptibles, entrada y parpadeo.
   Pruebe 960 x 540 y 120 FPS después del perfil recomendado.

La validación SDL dummy no mide latencia física ni estabilidad en pantalla.
El ZIP de distribución no requiere herramientas de desarrollo para jugar.

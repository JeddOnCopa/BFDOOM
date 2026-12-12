# Genesis P0: física precisa y alcances experimentales

El candidato recomendado para la próxima prueba física es 550 ms. Las
opciones de 450 y 650 ms siguen disponibles.

    python -m bfdoom.build --map kinetic-evolution --scenario kinetic-lab --spatial-preview --jump-ms 550

BFN v3 añade, tras las direcciones de los actores, dos direcciones de
palabras little-endian. Una publica altura sin signo y la otra velocidad
vertical con signo. Ambas usan 256 unidades por casilla. La velocidad
representa el desplazamiento de un tick. El laboratorio con rifle añade
después sus dos direcciones de munición. BFN v1 y v2 conservan su formato.

Brainfuck selecciona los valores de la parábola en cada tick. El pico
de 160 unidades conserva 0,625 casillas. La cámara precisa y la consulta
de impacto usan el mismo origen vertical. Conservamos la geometría 2,5D,
la huella horizontal y el techo fijo. El perfil limita la trayectoria con
la altura de pie y la cámara v3 aplica la postura directamente para
coincidir con el origen de impacto. Quedan pendientes los techos por
mapa y una evaluación de la transición visual al agacharse. Se capturaron
fotogramas de ascenso, ápice y descenso hasta el aterrizaje con el motor
CPU, en build/genesis-550-tick*.png.

## Parámetros provisionales de combate

| Arma | Alcance máximo (casillas) | Daño |
| --- | ---: | --- |
| Pistola | 12 | 1 dentro del alcance |
| Escopeta | 7 | 3 hasta 3 casillas, 2 hasta 5 y 1 a continuación |
| Rifle de laboratorio | 20 | 1 dentro del alcance |
| Cuchillo | 0,75 o 1,0 | 2 dentro del alcance |

Los perfiles BFN v3 usan estos alcances. Use --extended-knife al ejecutar
el juego para probar 1,0 casilla. Los dos umbrales de la escopeta incluyen
el límite inferior de la banda de mayor daño. El alcance máximo es un
extremo abierto de la consulta. El motor compara el primer contacto de la
silueta con la distancia calculada sobre el segmento horizontal. Las
paredes y puertas conservan la oclusión. La respuesta añade la banda al
identificador de objetivo en la escopeta. Brainfuck aplica el daño. Las
armas de un punto conservan el mínimo entero de un punto dentro de su
alcance. Todos los valores requieren aceptación del fundador.

## Pruebas y rendimiento

La regresión Rust verifica los tres tiempos de aterrizaje, el signo y
magnitud de la velocidad publicada, el pico y el origen de cámara. Una
prueba de integración genera la escopeta del juego y verifica daño 3, 2, 1
y 0 contra cuatro blancos. La prueba geométrica distingue los alcances de
cuchillo de 0,75 y 1,0. El banco conserva los replays históricos de
victoria y derrota con dos cadencias.

    python tools/genesis_range_fixtures.py ../
    python -m bfdoom.build --map kinetic-evolution --scenario kinetic-lab --spatial-preview --jump-ms 550 --output ../genesis-v3-jump550.bf

Para el test de los tres saltos se necesitan también los archivos
genesis-v3-jump450.bf y genesis-v3-jump650.bf, generados con sus opciones.

Comparación local de 240 fotogramas a 320 x 200 con entrada idéntica. P95
de procesamiento Nightfall 0,592 ms y Genesis 550 ms 0,621 ms. P95 de
simulación 0,040 y 0,043 ms. Memoria retenida por la VM 36.750.848 y
36.889.392 bytes. Esta medición sin SDL no cubre la presentación física.

## Techos por mapa y perfil de personaje

En el corte actual, --ceiling-subunits permite repetir una altura por
nivel, en orden de campaña, en artefactos experimentales --jump-ms.
Unidad: 1/256 de casilla. El perfil por personaje parametriza duración,
altura máxima, alturas de cuerpo y alturas de ojos de ambas posturas.
El techo pertenece al mapa. El mismo perfil puede reutilizarse en mapas
distintos, con una altura de techo uniforme por nivel.

Brainfuck limita la trayectoria al espacio libre de la postura, inicia
el descenso al tocar el techo durante el ascenso y mantiene la postura
baja al soltar crouch si el cuerpo de pie todavía no cabe. La velocidad
publicada se calcula a partir de la posición autorizada después del
recorte. Se mantienen el suelo y la ocupación horizontal de BFEngine.
Una prueba con techo de 320 unidades combina salto, caída, crouch y
slide y verifica la separación entre cuerpo y techo en cada tick.

    python -m bfdoom.build --map kinetic-evolution --scenario kinetic-lab --spatial-preview --jump-ms 550 --ceiling-subunits 320

Los perfiles de arma comparten una tabla de alcance anterior, alcance
Genesis y umbrales opcionales de daño. La prueba espacial verifica
umbrales exactos, puerta cerrada, pared y pasillo abierto. El daño y
el balance siguen regidos por Brainfuck.

# Referencias y estado del viewmodel

Disponibles en la conversación ocho vistas anatómicas. Se identifican dos dorsales con mano abierta, dos palmares, una lateral semiflexionada y tres oblicuas de mano y antebrazo. La inspección confirma siluetas y relaciones visuales. Los nombres IMG originales y la integridad de sus bytes no se pueden conciliar con las vistas adjuntas.

Para la futura malla se pueden usar la palma como volumen principal, la transición estrecha de la muñeca y la apertura del pulgar separada de los cuatro dedos. Las vistas oblicuas orientan la silueta desde la cámara. Las proporciones serán estilizadas. Estos datos carecen de escala calibrada.

El viewmodel de referencia sigue siendo el activo. La malla anatómica, pesos, rig, anclajes reutilizables y capas cosméticas quedan pendientes. La futura anatomía visual se mantendrá independiente de las hitboxes. Los originales permanecen fuera de la distribución y el tatuaje sigue sujeto a aprobación.

## Checkpoint D

La primera malla usa superficies implícitas combinadas de palma, antebrazo y cinco dedos, extraídas por tetraedros con aristas compartidas. Cada mano tiene 3.212 vértices y 6.420 triángulos. La otra mano reutiliza la geometría por reflexión. El generador comprueba superficie cerrada y conectividad. Las normales proceden del gradiente del campo. El prototipo se dibuja con la ruta de triángulos del viewmodel en un banco aislado.

La revisión visual se basa en las proporciones relativas de las fotos del fundador. El prototipo todavía tiene facetas visibles y un cierre simple al final del antebrazo. El recurso procedural carece de imágenes, tatuajes y metadatos de los originales.

## Checkpoint E

El recurso de rig contiene 18 articulaciones por mano: antebrazo, muñeca, palma y tres eslabones por dedo. Las matrices componen cada transformación local alrededor de su pivote en bind pose con la transformación del padre. Dos influencias por vértice suman exactamente 65.535 antes de normalizar. El skinning lineal transforma la posición, renormaliza la normal y reutiliza un único buffer de salida por instancia.

Las poses abierta, relajada y flexionada son poses de laboratorio. La mezcla usa una curva cúbica con extremos estacionarios y recibe un progreso de 0 a 1. Las capturas de 0, 25, 50, 75 y 100 % muestran una sola superficie indexada durante la transición. Las poses extremas y el contacto con empuñaduras quedan para la fase de anclajes. Aún son visibles algunas facetas de la discretización en puntas y articulaciones.

Ocho originales JPEG de 1200 × 1600, dos WebP y un MP4 están disponibles localmente fuera de BFDOOM. Se decodificaron los JPEG y se verificaron los contenedores restantes. Los archivos se destinarán a referencias artísticas. Este checkpoint conserva todas las animaciones de juego y el renderizador experimental solo se invoca en el banco de anatomía.

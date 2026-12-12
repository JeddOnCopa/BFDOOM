# Genesis P1 — Primer viewmodel

Seleccionamos capas de pixel art indexado creadas en el repositorio. La
alternativa de imágenes raster externas requeriría administrar una fase
de exportación y más artefactos; un modelo 3D añadiría herramientas y otra
ruta de rasterización. Las capas estáticas de esta iteración son originales,
se revisan junto al código y se dibujan sobre el buffer existente sin
asignaciones por fotograma. El módulo admite capas independientes con
anclaje, reflexión, iluminación y transformaciones por pose.

La primera pistola toma como referencia visual la corredera recta y la
empuñadura en contraste de una pistola clásica tipo M1911. El dibujo,
la paleta y las miras son originales. El perfil BFN v3 usa mangas, guantes,
mano de apoyo y mano dominante. Durante sprint o slide se retira la mano
de apoyo. El bob, sway y ADS existentes alimentan la transformación. El
destello y el movimiento de corredera derivan de flash autorizado. El
temporizador de recarga controla un cargador y un cartucho ficticio en
capas separadas. Estos recursos no alteran la munición, el daño o el reloj
de simulación.

Capturas reproducibles de idle, marcha, sprint, ADS, recarga y disparo,
con sus entradas exactas, en build/genesis-pistol-evidence. P95 de
procesamiento en 240 frames con ADS a 320 x 200 y 640 x 360: 0,698 y
1,703 ms. Referencia Nightfall en la misma comparación local: 0,493 y
1,943 ms. Son muestras cortas sin SDL o latencia física. La evaluación
artística, el refinamiento de recarga y la integración de escopeta,
rifle y cuchillo continúan pendientes. Tampoco se ejecutó SDL3/MSVC.

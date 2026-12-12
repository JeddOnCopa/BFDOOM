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

## Arsenal compartido

El módulo de capas se aplica a las cuatro armas de BFN v3. La pistola
conserva su corredera recta; la escopeta usa un guardamanos de madera y
cañón estrecho; el rifle usa guardamanos acanalado, mira elevada y
cargador curvo; el cuchillo tiene acero claro y empuñadura oscura.
Se dibujan recursos originales para el cargador, el cartucho ficticio
de pistola, el cartucho de escopeta y el cargador del rifle.

La mano dominante y la corredera reciben el impulso de disparo junto
con la pose del arma. La mano de apoyo se aparta durante el sprint y
vuelve según la recuperación del juego. Las recargas tienen capas y
ventanas propias a partir del temporizador Brainfuck. El cuchillo usa
el estado de ataque y carece de recarga, ADS o destello. La altura de
ojos y la velocidad vertical ajustan la presentación de crouch, ascenso,
descenso y vuelta a tierra. Se conserva la autoridad de munición y
Sprint-to-Fire.

En BFN v3 se inició la animación enemiga: el temporizador Brainfuck
controla la alternancia de las piernas durante movimiento, el cambio
de hombros durante ataque y la reacción cromática al daño. La posición
y los volúmenes de impacto conservan su modelo existente. Esta primera
pasada requiere evaluación visual de poses y golpes laterales.

Las 102 capturas reales, las entradas binarias y la galería comparativa
están en build/genesis-arsenal-evidence. Se capturaron ambos tamaños y
cuatro momentos de recarga por arma de fuego. El banco midió la
composición en el renderizador y separó el tiempo total del frame.

| Perfil | P95 viewmodel, rango de armas | P95 procesamiento, rango de armas |
| --- | ---: | ---: |
| 320 x 200 | 0,019 a 0,036 ms | 0,660 a 0,817 ms |
| 640 x 360 | 0,027 a 0,082 ms | 1,895 a 2,598 ms |

La VM retuvo 36.902.304 bytes en el laboratorio. Hubo un pico de
25,241 ms en la muestra corta del rifle a 640 x 360. Las muestras
carecen de presentación SDL. Se tomaron antes del pequeño ajuste de
poses enemigas. Siguen pendientes la prueba sostenida, la revisión
artística, SDL3/MSVC, los menús y la persistencia de configuración.

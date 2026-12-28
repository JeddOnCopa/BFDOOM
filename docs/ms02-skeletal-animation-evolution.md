# MS-02 — Skeletal Animation Evolution

Base `927ee35`. Esta intervención conserva los recursos de MS-01 y los sistemas aprobados del jugador. THE COMPILER se muestra exclusivamente en su estudio gráfico.

## Rig y exportación

La escena recupera las mallas y los objetos articulados de MS-01, incluidos los ocho anclajes de mano. El exportador AWS1 convierte sus pivotes y piezas en jerarquías, exporta la bind inversa y asigna un peso rígido unitario a cada esquina de AWE1. Valida el orden y posición cuantizada de todos los vértices contra AWE1. Los comandos de producción usan Blender portátil y Python existente. Las UV AWU1 y el atlas compartido se conservan.

La ruta CPU calcula transformaciones locales interpoladas mediante cuaterniones normalizados, concatena las matrices de padre e hijo y multiplica por la bind inversa. Cada instancia conserva su estado visual. El shader deriva normales y tangentes a partir de posiciones ya animadas. Se eligió la ruta CPU porque el frontend ya envía la malla transformada al buffer compartido. No se implementó un prototipo GPU de skinning ni se modificaron los fences.

Hay nueve clips por familia con tres claves. El ataque y la reacción consumen temporizadores y eventos existentes. La locomoción usa distancia recorrida. Sentinel consume sus estados observables de alerta, persecución y búsqueda. Las familias que no poseen un estado funcional correspondiente conservan su conducta actual. Las fases del jefe son una demostración de sus clips, sin progresión ni reglas de combate.

## AW-ENV-001

| Parámetro | Valor de partida |
|---|---:|
| Suelo GPU | 0 casillas |
| Techo y paredes GPU | 1,23 casillas |
| Límite físico previo de Gunplay Lab | 768/256, 3 casillas |
| Puertas | 0,94 casillas de altura gráfica y funcional |
| Cuerpo de pie / agachado | 256 / 144 unidades |
| Ojo de pie / agachado | 192 / 112 unidades |
| Ápice libre configurado del salto | 160 unidades |

El laboratorio GPU redondea la altura a la unidad funcional de 1/256 de casilla. Las variantes 100, 125, 150 y 175 % producen 315, 394, 472 y 551 unidades respectivamente. El porcentaje predeterminado es 100. La altura se usa en la colisión vertical del jugador, techo, extensión de las paredes, límites de los obstáculos y contactos visuales. Las paredes añaden franjas con densidad UV estable. La cámara y los parámetros de salto permanecen iguales. El techo ahora puede interrumpir el salto en los perfiles más bajos. La apertura y la geometría de las hojas de puerta conservan sus dimensiones y el espacio superior preexistente. El perfil software e histórico conserva su límite previo. Se propone 150 % para la revisión del fundador.

## Validación y límites

- `Play-Material-Animation-Study.bat` muestra las cuatro familias. `Play-Compiler-Visual-Study.bat` aísla el modelo del jefe.
- Los BAT Ceiling seleccionan TOML independientes del mismo ejecutable.
- Los objetivos físicos de fluidez en Intel Iris Xe quedan pendientes.
- La comparación CPU/GPU, la temporización GPU y las fases funcionales del jefe quedan fuera de este bloque.

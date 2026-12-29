# MS-03 · Guía de configuración

Las opciones de esta guía se aplican al candidato GPU Combat Identity. El juego carga la configuración al iniciar. Conserve una copia del TOML antes de probar un cambio. Cierre el proceso, edite una clave dentro de su tabla, vuelva a abrirlo y compare. Para restaurar, copie el perfil original desde Git o retire el parámetro de línea de comandos que selecciona una variante.

La prioridad es argumento explícito, archivo en `config/` junto al ejecutable, perfil embebido. Las rutas relativas explícitas se resuelven desde el directorio de trabajo. Un TOML explícito ausente o un perfil ilegible o inválido detiene el inicio. Un archivo opcional ausente utiliza el perfil embebido. Los perfiles tipados de MS-03 usan `schema_version = 1`. Los archivos gráficos existentes conservan su propio formato y se seleccionan explícitamente. `--reduced-effects` activa la reducción independientemente del valor del perfil gráfico. El volcado no inicia SDL.

```powershell
& .\ArithmeticWarfare.exe --dump-effective-config --enemy-config .\config\enemies.toml
& .\ArithmeticWarfare.exe --combat-identity-preview --environment-config .\config\environment-original.toml
```

## Enemigos · `enemies.toml`

Valores por Sentinel, Stalker y Tank. Una unidad espacial representa 1/256 de casilla. Un tick representa 1/60 s.

| Parámetro | Unidad y rango | Predeterminado | Efecto y ejemplo |
|---|---|---|---|
| `health` | Puntos internos, 1–25 | 2 / 2 / 5 | Resistencia. Pruebe 4 en Sentinel. |
| `damage` | Unidades históricas, 1–5 | 1 / 1 / 2 | Daño por ataque confirmado. Una unidad equivale a un quinto del máximo de salud del jugador. Pruebe 2 en Sentinel. |
| `patrol_step` | Subunidades/tick, 1–24 | 6 / 18 / 18 | Paso hacia el destino de patrulla. Pruebe 8. |
| `attack_range` | Subunidades, 32–1024 | 256 | Alcance máximo con línea de visión. Pruebe 224. |
| `cadence_ticks` | Ticks, 1–600 | 30 | Intervalo de evaluación del ataque. Pruebe 45. |
| `half_width` | Subunidades, 16–96 | 54 | Semiancho del cuerpo y separación física. Pruebe 58. |
| `height` | Subunidades, 48–256 | 200 | Altura del volumen consultado. Pruebe 192. |
| `detection_range` | Subunidades, 128–4096 | 1280 | Solo Sentinel. Radio de detección, como mínimo el alcance de ataque. Pruebe 1024. |
| `search_ticks` | Ticks, 1–3600 | 150 | Solo Sentinel. Persistencia tras perder visión. Pruebe 81. |
| `search_step` | Subunidades/tick, 1–24 | 5 | Solo Sentinel. Avance hacia la posición recordada. Pruebe 6. |
| `chase_step` | Subunidades/tick, 1–24 | 8 | Solo Sentinel. Avance con contacto visual. Pruebe 12. |

La búsqueda usa la última posición conocida. No existe un radio de búsqueda independiente. Las restricciones del mapa y la separación derivada del cuerpo permanecen invariantes. THE COMPILER dispone de un perfil visual de estudio. Su combate experimental y sus parámetros se documentan en [MS-04](ms04-compiler-resurrection.md).

## Animaciones · `combat-identity.toml`

Las tablas `[animation.sentinel]`, `[animation.stalker]`, `[animation.tank]` y `[animation.compiler]` comparten estos valores iniciales. El escalado visual es independiente del cuerpo físico.

| Parámetro | Rango | Predeterminado | Efecto y ejemplo |
|---|---|---|---|
| `scale` | Factor 0,75–1,25 | 1,0 | Escala gráfica. Pruebe 1.05. |
| `playback` | Factor 0,2–3 | 1,0 | Velocidad de clip. Pruebe 1.8. |
| `locomotion_cycles_per_tile` | Ciclos por casilla, 0,1–8 | 2,8 | Cadencia visual al desplazarse. Pruebe 3.0. |
| `idle_ticks` | Ticks, 1–600 | 90 | Periodo base en reposo. Pruebe 120. |
| `transition_ticks` | Ticks, 1–60 | 5 | Mezcla entre estados visuales. Pruebe 8. |
| `reaction_ticks` | Ticks, 1–120 | 10 | Duración visual de reacción al daño. Pruebe 12. |
| `defeat_ticks` | Ticks, 1–180 | 25 | Reproducción visual de derrota del enemigo. Pruebe 30. |
| `loop_idle`, `loop_locomotion` | Booleanos | true | Ponga false para retener el final del clip correspondiente. |

Los estados y la selección de clips y materiales siguen ligados a los recursos AWS1 aprobados. Esta versión configura la reproducción, mezcla y reacciones. MS-04 incorpora referencias a clips y materiales existentes mediante TOML.

## Salud · `health.toml`

| Parámetro | Rango | Predeterminado | Efecto y ejemplo |
|---|---|---|---|
| `maximum` | Múltiplos de 5, 5–250 | 100 | Máximo experimental. Pruebe 125. |
| `enabled` | Booleano | true | Activa la recuperación. false usa el modelo de salud histórico. |
| `delay_ms` | Milisegundos, 1–60000 | 4700 | Espera antes de curar. Pruebe 4500. |
| `duration_ms` | Milisegundos, 1–60000 | 1700 | Ventana de recuperación. Pruebe 1000. |
| `mode` | `"missing_health_proportional"` | Ese mismo valor | Recuperación proporcional a la salud faltante. |

Las duraciones se almacenan en milisegundos y se convierten a ticks mediante redondeo hacia arriba. El perfil inicial equivale a 282 + 102 = 384 ticks. El daño efectivo interrumpe la recuperación. La guardia sin daño no interrumpe. La pausa detiene el reloj funcional y la derrota impide la recuperación.

## Daño visual · `combat-identity.toml` · `[damage]`

| Parámetro | Unidad y rango | Predeterminado | Efecto y ejemplo |
|---|---|---|---|
| `significant_health_percent` | %, 1–100 | 50 | Inicio de desaturación; pruebe 55. |
| `critical_health_percent` | %, 0–99 y menor que el anterior | 20 | Umbral visual crítico; pruebe 25. |
| `desaturation` | Factor 0–1 | 0,94 | Mezcla con gris crítico; pruebe 0.85. |
| `damage_red`, `recovery_red` | Factor 0–1 | 1,0 / 0,55 | Fuerza roja de daño y recuperación; pruebe 0.8 y 0.5. |
| `death_violet` | Factor 0–1 | 1,0 | Intensidad del violeta de derrota; pruebe 0.8. |
| `death_violet_start` | Fracción 0–0,99 | 0,45 | Inicio del violeta en la transición; pruebe 0.5. |
| `death_ms` | ms, 50–10000 | 1500 | Duración de la transición final; pruebe 1200. |
| `damage_ticks` | Ticks, 1–600 | 18 | Duración del pulso y sus salpicaduras; pruebe 15. |
| `splat_opacity`, `splat_reduced` | Factor 0–1 | 0,72 / 0,25 | Opacidad en presentación normal y reducida; pruebe 0.6 y 0.2. |
| `reduced_strength` | Factor 0–1 | 0,63 | Atenuación cromática con efectos reducidos; pruebe 0.5. |

El matiz base se ajusta mediante `defeat_hue_shift`; 0 conserva el violeta. Durante la recuperación se modifica el color sin crear un nuevo evento de daño. Los crosshairs y el hitmarker no forman parte de este esquema.

## Entorno · `environment.toml`

`ceiling_height_percent` admite únicamente 100, 125, 150 y 175 %. Los perfiles preparados son 100, 125, 150 y 175 %. El 150 % es el candidato provisional de Combat Identity. Para seleccionar 125 %, pase `--environment-config .\config\environment-125.toml`. Para volver a la referencia histórica use `environment-original.toml`. El mismo límite alimenta la geometría y la colisión vertical. La cámara, gravedad, FOV y perfil del salto conservan sus ajustes.

# Movement Evolution

El núcleo Rust calcula movimiento y resistencia a 60 Hz. SDL transporta las entradas y presenta los estados. El perfil histórico conserva sus propios artefactos y reglas. Los valores de crouch, recuperación y desaceleración quedan sujetos a prueba física.

- Movimiento y colisiones en `bfsdl/src/native_player.rs`. La intención diagonal utiliza ángulos normalizados. Se acumulan residuos por eje y la colisión barre unidades de 1/256 de cuadro. ADS conserva su reducción de velocidad.
- Resistencia en unidades de una fracción de tick con denominador igual a los ticks de recuperación natural. Capacidad de 360 ticks con recuperación táctica de 180, impulso mínimo de 60, demora natural de 60 y recuperación en 480. No hay indicador de resistencia.
- Slide con rumbo fijado por el sprint anterior. La curva integra 2 cuadros en unos 1,42 s y usa un último tick parcial. Paredes, puertas y actores sólidos bloquean el barrido. Colisión, salto o guardia cancelan la recuperación táctica. El agotamiento conserva el impulso para la transición inmediata.
- Precisión angular y salto permanecen en sus rutas originales. La cobertura de regresión incluye el trazado subangular y los perfiles de salto.
- Configuración por sesión, CLI, diagnóstico e identificación efectiva en `bfsdl/src/movement.rs`. Perfil editable en `config/movement.toml`. [Guía de ajuste](movement-tuning-guide.md)
- Pruebas de distancia, agotamiento, slide, recuperación y perfil alternativo junto a `Player`. El recorrido determinista del laboratorio conserva los objetivos de combate, recogibles y puertas a 30, 60 y 120 FPS con los tiempos adaptados a la velocidad nueva.

La movilidad más lenta puede aumentar la exposición a enemigos. La IA y el balance de combate se conservan. La validación SDL/MSVC, las mediciones físicas y la aceptación del fundador quedan pendientes.

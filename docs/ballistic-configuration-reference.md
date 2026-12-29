# Configuración balística experimental

Este documento registra el esquema 1 del primer checkpoint. Para el esquema 2 vigente y el laboratorio integrado, consulte [Checkpoint II](ballistic-checkpoint-ii.md).

`config/ballistics.toml` usa `schema_version = 1`. `--ballistic-study --ballistic-config FILE` selecciona el TOML explícito; si se omite se usa el archivo junto al ejecutable o el perfil embebido. `--dump-effective-config` muestra el perfil sin inicializar SDL. El programa independiente `tools/ballistic_study.rs` consume el mismo schema para verificación sin SDL.

`damage_tenths` expresa décimas de HP. `speed`, `range`, `stride` y `gravity` usan subunidades del mundo o su variación por tick. `lifetime`, `cooldown_ticks` y `ads_ticks` usan ticks de 60 Hz. `hip_spread` y `ads_spread` son amplitudes del patrón lateral del ensayo. El cargador valida la relación entre armas, rechaza claves desconocidas y deriva el intervalo de MP5 a partir del de Estrato. Las duraciones de recarga e inventario usados en la sonda son fixtures locales. `compiler.health_hp` reserva la salud de configuración experimental; esta opción aún carece de un escenario que la aplique al jefe.

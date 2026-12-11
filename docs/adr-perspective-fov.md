# ADR · Configuración de campo de visión

Se admiten los perfiles 60°, 75°, 90°, 100° y 110°. El generador selecciona el perfil con `--fov`; el Brainfuck resultante aplica la tabla durante la ejecución. El candidato predeterminado es 90°. No se introducen paquetes de entrada, cambios de FOV en caliente ni dependencia del anfitrión para selección o aplicación de parámetros. Classic conserva 60° y el renderer histórico.

Los centros de rayos se redondean a huecos de 360/256 grados. La tolerancia angular por muestra es 0,703125°. Las muestras exteriores se sitúan dentro de los extremos nominales del viewport.

La relación de referencia de la escena es 320/188 a 320 × 200 después de descontar el HUD. Con FOV horizontal de 90°, un viewport matemático 16:10 tendría 64,01° verticales y uno 16:9 tendría 58,72°. El frontend mantiene su relación 16:10 y añade bandas al usar ventanas 16:9 u otras proporciones. Los 12 píxeles de HUD producen una variación menor del área efectiva a resoluciones inferiores. Las mediciones P0 usan 320 × 200.

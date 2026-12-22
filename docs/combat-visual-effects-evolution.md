# Combat Visual Effects Evolution

Arsenal Ascension y AW-VFX-002 quedaron aprobadas físicamente por el fundador. La compilación de referencia es `571ab69` y el punto de partida funcional es `70be995`.

`--native-core-preview --combat-vfx-preview --gpu-exploration` habilita el perfil D3D12 experimental sobre el laboratorio. `--graphics-config config/graphics-medium.toml` carga un perfil versionado. La ruta GPU histórica y la referencia software conservan sus shaders. El TOML de movimiento se carga por la vía existente.

## Integración

- Las consultas de superficie se emiten tras un disparo confirmado que no impactó a un actor. Reutilizan el segmento de combate con su dispersión y las intersecciones exactas de los obstáculos. El impacto sólo alimenta la presentación.
- El sistema agrupa chispas y polvo, y mantiene marcas con orientación de superficie, desplazamiento de profundidad y reciclado acotado. Las marcas de una puerta desaparecen al abrirla. Los fragmentos son decorativos.
- Las partículas y marcas ocupan hasta 240 quads y se envían por el buffer persistente del arsenal. La transparencia usa cobertura tramada. Los shaders DXBC experimentales son recursos embebidos y no requieren herramientas en ejecución.
- El sombreado de contacto oscurece la base de paredes y puertas. Es un ajuste del material dentro del pase existente. Low lo deshabilita. Medium y High comparten la técnica.
- Los indicadores de impacto y daño leen los estados temporales de Combat Feedback. La configuración reducida atenúa el borde de daño, limita partículas por impacto y deshabilita las marcas.

## Límites y próximos pasos

Los límites iniciales son experimentales. High conserva el atlas de 512 porque el cargador del arsenal usa ese formato. Queda pendiente evaluar sombras proyectadas, autosombreado, polvo ambiental autónomo e integrar la representación visual de enemigos en el perfil D3D12. El BAT experimental usa exploración, por lo que permite apreciar las superficies y evita derrotas provocadas por enemigos fuera de la presentación. Los indicadores de daño y de impacto a enemigos quedan sujetos a la validación del núcleo y a la posterior presentación de enemigos en GPU. Los tiempos de CPU y de presentación del runner no equivalen a tiempo GPU ni a rendimiento físico en Intel Iris Xe.

# Operation Genesis — Volumetric Evolution

## Decisión

La pistola BFN v3 usa un viewmodel low-poly rasterizado en Rust. Esta fase conserva el compositor por capas como referencia y alternativa mediante `--layered-viewmodel`.

| Alternativa | Ventajas | Coste y límites |
|---|---|---|
| A. Sprites prerenderizados | Integración directa con el compositor, coste de CPU previsible, control artístico por pose | Cada combinación de pose, perspectiva e iluminación amplía el atlas. Las transiciones y el ajuste del ADS requieren interpolar imágenes o redibujar recursos |
| B. Triángulos por software en Rust | Perspectiva continua, oclusión de manos y piezas, acceso al búfer RGB actual y compatibilidad con el banco headless | La CPU cubre los triángulos. El prototipo limita la densidad de muestras y reutiliza un búfer de profundidad |
| C. SDL GPU o wgpu | Mayor margen para mallas complejas y luz por píxel | Requiere una ruta gráfica adicional, shaders y validación de backends y hardware. wgpu añadiría dependencias. Se reevaluará si crece el coste de CPU |

B satisface la evaluación de volumen con el menor cambio de infraestructura. La geometría original usa piezas rígidas con transformación común para arma y brazos, profundidad inversa y paletas de material con texturas procedurales de baja resolución. La iluminación direccional es local al modelo. El FOV de la pistola es independiente del mundo. ADS alinea el eje de mira en reposo, mientras el recoil desplaza el arma durante el disparo. El movimiento, el disparo y la recarga se leen de estados existentes. La postura 2D del cuchillo distingue reposo y guardia. El resto del arsenal conserva el compositor por capas.

## Validación y reproducción

- Las capturas de `build/genesis-volumetric-evidence/index.html` comparan First Look, R2 y este prototipo a 320 × 200 y 640 × 360. Usan Genesis Lab de 550 ms, el mismo flujo de entrada y las mismas condiciones de cámara. Incluyen cuatro instantes de recarga y una toma de guardia con HUD `GUARD`.
- El banco local compila `tools/visual_benchmark.rs` en modo optimizado. Ejecutar `visual_benchmark SOURCE native320 360 -` con `BFENGINE_BENCH_PACED=1` y `BFENGINE_BENCH_SCRIPTED=1`. Cambiar a `native640` o `native960` según el perfil, usar `BFENGINE_BENCH_120=1` para 120 FPS y `BFENGINE_BENCH_LAYERED=1` para la ruta alternativa.
- La prueba sostenida a 320 × 200 usó 3602 fotogramas, el replay de ADS y 60 segundos. Registró 60,01 FPS, un plazo tardío y P50/P95/P99/máximo de procesamiento de 1,67/2,09/2,33/4,05 ms. El máximo retraso de inicio fue 26,06 ms. Estos tiempos son headless. SDL, presentación física y memoria RSS quedan pendientes.
- El búfer adicional contiene como máximo 15 040 muestras en los perfiles medidos, 60 160 bytes útiles. El renderizador reutiliza la asignación y el banco detectó crecimiento de búferes únicamente en el primer fotograma del pase sostenido. La memoria retenida por la VM fue de 36 902 304 bytes.
- Las pruebas locales cubren proyección, profundidad y regresiones de estados, protocolo, entrada contextual y replays. Las capturas dan evidencia visual de continuidad de poses y encaje de las manos. El prototipo requiere aprobación artística y validación interactiva SDL3/MSVC antes de extenderlo a otras armas.
- `GENESIS-REPLAY-01` continúa abierto para la victoria de campaña experimental BFN v3. Se conserva la campaña Nightfall validada.

## Ejecución del candidato

Desde la raíz del repositorio con el toolchain SDL instalado y el artefacto de Genesis Lab generado:

```powershell
cargo run --release --locked --manifest-path bfsdl/Cargo.toml --bin ArithmeticWarfare -- --native --resolution 320x200 --fps 60 ..\genesis-first-look\genesis-lab-550.bf
```

Añadir `--layered-viewmodel` antes de la ruta del artefacto para comparar con la pistola 2D. La ruta del ejemplo corresponde al worktree local.

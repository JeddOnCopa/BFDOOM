# GPU Ascension — GA-A

Base aprobada preliminarmente en hardware del fundador: Anatomical Ascension Preview, commit 9e5594051e8ec34acca52eae8a859603f955b60c. La fluidez física comunicada corresponde al rasterizador por software a 960 × 540 y 1280 × 720. El ZIP anterior conserva su SHA-256 03e92f46f06d6a0295a3390f579d2f4a790f83cbad5f9159350990bd1b00f11d.

## Frontera del renderer

La ruta vigente hace simulación de 60 Hz en Lab, observa su estado en Presentation, ejecuta DDA y compone RGB en Renderer, y sube un buffer mediante SDL. Los perfiles industrial y anatómico cambian la representación visual. El ejemplo gpu_foundation está separado de ese flujo. Puede incorporarse un backend futuro aplicando una representación visual de solo lectura y manteniendo el rasterizador software disponible.

## Backends y shaders

| Backend | Formato para el primer ensayo | Estado |
|---|---|---|
| Direct3D 12 | DXIL compilado fuera del juego. SDL exige nivel de característica 11_0 y Tier 2 con la configuración normal | Candidato principal para Windows Iris Xe. d3d12.dll presente. Falta crear el dispositivo |
| Vulkan | SPIR-V validado y bindings por etapa según SDL | Candidato alternativo en Windows. vulkan-1.dll presente. Falta comprobar adaptador, extensiones y dispositivo |
| Metal | MSL o metallib, con layout equivalente | Candidato futuro para macOS. Falta probar en Mac |

La presencia de una DLL confirma un componente del sistema. La disponibilidad real del backend depende del driver, la compilación de SDL y los formatos suministrados. Referencias oficiales: https://wiki.libsdl.org/SDL3/CategoryGPU y https://wiki.libsdl.org/SDL3/SDL_CreateGPUShader.

SDL3 0.22.1 y SDL 3.4.22 proporcionan las API de dispositivo, swapchain, textura de profundidad, pases y fences mediante los bindings ya fijados. Los ejemplos locales de SDL cubren textura, muestreo, índices y prueba de profundidad usando SPIR-V. Se verificó su compilación de tipos junto al ejemplo del proyecto. GA-A no enlazó un ejecutable ni ejecutó shaders.

## Prototipo y evidencias

En una máquina con la toolchain Windows x64 MSVC preparada:

```powershell
cargo run --locked --manifest-path bfsdl/Cargo.toml --target x86_64-pc-windows-msvc --example gpu_foundation -- direct3d12
cargo run --locked --manifest-path bfsdl/Cargo.toml --target x86_64-pc-windows-msvc --example gpu_foundation -- vulkan
```

El ejemplo selecciona un backend explícito, limpia color y una textura D16, presenta hasta 30 fotogramas y espera un fence por envío antes de liberar recursos. La espera valida finalización de GPU y no es un benchmark. El ensayo equivalente en Mac usaría metal. Resultado local: chequeo de tipos offline aprobado para ambos ejemplos con el manifiesto temporal de SDL dinámico. La compilación de la configuración de producción paró en el requisito GNU dlltool.exe antes del enlace. Los logs quedan en build/genesis-gpu-ascension-evidence. Quedan pendientes la creación real del dispositivo, la presentación, la liberación observada y el dibujo texturizado con profundidad en hardware físico.

## Recursos y GA-B

AWT1 ya exporta posiciones, normales, UV, índices, pivotes y cuatro pesos normalizados. El Base Color horneado se puede promover a RGBA sRGB en la carga de prueba, con una prueba UV explícita del origen inferior. El atlas industrial puede conservar RGB y mips con la misma conversión de carga. Blender permanece en el pipeline offline. Para GA-B, autorizar una compilación nativa, correr primero el clear y luego un único draw indexado con Base Color y dos superficies parcialmente superpuestas. Comprobar oclusión, orientación UV, prueba de profundidad, sRGB y liberación. Conservar skinning CPU inicialmente. Comparar render, subida y presentación por separado antes de decidir si migrar viewmodel o escena. Los riesgos principales son paridad de proyección y luz, contratos de shaders entre backends, y memoria compartida de la iGPU.

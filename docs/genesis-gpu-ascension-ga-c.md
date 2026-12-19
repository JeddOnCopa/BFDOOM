# GA-C — Industrial Environment Acceleration

El perfil Windows `--gpu-preview` abre Gunplay Lab directamente con SDL3 GPU y Direct3D 12. Reutiliza el mapa nativo y los controles, la cámara interpolada, la orientación fraccionaria y el FOV de ADS de Input Precision. El núcleo Rust conserva la autoridad funcional y el reloj de 60 Hz. La presentación tiene su propio límite. La opción predeterminada sigue usando el rasterizador software.

```powershell
& .\ArithmeticWarfare.exe --native-core-preview --gpu-preview --resolution 960x540 --fps 60 --seconds 15
& .\ArithmeticWarfare.exe --native-core-preview --industrial-preview --resolution 960x540 --fps 60
```

El primer comando requiere compilar el checkpoint para Windows con SDL3. Omite `--seconds 15` para explorar. Escape pausa y libera el ratón, Escape reanuda y X sale. La prueba tiene ventana de tamaño fijo y se limita al entorno. La simulación también actualiza entidades, combate y puertas. El HUD, los enemigos, el arma, los menús y los efectos se reservan para el perfil software. Vulkan y Metal quedan fuera de este prototipo.

## Recursos y medición

La inicialización construye el suelo, el techo, las caras expuestas de los muros y un rango por puerta a partir del mapa. Un adjunto D16 y la prueba de profundidad resuelven la oclusión. El buffer de vértices y el array de texturas sRGB se transfieren una vez. Se reutilizan las superficies industriales con UV y tres mips, de 128, 64 y 32 píxeles. Cada fotograma pasa las constantes de cámara y selecciona los rangos de puertas mediante el estado actual del mapa. Los shaders HLSL se regeneran con `python tools/gpu/compile_industrial.py` en Windows mediante la DLL de compilación del sistema. Los DXBC incluidos permiten compilar el juego sin regenerarlos.

El diagnóstico separa preparación, codificación y espera de la transferencia inicial, adquisición de swapchain, codificación de dibujo, envío a presentación y espera del último fence. Todos son tiempos observados por la CPU, incluidos los tiempos de espera. El prototipo también informa de fotogramas enviados, oportunidades de presentación perdidas y ticks descartados. Los tiempos de ejecución de GPU quedan pendientes de instrumentación específica.

## Validación

- Tres pruebas Rust focalizadas aprobadas. Verifican rangos de puertas, cámara subpaso y distancias a la primera superficie frente al DDA software a la altura de los ojos, con la puerta abierta y cerrada.
- La traza funcional de Configuration First reproduce 3.077 registros con SHA-256 `0820665418b32755378cc41dc051b18e6a4e5ad644889df984913665141e9bf5`.
- El chequeo de tipos de la CLI y los demás targets pasó con los bindings SDL3 en caché y configuración dinámica de validación. La compilación release estática local se detuvo en la toolchain GNU por falta de `dlltool.exe`.
- Los dos shaders se recompilaron con el mismo contenido binario. El informe local está en `build/genesis-gpu-ascension-ga-c-evidence/` junto con los registros de pruebas, hashes y compilación.
- La prueba A/B de escritorio, la presentación D3D12 de GA-C y las mediciones físicas quedan pendientes. Para el A/B, usar el mismo FOV, tamaño y punto de aparición en ambos perfiles. Registrar la vista inicial y una segunda vista frente a la misma puerta cerrada y abierta. Comparar horizonte, líneas de fuga, oclusión y legibilidad de materiales. El encuadre completo del prototipo y la selección de mips pueden producir diferencias con el perfil software.

## GA-D

Primero validar el renderizado ambiental de GA-C en Iris Xe y registrar la comparación A/B. Después evaluar la composición de entidades con profundidad compartida, conservando el perfil software. Medir tiempos GPU solo si el backend proporciona una vía de consulta verificable.

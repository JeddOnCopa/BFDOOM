# First GPU Contact

Extrae el ZIP a una carpeta con permisos de escritura y ejecuta Run-GPU-Probe.bat. Direct3D 12 es el backend predeterminado. El diagnóstico abre un visor de diez segundos y conserva gpu-diagnostic.log junto al BAT. Escape cierra el visor.

```powershell
& .\Run-GPU-Probe.bat
& .\GpuFoundation.exe direct3d12
& .\GpuFoundation.exe vulkan
```

El segundo comando prueba una ventana con color y profundidad sin cargar shaders. El tercero prueba el clear con Vulkan. La variante de malla Vulkan requiere shaders SPIR-V validados para su contrato de recursos y queda pendiente. El paquete contiene los shaders que el SDK del runner permitió compilar. El log registra el backend solicitado de forma explícita, formatos declarados por SDL, swapchain, profundidad y número de fotogramas sincronizados.

En el visor, la mano frontal se dibuja antes que la posterior. Ambas usan la malla AWT1 y su Base Color sRGB. La posterior lleva un tinte cian y debe quedar oculta donde se superpone con la frontal. Comprueba que la textura gire con la anatomía, las uñas y la palma conserven su orientación y el sombreado cambie durante la rotación. El ensayo usa la pose de referencia. Las transformaciones se preparan en CPU y la GPU ejecuta rasterizado, profundidad, interpolación y sombreado.

Los tiempos del log son de CPU. La espera de fence incluye espera del GPU y de la cola. Este visor no mide timestamps GPU ni tiempo físico de escaneo en pantalla. El registro de CI documenta la inspección del paquete y el intento de arranque del runner. La prueba física en Iris Xe corresponde al fundador.

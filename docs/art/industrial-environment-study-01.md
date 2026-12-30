# Industrial Environment Study 01 · Checkpoint I

La nave organiza un piso de servicio abierto, un pasillo bajo, una rampa y una entreplanta accesible por una escalera visual. Las vistas separan luz fría de ventanas y luz de trabajo cálida. La biblioteca editable ofrece 41 variantes de malla agrupadas en 12 familias industriales. Las variantes y materiales fueron creados para este estudio bajo MIT.

| Medida | Resultado |
| --- | --- |
| Objetos colocados / mallas fuente | 133 / 41 |
| Posiciones OBJ / triángulos | 3.320 / 6.108 |
| Materiales Blender / entradas de atlas | 8 / 7 |
| Texturas nuevas por imagen | 0 |
| AABB | X −11,3…11,3 m · Y −7,3…16,8 m · Z −0,44…7,3 m |
| OBJ / GLB | 1.043.997 / 172.472 bytes |
| Stream GPU expandido | 439.776 bytes |
| Atlas GPU reutilizado con mips | 946.176 bytes, sin contar *staging*, profundidad ni *swapchain* |
| Importación OBJ Rust optimizada | 6,7 ms en la ejecución registrada |
| Exportación | ~190 ms OBJ y ~416 ms GLB en la ejecución registrada |

Los cinco renders Blender y la captura histórica D3D12 están en el catálogo local. La comparación permite revisar proporciones y composición con cámaras y escenas distintas. El nuevo GLB se reimportó en Blender con 133 nodos, 41 mallas, 6.108 triángulos, ocho materiales y límites equivalentes al OBJ. Dos generaciones independientes con Blender 4.5.18 produjeron hashes idénticos para OBJ y GLB. La biblioteca se abrió y se comprobaron sus 12 familias.

Rust aprobó 147 pruebas y dejó un benchmark optativo omitido. Se verificaron los ocho hashes históricos. Movimiento, combate, regeneración, navegación de enemigos y configuración permanecen en el baseline funcional. La suite extensa de Python sigue en el backlog. El importador real acepta el estudio y entrega el stream previsto. La compilación del frontend SDL3 GNU no llegó al binario por ausencia de `dlltool.exe`. La presentación del estudio en D3D12 y los FPS en Iris Xe quedan pendientes.

Se propone para Checkpoint II validar primero la inspección estática en D3D12 a 720p y revisar el lenguaje visual con el fundador. Evaluar después cómo trasladar las instancias y los materiales al GPU, según el coste observado. La dirección artística concreta, el tratamiento del vidrio y cualquier política de navegación o colisión permanecen pendientes de aprobación.

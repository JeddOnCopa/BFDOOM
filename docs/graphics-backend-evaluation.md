# Evaluación del backend gráfico

La ruta nativa existente convierte un snapshot de simulación en datos visuales. El rasterizador software mantiene profundidad y oclusión, escribe RGB y entrega ese buffer a SDL3 para subirlo y presentarlo. Es la referencia para comparación visual y regresión. El perfil experimental se selecciona en el renderizador mediante un ajuste independiente.

| Opción | Evaluación |
|---|---|
| Software actual | Reutiliza raycaster, composición, SDL3, pruebas y capturas headless. Es el backend predeterminado. |
| SDL3 GPU | El crate SDL3 fijado en el proyecto incluye ejemplos locales de GPU. Una prueba posterior debe comprobar creación de dispositivo, formato de shader, subida de la escena y tiempos separados en RH-001. Mantiene la dependencia SDL3 actual, aunque requiere un pipeline nuevo de shaders y recursos. |
| wgpu | El manifiesto local de SDL3 lo usa en un ejemplo de desarrollo. Incorporarlo al producto añade una dependencia y un segundo subsistema de recursos. Queda como alternativa si la prueba SDL3 no cubre los requisitos. |

Siguiente experimento medible en el equipo del fundador: reproducir una escena fija con el mismo encuadre, comparar subida y presentación con software, y medir dibujo y RSS antes de migrar materiales o skinning. Las pruebas headless de este checkpoint miden CPU. La compatibilidad física de Iris Xe y los formatos de shader para macOS quedan por verificar. Para intercambio futuro, evaluar glTF 2.0 al introducir un exportador de mallas con UV, pesos y jerarquías.

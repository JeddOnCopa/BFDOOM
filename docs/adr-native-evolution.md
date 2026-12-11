# ADR · Motor gráfico nativo y autoridad de estado

La fase A mantiene Brainfuck como propietario exclusivo de movimiento, colisiones, mapa mutable, cámara de jugabilidad, IA, puertas, inventario, impactos y reglas de campaña. Rust consulta la cinta únicamente después de un límite de entrada, desde el mismo hilo que ejecuta BFVM. SDL conserva la ventana y el transporte de entrada. La simulación no depende de los renders y un render no ejecuta el núcleo.

Se evaluó serializar snapshots y eventos, frente a leer regiones documentadas. Perspective Lab envía 2463 bytes BFG por imagen tras proyectar 33 rayos en Brainfuck. Una serialización nueva del mundo eliminaría el DDA visual, pero requeriría volver a recorrer celdas de terreno y copiar estado. El descriptor BFN versión 1 se emite al arrancar y permite consultar cada plano autorizado sin copia ni duplicación de estado. Cambiar el layout exige seguir emitiendo las direcciones correctas o subir la versión si cambia la representación.

El DDA gráfico opera sobre coordenadas subcelda de 16 unidades por baldosa, usa plano rectilíneo y devuelve profundidad perpendicular. La prueba de impacto Brainfuck se conserva como única autoridad. Su rayo de centro comparte el yaw cuantizado y desempate por X. Las máscaras gráficas menores pueden mostrar un contorno más estrecho que el volumen de impacto histórico. La física no se migra.

El frontend separa el reloj de simulación de la presentación en modo Native. Una imagen consume solamente un estado ya consolidado. La interpolación queda aplazada para medir primero el recorrido P0 con la misma máquina, mapa y estado inicial.

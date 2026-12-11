# ADR · Proyección rectilínea

Muestrear los centros de columna del plano mediante `atan(u × tan(FOV/2))`, con yaw cuantizado a 256 posiciones. El DDA conserva la profundidad perpendicular `(gap + 16 × crossings) × cos(offset) / speed`. El coseno se aplica una vez. La VM usa umbrales estáticos derivados de esa ecuación y mide la profundidad durante la partida.

La focal vertical en filas proyectadas es `(rows × world_view_aspect) / (2 × tan(FOV/2))`. Proyectar los intervalos verticales de cada material con esa focal y con un plano cercano de 1/4 baldosa. Recortar al viewport antes de escribir en la cinta y conservar la coordenada de la máscara original cuando se recorta.

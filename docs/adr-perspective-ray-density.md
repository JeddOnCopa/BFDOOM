# ADR · Densidad de rayos

P0 conserva 33 rayos y 21 filas proyectadas. La presentación 320 × 200 sigue escalando el resultado y no aumenta la cantidad de rayos. BFG v1 admite el formato actual y el decodificador permite hasta 64 columnas.

Antes de habilitar 64 rayos, se debe ampliar la aritmética de agrupación de máscaras porque el producto `5 × offset` desborda un byte en tramos largos. También se debe comparar el coste de las búsquedas indexadas y el presupuesto de 30 000 celdas. No se generaron perfiles de 64 rayos o superiores en esta etapa P0.

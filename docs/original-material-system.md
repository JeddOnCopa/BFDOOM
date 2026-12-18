# Materiales originales

El atlas procede de `tools/generate_industrial_atlas.py`, semilla `0xA817`. Cada superficie ocupa una tesela RGB de 128 × 128 y dos niveles de mip filtrados en caja de 64 y 32. El tamaño total es 709.632 bytes. El motor valida el tamaño en compilación e integra los datos inmutables en el binario. El atlas admite repetición de UV y se comparte entre escenas.

Incluye concreto, concreto desgastado, metal cepillado, acero, polímero, paneles, rejilla, baldosa, textil, emisión y corrupción. Las paredes, puertas, suelo y techo consumen nueve de estas teselas. Textil y corrupción quedan disponibles en el catálogo. La emisión funciona como acento sombreado a menor profundidad efectiva. La apariencia usa color base y sombreado por distancia.

Se eligió 128 por superficie para el prototipo software. Los mips reducen aliasing a distancia. La evaluación comparativa de 256 y resoluciones superiores queda para escenas y recursos que requieran ese detalle. El piso y el techo recorren UV en punto fijo por scanline, con filtrado por nivel y sin asignaciones adicionales por fotograma.

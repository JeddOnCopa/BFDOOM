# ADR · Direccionamiento espacial de Beyond 256

## Contexto

La VM ejecuta Brainfuck estándar con celdas de un byte. El mapa debe admitir dimensiones independientes, con prioridad para 32 × 32 y el mismo protocolo de SDL3.

## Alternativas

| Alternativa | Coste de ejecución y fuente | Memoria y mantenimiento |
| --- | --- | --- |
| A · Índice lineal y coordenadas de 16 bits | El DDA necesita acarreo en cada avance y conversiones de coordenada en los límites y accesos. Un recorrido lineal hasta el índice encarece los accesos lejanos | Identidad simple de dos bytes. La división por ancho arbitrario complica colisiones y mapas rectangulares |
| B · Coordenadas separadas y tablas por fila | El DDA modifica un eje por cruce. El acceso segmentado recorre filas y columnas de forma independiente | Dos bytes por posición. La distancia de proyección y el movimiento subcelda siguen necesitando representaciones propias |
| C · Híbrida | Posiciones y tablas segmentadas. Distancias con extensión de un byte adicional. Ángulos y residuo DDA conservan el coste original | Se conserva el dominio mínimo por operación. Los contratos entre representaciones requieren pruebas específicas |

## Decisión

Adoptar C. Cada baldosa se representa por dos celdas independientes `(columna, fila)`. Cada coordenada subcelda es una palabra little endian con 16 unidades por baldosa. Los cuatro bits inferiores conservan la fase subcelda. Los rayos conservan el algoritmo incremental y acumulan la distancia de eje en dos bytes. El entorno anfitrión conserva únicamente la VM genérica, el protocolo y la presentación. La ruta histórica de generación conserva su cinta original.

Las tres capas del mapa comparten los tres carriles temporales de recorrido. Cada entrada contiene seis bytes y se añade una cabecera por fila y una fila centinela. Un acceso avanza por fila y columna, y vuelve por las marcas temporales llevando el valor cuando se trata de una lectura. El trabajo del recorrido es independiente del producto ancho × coordenada y mantiene acotadas las iteraciones de ambos ejes. El coste real incluye trasladar los contadores, la carga y las marcas. La tabla se asigna después del framebuffer para mantener cerca las celdas de renderizado, las entidades y el espacio temporal de emisión.

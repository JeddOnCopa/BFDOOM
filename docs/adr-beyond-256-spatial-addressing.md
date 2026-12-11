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

Adoptar C. Cada baldosa se representa por dos celdas independientes `(columna, fila)`. Las coordenadas subcelda separan la baldosa del residuo de cuatro bits. Los rayos conservan el algoritmo incremental y acumulan distancia de eje sin límite de un byte. El entorno anfitrión conserva únicamente la VM genérica, el protocolo y la presentación. La ruta histórica de generación conserva su cinta original.

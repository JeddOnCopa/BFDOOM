# Anatomical Reconstruction

Base: 5238f46. AR-A verifica Blender 4.5.18 LTS portátil y bpy. AR-B prepara una jaula nueva con anillos en dedos, tapa redondeada, palma volumétrica y una abertura conectada para el pulgar. La escena editable está en assets/source/viewmodels/founder-hand-review.blend. La jaula contiene 534 vértices y 514 caras. Con una subdivisión, la malla evaluada usa 2.094 vértices y 4.184 triángulos por mano. La generación valida conectividad y aristas manifold.

Los renders de arcilla, la malla GLB estática y el catálogo local quedan en build/genesis-anatomical-reconstruction-evidence. Para regenerar la escena y las cuatro vistas, ejecuta tools/blender/reconstruct_hand.py mediante Blender en modo background y pasa el directorio de evidencias y --render después de --. Los originales privados no forman parte de la escena.

AW-VIS-001 y AW-VIS-002 siguen abiertas. La revisión muestra extremos más redondeados y una superficie más suave. Hace falta revisar la lectura de nudillos, uñas y pliegues y el contorno de muñeca antes de invertir en pesos y materiales de producción. AW-PERF-001 queda pendiente de integración de ambas manos con armas. El diff desde 5238f46 no contiene cambios en bfsdl, bfvm ni bfdoom.

## AR-C y AR-D

AR-C refina la jaula existente con volúmenes locales en nudillos, base del pulgar, muñeca y antebrazo. El material procedural usa coordenadas de reposo almacenadas en un atributo de la malla. Las uñas y los pliegues se evaluaron en Blender, sin mapas de imágenes ni referencias privadas empaquetadas. El GLB de revisión exporta geometría y normales, conserva 2.094 vértices y 4.184 triángulos por mano y contiene 75.360 B de buffer y cero imágenes. La piel procedural permanece en Blender.

AR-D retargetea 18 articulaciones, hasta cuatro influencias normalizadas, un modificador Armature con preservación de volumen y subdivisión posterior al skinning. La escena contiene una acción corta de apertura y cierre. En Blender, avanza del fotograma 1 al 37 para comparar las cinco poses de la secuencia. Las pruebas visuales incluyen flexión individual, oposición del pulgar, muñeca y sujeción genérica. El P95 de evaluación de deformación, actualización de escena y extracción de malla fue 4,02 ms en Blender. Es una medida del flujo de autoría, independiente del coste del futuro runtime.

El catálogo build/genesis-anatomical-reconstruction-cd-evidence/index.html compara D–E, AR-B, AR-C y AR-D con cámara e iluminación de Blender equivalentes. La forma de uñas y pliegues y el contacto de dedos en flexión extrema quedan sujetos a revisión artística. AW-VIS-001, AW-VIS-002 y AW-PERF-001 siguen abiertas. AR-E queda pendiente.

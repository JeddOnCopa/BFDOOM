# Anatomical Reconstruction

Base: 5238f46. AR-A verifica Blender 4.5.18 LTS portátil y bpy. AR-B prepara una jaula nueva con anillos en dedos, tapa redondeada, palma volumétrica y una abertura conectada para el pulgar. La escena editable está en assets/source/viewmodels/founder-hand-review.blend. La jaula contiene 534 vértices y 514 caras. Con una subdivisión, la malla evaluada usa 2.094 vértices y 4.184 triángulos por mano. La generación valida conectividad y aristas manifold.

Los renders de arcilla, la malla GLB estática y el catálogo local quedan en build/genesis-anatomical-reconstruction-evidence. Para regenerar la escena y las cuatro vistas, ejecuta tools/blender/reconstruct_hand.py mediante Blender en modo background y pasa el directorio de evidencias y --render después de --. Los originales privados no forman parte de la escena.

AW-VIS-001 y AW-VIS-002 siguen abiertas. La revisión muestra extremos más redondeados y una superficie más suave. Hace falta revisar la lectura de nudillos, uñas y pliegues y el contorno de muñeca antes de invertir en pesos y materiales de producción. AW-PERF-001 queda pendiente de integración de ambas manos con armas. El diff desde 5238f46 no contiene cambios en bfsdl, bfvm ni bfdoom.

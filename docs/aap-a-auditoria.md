# AAP-A — Auditoría del agarre de la pistola

La base 4338168 contiene la integración 69d722a y los hotfixes de profundidad D16 y ciclo de vida GPU, además del modo de exploración. La intervención AAP-A–C se limita a la creación artística local.

| Recurso | Procedencia y contrato |
| --- | --- |
| Jaula anatómica y rig | `assets/source/viewmodels/founder-hand-rig.blend`. La malla evaluada conserva 2.094 vértices, 4.184 triángulos y 18 articulaciones. Incluye antebrazo, muñeca, palma y tres articulaciones por dedo. |
| Bind pose y pesos | Rotación neutra en el espacio local del hueso. El runtime compone la jerarquía padre–hijo y utiliza hasta cuatro influencias por vértice, normalizadas a 65.535. |
| Recurso AWT1 | `bfsdl/assets/founder-runtime.mesh` guarda posiciones, normales, UV, pesos, pivotes y ejes. La exportación divide las costuras UV. `founder-skin.rgb` conserva 512 × 512 texeles sRGB. |
| Pistola virtual | 12 piezas convexas de `bfsdl/src/viewmodel.rs`, con escala visual propia y sin equivalencias físicas. |
| Coordenadas | El arma usa X derecha, Y abajo, Z hacia delante. La escena convierte a (X, Z, −Y) y conserva el sesgo affine local del montaje actual mediante una jerarquía de objetos. |
| Origen de AW-GPU-BUG-005 | Dos anclajes procedentes del viewmodel volumétrico y un cierre genérico de dedos insertan superficies anatómicas dentro del cuerpo del arma. El montaje y el skinning se comparten entre software y GPU. |

La traza histórica del runtime midió 445 vértices de la mano dominante dentro de la empuñadura y 670 y 795 en el cuerpo principal para la dominante y la de apoyo, respectivamente, con umbral 0,001. Las mediciones de Blender usan vértices evaluados de la jaula y sus pesos originales. Se comparan ambas variantes con la misma métrica dentro de Blender.

Las fotografías y vídeos del fundador quedan reservados para AAP-E. Los archivos originales del rig y del motor se conservan en el checkpoint base.

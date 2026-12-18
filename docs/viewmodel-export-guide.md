# Exportación de revisión

En esta etapa el GLB sirve para intercambio estático. La escena fuente y la exportación mantienen la geometría y normales suaves y se excluyen cámaras, luces y animaciones.

```powershell
& $blender --background assets/source/viewmodels/founder-hand-review.blend --python-exit-code 1 --python tools/blender/export_review.py -- "$evidence/founder-hand-review.glb"
```

El formato interno AWM1/AWR1 sigue siendo el previsto para la futura evaluación de carga. La conversión, el rig adaptado, los UV de producción y la integración de la geometría nueva quedan pendientes de la revisión artística.

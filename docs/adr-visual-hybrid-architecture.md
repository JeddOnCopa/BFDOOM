# ADR · Hybrid graphics boundary

Brainfuck remains the owner of the game, camera, ray traversal, projection, lighting parameters, animation, and visibility. Its output represents projected coverage, including separate material and lighting values. The SDL frontend decodes that coverage and rasterizes original pixel materials. It also draws the interface and scales an RGB texture to the window.

We selected the existing projected 33 × 21 grid for the first revision. Sending world objects and recasting rays in Rust would move authority out of Brainfuck. Sending a full RGB framebuffer would scale the VM workload with output pixels. Projected cells preserve spatial decisions and decouple 33 ray samples from the 160 × 100, 240 × 150, and 320 × 200 presentation buffers.

The initial materials have a 16 × 16 screen-space period. World-space UV coordinates, continuous horizontal texture orientation, and higher ray densities remain future extensions.

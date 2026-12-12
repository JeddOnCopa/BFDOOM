# Kinetic spatial authority

Status is selected for incremental implementation. The running game still uses its existing Brainfuck spatial authority.

| Criterion | A. Brainfuck subcell positions | B. Rust spatial authority |
| --- | --- | --- |
| Performance | Each swept position and ray interval must be emulated on the byte tape. | Fixed-point arithmetic and map traversal run directly in the host. The gain for a complete tick remains to be measured. |
| Determinism | Existing VM replays remain the direct reference. | Integer coordinates and a specified axis order make spatial steps deterministic. The replay must include the Rust authority and compare both states. |
| Maintenance | Authority stays in one program, but the generator needs separate low-level arithmetic, collision and ray traversal machinery. | One Rust geometry model serves colliders, queries and rendering. A versioned boundary is required for deterministic calls from the rules core. |
| Extensibility | Higher spatial precision increases generated code and tape traffic. | One spatial API can serve movement profiles, doors, hit volumes and future replay tooling. |

Choose B for Kinetic only. Use 256 subunits per tile. The fixed-point module is the initial validated building block. Classic, Hybrid Legacy and existing BFN v1 remain on their existing path.

The next increment needs a versioned, Kinetic-only request/reply boundary. Brainfuck should issue ordered move requests and spatial queries and process their replies before advancing the rule tick. Rust must become the sole holder of physical coordinates once connected. Brainfuck retains AI decisions, health, damage, cooldowns and other gameplay rules. Record the map and door update order and define replay snapshots covering both the VM and the spatial state. Keep mouse yaw and pitch current on presentation and retain the accepted jump trace as a regression oracle. Render and query the same authoritative volume, including when a hit arrives during a movement transition.

Before switching authority, implement and test continuous enemy movement against map and body obstacles, a wall-occluded ray against the same body volume, and a replay comparing final state across presentation cadences. Validate comparative runtime cost in release, including the boundary and the renderer. There are no interactive FPS measurements for this increment.

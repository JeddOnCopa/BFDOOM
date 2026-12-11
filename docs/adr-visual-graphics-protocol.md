# ADR · BFG graphics protocol

The runtime chooses Classic or Hybrid at launch. Hybrid draw request 133 produces exactly one BFG v1 frame. The binary stream reuses the classic frame terminator as a final byte. The decoder validates the expected length and never scans binary payload bytes for that terminator.

| Offset | Data |
| --- | --- |
| 0–3 | ASCII `BFG` followed by version byte 1 |
| 4–7 | Projection width and height, map width and height |
| 8–19 | Health, weapon, key, guard, pause, reload countdown, biased pitch, campaign level, live enemies, magazine, reserve, feedback code |
| 20 onward | Row-major pairs of material byte and light byte |
| After projected cells | Map rows of `map_width` characters followed by LF |
| Final byte | 0x1E |

The frame size is `21 + width × height × 2 + (map_width + 1) × map_height`. At 33 × 21 this is 2007 bytes for a 24 × 24 map and 2463 bytes for 32 × 32. Pairs are fully ordered by Brainfuck. Rust composites the projected grid, the reticle, the map overlay and the HUD in that order. The frontend bounds buffers to 64 KiB, checks dimensions, validates supported materials and light codes, and rejects short or oversized frames and unsupported versions.

The existing ASCII artifact and protocol are unchanged. Hybrid selects the new decoder with `--hybrid`. Final victory and defeat banners still use the established terminal output. The input extension uses packet 138 followed by a magnitude and direction code as defined in the camera ADR.

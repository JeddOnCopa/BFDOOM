# ADR · Bounded pitch in 2.5D

Pitch is one byte on the Brainfuck tape, biased by eight. Values zero through 16 represent tangent slopes −1 through +1 in steps of 1/8. The angular extrema approximate −45° and +45°. Packet 138 consumes one byte. Codes 1–8 lower the view by the encoded step count and codes 9–16 raise it by the code minus eight. Zero and other codes have no effect. Brainfuck clamps and ignores the packet while paused.

SDL transports relative pointer input. The adapter applies independent sensitivities, optional inversion, and fractional accumulation. Pause and loss of focus discard undelivered fractional input. Yaw stays at 256 orientations.

The renderer shifts projected coverage by one row per two pitch steps. The perspective is a horizon shift over an unchanged horizontal DDA. It exhibits the distortion typical of a 2.5D vertical shear, with a coarse horizon near neutral pitch. Weapon overlays stay screen-relative.

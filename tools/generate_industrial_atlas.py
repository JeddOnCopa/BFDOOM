"""Generate RGB tiles and their box-filtered mip levels in enum order."""
from pathlib import Path

SIZE = 128
SEED = 0xA817
PALETTES = [
    (98, 105, 108), (83, 85, 82), (111, 128, 140), (105, 112, 120),
    (36, 41, 45), (67, 91, 107), (66, 79, 88), (73, 85, 93),
    (74, 67, 56), (52, 159, 159), (49, 80, 105),
]


def noise(x, y, salt):
    n = (x * 374761393 + y * 668265263 + (SEED + salt) * 2246822519) & 0xffffffff
    n = ((n ^ (n >> 13)) * 1274126177) & 0xffffffff
    return ((n ^ (n >> 16)) & 31) - 16


def pixel(kind, x, y):
    grain = noise(x, y, kind)
    patch = noise(x // 8, y // 8, kind + 17)
    edge = min(x, y, SIZE - 1 - x, SIZE - 1 - y)
    light = grain // 3 + patch // 2
    if kind == 1:
        crack = 57 + (y // 9) * 2 + noise(y // 5, 0, 3) // 3
        light += -28 if abs(x - crack) <= 1 else 0
    elif kind in (2, 3):
        light = noise(0, y, kind) + grain // 5
        light += 18 if (y + 3 * x) % 87 == 0 else 0
    elif kind == 4:
        light = grain // 2 - (x ^ y) % 3
    elif kind == 5:
        light += -31 if edge < 4 else 19 if edge == 4 else 0
        if min((x-10)**2+(y-10)**2, (x-117)**2+(y-117)**2) < 13:
            light += 30
    elif kind == 6:
        light += 21 if x % 16 < 3 or y % 16 < 3 else -35
    elif kind == 7:
        light += -27 if edge < 3 else 18 if edge == 3 else 0
    elif kind == 8:
        light += (7 if x % 4 in (0, 1) else -5) + (5 if y % 4 == 1 else 0)
    elif kind == 9:
        light += 31 if 7 < x % 32 < 24 else -37
    elif kind == 10:
        light += 33 if (x // 13 + y // 6) % 7 == 0 else -12
    return bytes(max(0, min(255, component + light)) for component in PALETTES[kind])


def atlas():
    for kind in range(len(PALETTES)):
        field = [pixel(kind, x, y) for y in range(SIZE) for x in range(SIZE)]
        yield b"".join(field)
        for reduction in (2, 4):
            for y in range(0, SIZE, reduction):
                for x in range(0, SIZE, reduction):
                    block = [field[(y+dy)*SIZE + x+dx] for dy in range(reduction) for dx in range(reduction)]
                    yield bytes(sum(texel[c] for texel in block) // len(block) for c in range(3))


if __name__ == "__main__":
    path = Path(__file__).resolve().parents[1] / "bfsdl/assets/industrial.rgb"
    path.write_bytes(b"".join(atlas()))

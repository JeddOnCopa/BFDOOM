"""Generate isolated targets for the Genesis hosted-shot regression."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from bfdoom.beyond import layout
from bfdoom.native import JUMP_PROFILES, SpatialKineticCampaign


def main():
    directory = Path(sys.argv[1])
    directory.mkdir(parents=True, exist_ok=True)
    for x in (5, 7, 9, 11):
        arena = layout(16, 12, (2, 6), ((3, 6, "G"), (14, 6, "X")), (("Z", x, 6),))
        game = SpatialKineticCampaign((arena,), jump_profile=JUMP_PROFILES[550])
        game.bf.literal(game.descriptor())
        game.packet_loop()
        (directory / f"genesis-shotgun-{x}.bf").write_bytes(game.bf.source())


if __name__ == "__main__":
    main()

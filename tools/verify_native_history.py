"""Verify the eight historical hashes recorded at the Native checkpoint."""

from hashlib import sha256
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from bfdoom.build import generate
from bfdoom.visual import generate_visual


EXPECTED = {
    "campaign": "4799ad278d8c89819f6cd77ffeabab8eb9659f13deb6a2bd7b2d4a7d9d4a664a",
    "realtime": "0db01d509f1a827e9a479d41e3051f9cd3cb016ebadd943db62abc546c9ee442",
    "glyph": "6db6033407981543266698cca604658f65c6bcfa03dc0e438af7e302a00b1008",
    "immersion": "a4a850f3b5ccf6fd4f3cda80162e0c861c451881676a0eff796b71db33263236",
    "expansion": "9771fd6656b33d39381eaf8de555b00d3a2e1779d71572889b97364277f6cb87",
    "combat-momentum": "235bf6e6004b721133a08076c4d18508107a91bac214062cbe015a66635955bb",
    "beyond-256": "94b27e3d9fd712b96b109da9fd26959b9e34282ec6d86c59e17e3ba92d9294b4",
    "visual-evolution-campaign": "ebc731d21ef5c6873371a68386eff45be71f0a79af7bc9182547cf51cfdea9a4",
}

for name, expected in EXPECTED.items():
    artifact = (generate_visual(scenario="campaign") if name == "visual-evolution-campaign"
                else generate(name, profile="medium"))
    actual = sha256(artifact).hexdigest()
    if actual != expected:
        raise ValueError(f"{name}: expected {expected}, got {actual}")
    print(f"{actual}  {name}")

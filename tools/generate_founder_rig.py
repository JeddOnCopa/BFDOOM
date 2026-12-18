"""Generate normalized two-bone skin weights for the procedural hand."""
from math import hypot
from pathlib import Path
import struct
from generate_founder_hand import DIGITS, ROOT, SEGMENTS, segment


def smooth(x):
    x = min(1., max(0., x))
    return x*x*(3-2*x)


def weights(p):
    x,y,z=p
    candidates=[(segment(p,*part),i) for i,part in enumerate(SEGMENTS)]
    ((distance,t),i)=min(candidates)
    digit, level=divmod(i,3)
    a = DIGITS[digit][0]
    if distance < .045 and (y >= a[1]-.03 if digit else x < -.26):
        joint=i+3
        parent=2 if level == 0 else joint-1
        influence=smooth((t+.10)/.65)
        return parent,joint,round(65535*influence)
    if y < 0.06:
        return 0,1,round(65535*smooth((y+.32)/.42))
    return 1,2,round(65535*smooth((y+.02)/.21))


def generate():
    mesh = (ROOT/"bfsdl/assets/founder-hand.mesh").read_bytes()
    kind,n,_ = struct.unpack_from("<4sII",mesh)
    assert kind == b"AWM1"
    joints = [(255,(0,0,0),(1,0,0)), (0,(0,-.13,0),(1,0,0)), (1,(0,.07,0),(1,0,0))]
    for chain in DIGITS:
        for level,(a,b) in enumerate(zip(chain,chain[1:])):
            dx,dy=b[0]-a[0],b[1]-a[1]
            length=hypot(dx,dy)
            joints.append((2 if level == 0 else len(joints)-1,a,(dy/length,-dx/length,0)))
    out=[struct.pack("<4sII",b"AWR1",len(joints),n)]
    out.extend(struct.pack("<B3x6f",parent,*pivot,*axis) for parent,pivot,axis in joints)
    out.extend(struct.pack("<BBH",*weights(struct.unpack_from("<3f",mesh,12+i*24))) for i in range(n))
    (ROOT/"bfsdl/assets/founder-hand.rig").write_bytes(b"".join(out))
    print(f"{len(joints)} joints, two normalized weights per vertex")


if __name__ == "__main__":
    generate()

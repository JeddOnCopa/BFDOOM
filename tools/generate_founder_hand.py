"""Generate the stylized hand skin and bind skeleton without private images."""
from collections import Counter, defaultdict
from itertools import product
from math import sqrt
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1]
# Coordinates: across palm, toward fingertips, toward the dorsum.
DIGITS = [
    [(-.26,.10,0),(-.43,.24,.015),(-.55,.39,.015),(-.61,.48,.01)],
    [(-.225,.41,0),(-.24,.66,0),(-.25,.85,0),(-.26,1.02,-.005)],
    [(-.077,.46,.008),(-.08,.75,.008),(-.08,.96,.002),(-.08,1.13,-.004)],
    [(.077,.45,.005),(.08,.71,.006),(.087,.90,0),(.092,1.06,-.006)],
    [(.221,.39,-.013),(.238,.59,-.011),(.25,.74,-.009),(.257,.87,-.01)],
]
RADII = [
    [.112,.094,.077,.061], [.080,.068,.058,.047], [.081,.070,.061,.05],
    [.074,.065,.055,.046], [.069,.058,.049,.041],
]
STEP = .062
ORIGIN = (-.77, -1.24, -.29)
DIM = (21, 42, 12)
GRID = [(x, y, z) for x, y, z in product(*(range(n) for n in DIM))]
CORNERS = [(0,0,0),(1,0,0),(0,1,0),(1,1,0),(0,0,1),(1,0,1),(0,1,1),(1,1,1)]
TETS = [(0,1,3,7),(0,3,2,7),(0,2,6,7),(0,6,4,7),(0,4,5,7),(0,5,1,7)]


def sub(a, b):
    return tuple(x-y for x,y in zip(a,b))


def dot(a, b):
    return sum(x*y for x,y in zip(a,b))


def cross(a, b):
    x,y,z = a
    u,v,w = b
    return y*w-z*v,z*u-x*w,x*v-y*u


def normal(vec):
    norm = sqrt(dot(vec,vec))
    return tuple(x/norm for x in vec)


def segment(p, a, b, r0, r1):
    ab = sub(b,a)
    ap = sub(p,a)
    t = max(0,min(1,dot(ap,ab)/dot(ab,ab)))
    away = tuple(ap[i]-ab[i]*t for i in range(3))
    away = (away[0],away[1],away[2]*1.17)
    return sqrt(dot(away,away)) - (r0 + (r1-r0)*t), t


SEGMENTS = [(a,b,*radii[i:i+2]) for chain,radii in zip(DIGITS,RADII)
            for i,(a,b) in enumerate(zip(chain,chain[1:]))]


def field(p):
    x,y,z = p
    palm = (sqrt((x/.314)**2 + ((y-.21)/.33)**2 + ((z-.01)/.125)**2)-1)*.125
    # Longitudinal cross-sections taper through the wrist and flare toward the cuff.
    widths = (.245,.212,.151,.132,.177,.185)
    depths = (.158,.141,.106,.086,.102,.108)
    h = min(4.999,max(0,(y+1.07)/.237))
    i = int(h)
    r = widths[i]+(widths[i+1]-widths[i])*(h-i)
    d = depths[i]+(depths[i+1]-depths[i])*(h-i)
    arm = max((sqrt((x/r)**2+(z/d)**2)-1)*d, -1.09-y, y-.15)
    distance = min(arm,palm)
    for a,b,r0,r1 in SEGMENTS:
        s,_ = segment(p,a,b,r0,r1)
        blend = max(.026-abs(distance-s),0)/.026
        distance = min(distance,s) - blend*blend*.0065
    return distance


def mesh():
    locations = {g:tuple(o+i*STEP for o,i in zip(ORIGIN,g)) for g in GRID}
    values = {key:field(p) for key,p in locations.items()}
    vertices, faces, edges = [], [], {}
    def vertex(a,b):
        key = tuple(sorted((a,b)))
        if key not in edges:
            f = values[a]/(values[a]-values[b])
            p = tuple(x+(y-x)*f for x,y in zip(locations[a],locations[b]))
            e = .0004
            grad = [field(tuple(v+(e if i==j else 0) for j,v in enumerate(p)))
                    -field(tuple(v-(e if i==j else 0) for j,v in enumerate(p))) for i in range(3)]
            edges[key] = len(vertices)
            vertices.append((p, normal(grad)))
        return edges[key]
    def triangle(a,b,c):
        p,n = vertices[a]
        turn=dot(cross(sub(vertices[b][0],p),sub(vertices[c][0],p)),n)
        faces.append((a,b,c) if turn >= 0 else (a,c,b))
    for x,y,z in product(*(range(n-1) for n in DIM)):
        cube=[(x+i,y+j,z+k) for i,j,k in CORNERS]
        for tet in TETS:
            inside=[cube[i] for i in tet if values[cube[i]] < 0]
            outside=[cube[i] for i in tet if values[cube[i]] >= 0]
            if len(inside) == 1:
                triangle(*(vertex(inside[0],p) for p in outside))
            elif len(outside) == 1:
                triangle(*(vertex(outside[0],p) for p in inside))
            elif len(inside) == 2:
                a,b,c,d = (vertex(i,o) for i in inside for o in outside)
                triangle(a,b,c)
                triangle(b,d,c)
    uses=Counter(tuple(sorted(edge)) for a,b,c in faces for edge in [(a,b),(b,c),(c,a)])
    assert set(uses.values()) == {2}, "mesh must be closed and manifold"
    adjacency=defaultdict(set)
    for a,b in uses:
        adjacency[a].add(b)
        adjacency[b].add(a)
    connected, waiting = set(), [0]
    while waiting:
        p=waiting.pop()
        if p not in connected:
            connected.add(p)
            waiting.extend(adjacency[p]-connected)
    assert len(connected)==len(vertices) < 65536
    return vertices, faces


def generate_mesh():
    vertices,faces=mesh()
    blocks=[struct.pack("<4sII", b"AWM1",len(vertices),len(faces))]
    blocks.extend(struct.pack("<6f", *p,*n) for p,n in vertices)
    blocks.extend(struct.pack("<3H",*face) for face in faces)
    (ROOT/"bfsdl/assets/founder-hand.mesh").write_bytes(b"".join(blocks))
    print(f"{len(vertices)} vertices, {len(faces)} triangles per hand")
    return vertices


if __name__ == "__main__":
    generate_mesh()

"""Compile the GA-C shaders with Windows' built-in D3DCompiler 47."""
import ctypes as C
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAME = sys.argv[1] if len(sys.argv) == 2 else "industrial"
if NAME not in {"industrial", "arsenal", "full_arsenal", "combat_arsenal", "combat_industrial"}:
    raise SystemExit("Unknown GPU shader")
SOURCE = ROOT / "tools/gpu" / f"{NAME}.hlsl"
OUTPUT = ROOT / "bfsdl/assets/gpu"
DLL = C.WinDLL("d3dcompiler_47.dll", winmode=0x800)
COMPILE = DLL.D3DCompile
COMPILE.argtypes = [C.c_char_p, C.c_size_t, C.c_char_p, C.c_void_p, C.c_void_p,
                    C.c_char_p, C.c_char_p, C.c_uint, C.c_uint,
                    C.POINTER(C.c_void_p), C.POINTER(C.c_void_p)]
COMPILE.restype = C.c_long


def method(blob, slot, result):
    table = C.cast(blob, C.POINTER(C.POINTER(C.c_void_p)))[0]
    return C.WINFUNCTYPE(result, C.c_void_p)(table[slot])


def read(blob):
    address = method(blob, 3, C.c_void_p)(blob)
    length = method(blob, 4, C.c_size_t)(blob)
    return C.string_at(address, length)


def compile_shader(source, entry, profile):
    data, errors = C.c_void_p(), C.c_void_p()
    status = COMPILE(source, len(source), SOURCE.name.encode(), None, None,
                     entry, profile, 2048, 0, C.byref(data), C.byref(errors))
    try:
        if status < 0:
            raise RuntimeError(read(errors).decode(errors="replace") if errors else hex(status))
        binary = read(data)
        assert binary.startswith(b"DXBC")
        return binary
    finally:
        for blob in (data, errors):
            if blob:
                method(blob, 2, C.c_ulong)(blob)


if __name__ == "__main__":
    OUTPUT.mkdir(parents=True, exist_ok=True)
    source = SOURCE.read_bytes()
    for suffix, entry, profile in (("vert", b"VSMain", b"vs_5_1"), ("frag", b"PSMain", b"ps_5_1")):
        path = OUTPUT / f"{NAME}.{suffix}.dxbc"
        path.write_bytes(compile_shader(source, entry, profile))
        print(path.name, path.stat().st_size)

# BFEngine v0.6.1 — First Contact

## CI evidence and build status

GitHub's API returned one completed run on `feature/native-input`. Its revision was `b726938dc870eccb029217fcecf6e0920ad8ec1b`, before the SDL frontend. The four successful jobs ran Python tests on Windows and Linux. They supplied no SDL compile, link or smoke-test evidence. [GitHub Actions run 48583736592](https://github.com/JeddOnCopa/BFDOOM/actions/runs/48583736592)

The SDL workflow targets Windows MSVC and Ubuntu 24.04 GNU, using locked Rust dependencies, CMake and SDL 3.4.22 from the pinned source crate. It builds and tests the Rust frontend, then records Windows imports with MSVC `dumpbin` or Linux dependencies with `ldd`. The packager rejects missing dynamic libraries reported by the runner and a dependency on an external SDL3 library. Host operating-system libraries, display drivers and any listed MSVC runtime are platform prerequisites. [Dependency and license notes](bfengine-v0.6-sdl.md)

The linked SDL executable still requires a successful native build on an authorized runner. The local Windows GNU environment previously stopped before compiling the frontend because the required GNU import-library tooling was unavailable. MSVC and Windows SDK discovery found no local installation. These are environment findings. A Windows or Linux SDL build result from the new revision remains pending.

## Download layout

The workflow assembles each archive, extracts it into a clean directory and runs the packaged binary and its packaged Brainfuck artifact with SDL's dummy video driver. Only a successful extracted-package smoke test reaches the release-package upload step. The archive formats preserve the appropriate platform layout.

| Runner | Actions artifact | Inner archive |
| --- | --- | --- |
| Windows MSVC x64 | `BFEngine-v0.6.1-x86_64-pc-windows-msvc` | `.zip` |
| Ubuntu 24.04 x64 | `BFEngine-v0.6.1-x86_64-unknown-linux-gnu` | `.tar.gz` |

Each archive contains the release executable, `realtime.bf`, the project license, the locked dependency notices including SDL's upstream license, `NATIVE-LINKAGE.txt`, an execution guide and per-file SHA-256 checksums. CI also uploads the SHA-256 digest of the archive alongside it. SDL is statically linked, so the intended packages ship with a single executable. System libraries remain supplied by the OS.

The release packager expects the v0.6.0 campaign artifact SHA-256 `0db01d509f1a827e9a479d41e3051f9cd3cb016ebadd943db62abc546c9ee442`. The 17 × 11 raycaster, input protocol and Brainfuck rules are unchanged.

## Acceptance

Use the [included run guide](bfsdl-release-run.md) to verify the contents and perform the manual checks on an authorized graphical desktop. The SDL dummy driver can verify initialization, frame production and packaging. Physical relative mouse capture, display behavior and latency require a desktop run. FPS uses time before the game ends, and `finished` and `active_seconds` distinguish a complete measurement from time spent on the ending screen. The input latency samples are taken from event dequeue to the return from SDL presentation.

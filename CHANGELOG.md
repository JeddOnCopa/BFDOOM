# Changelog

## 0.1.0 — Crimes Against Software Engineering Edition

- Initial playable BFDOOM MVP with two maps, an ASCII first-person view, and turn-based Brainfuck gameplay.
- Added an exact-rational geometry oracle and fixtures for corner ties, depth bands, projected heights, obstacles, and all four headings.
- Corrected the exit regression test to assert that a living player reaches the exit tile with a sentry still alive.
- Compared complete winning and losing transcripts in the optimized and conventional VMs.
- Added terminal adapter checks for key reads, frame flushing, ANSI redraws, and fallback output.
- Added benchmark workload selection, warmups, environment metadata, and output fingerprints.
- Documented interpreter compatibility and release test evidence. The playable Brainfuck artifact has the same bytes as the audited MVP.
- Added the MIT license and a GitHub Actions test matrix for Windows and Linux.

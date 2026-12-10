# BFVM and Windows App Control

## Verified local build

BFVM was compiled locally from `bfvm/src` using the official Rust GNU toolchain, Cargo 1.100.1, and a locked offline release build. Cargo metadata and the lockfile contain only the BFVM package. There are no direct, transitive, development, or build crates from third parties. The Rust standard library and target system libraries are separate from Cargo package dependencies.

| File | SHA-256 | Authenticode |
| --- | --- | --- |
| Release `bfvm.exe` present during the block | `B25E6DEA39743562E289EB443785D14433BC172A65DE9D337A2CB97584B406EE` | `NotSigned` |
| Debug `bfvm.exe` present during the block | `CD14F65272D208836E6A1CCD1ED4E82858AF5C6069FBBD4006AB947BC1189C57` | `NotSigned` |
| Independent offline release rebuild | `C20E6FF0E0694D80764E995E9FF0077D08E62D4003D2AEC941327174C1F669FA` | Separate provenance build |
| Later release build inspected during testing | `8C06209F826198B0C3A7058504AF7276CFEAFC8F2A97F6789B62DA7DFC992F95` | `NotSigned` |

The release and offline rebuild were both 533,233 bytes. Their PE section hashes matched. The four differing bytes were confined to the COFF timestamp and PE checksum fields. This establishes local build provenance for the inspected binary. A local build or a matching hash does not supply a trusted publisher identity.

## Evidence from Windows

The read-only `Microsoft-Windows-CodeIntegrity/Operational` query identified the enforced `VerifiedAndReputableDesktop` policy with GUID `{0283ac0f-fff1-49ae-ada1-8a933130cad6}`.

| Local time (UTC−05) | Event records | Parent and effect |
| --- | --- | --- |
| 2026-12-09 15:31:33 | 1188–1191, events 3033/3077 and correlated 3089 | `python.exe` was denied when starting the release binary. Event 3077's flat SHA-256 matches the release file. |
| 2026-12-09 15:32:23 | 1193–1196, events 3033/3077 and correlated 3089 | The Rust CLI integration harness was denied when starting the debug binary. The flat SHA-256 matches the debug file. |

The separate release profile harness also received blocks at 15:41:51 and 15:42:25 (records 1200 and 1205), even though Cargo was its parent. Both original correlated 3089 pairs report `TotalSignatureCount=0`. The state of the applied policy is established by the enforcement events. The separate read-only policy inventory call to CiTool returned access denied. An exact cause is process launch denied by application control, before BFVM executed. The parent in the event is the Python interpreter, rather than a finding about the Python Launcher itself. [Microsoft App Control event documentation](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/operations/event-id-explanations)

## Test impact and remediation

Python reference tests and native in-process library tests can run locally. CLI integration and Python differential or benchmark runs that must start the unsigned executable directly can fail with WinError 4551. A blocked attempt supplies no CLI runtime measurement. The release Cargo library harness reports its own results separately and does not stand in for end-to-end CLI verification.

For Windows distribution or direct launch, sign the final PE with an Authenticode code-signing identity accepted by the current policy, timestamp the signature, and verify it before retesting the exact Python launch. Use an organization-approved signing service or certificate. A self-signed certificate or an unsigned hash record alone does not establish policy trust. Recalculate the artifact SHA-256 after signing. For CI, use an approved runner that permits the build artifacts and run the actual CLI tests there. Windows protections and policy settings were left unchanged. [Microsoft guidance on testing signed apps](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/test-your-app-with-smart-app-control)

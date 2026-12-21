# Beta qualification results

Run date: 2026-12-21. Host: Windows x64, Node 24.22.1, npm 11.19.1, Rust 1.100.1. The profile data folder used for desktop launch was isolated under the ignored build output. No prompt was sent to either provider through the desktop app during this pass.

## Automated regression

| Check | Result |
| --- | --- |
| Fresh npm ci | PASS |
| npm audit | PASS — 0 vulnerabilities |
| npm run lint | PASS |
| Node tests | PASS — 7/7 |
| Rust tests | PASS — 11/11, including mock CLI process, cancellation, and timeout |
| cargo fmt --check | PASS |
| cargo check | PASS |
| Frontend production build | PASS |
| Windows installer build | Rebuild after the final documentation commit; record below |

These automated tests do not establish authenticated CLI E2E behavior.

## Requested test cases

| ID | Status | Evidence |
| --- | --- | --- |
| TC01 | PASS | Native MultiAI process created a top-level window in an isolated profile. |
| TC02 | NOT_TESTED | Project creation through the desktop UI was not completed. WebView content was not exposed to Windows UI Automation. |
| TC03 | NOT_TESTED | Codex profile selection through the desktop UI was not completed. |
| TC04 | PARTIAL | Codex CLI 0.177.4 is installed and login status is signed in; MultiAI's UI availability display was not exercised. |
| TC05 | NOT_TESTED | No request was sent through MultiAI. |
| TC06 | NOT_TESTED | No desktop response was available to assert. |
| TC07 | NOT_TESTED | No desktop follow-up request was sent. |
| TC08 | AUTOMATED ONLY | Native session ID parsing/storage is unit-tested; live continuation was not run in the desktop app. |
| TC09 | AUTOMATED ONLY | Mock process cancellation test passes; live request cancellation was not run. |
| TC10 | AUTOMATED ONLY | Project selection state is unit-tested; desktop switching was not exercised. |
| TC11 | AUTOMATED ONLY | Project selection state is unit-tested; desktop return was not exercised. |
| TC12 | AUTOMATED ONLY | History persistence/legacy reads are unit-tested; desktop history was not exercised. |
| TC13 | PASS | The app was closed and relaunched in an isolated profile. |
| TC14 | AUTOMATED ONLY | Persistence stores are unit-tested; preservation of a UI-created project/profile/session was not exercised. |
| TC15 | AUTOMATED ONLY | Resume arguments/session parsing are unit-tested; live Codex resume through the app was not exercised. |
| TC16 | PASS | Claude Code executable found at version 2.1.352. |
| TC17 | PENDING_OWNER_LOGIN | Claude auth status did not report a signed-in session. No sign-in was attempted. |
| TC18 | NOT_TESTED | Creating a Claude profile through the desktop UI was not completed. |
| TC19 | NOT_TESTED | No Claude process was started by MultiAI. |
| TC20 | NOT_TESTED | No Claude prompt was sent. |
| TC21 | AUTOMATED ONLY | Claude JSON output parser is unit-tested; no live output was received. |
| TC22 | NOT_TESTED | No authenticated Claude follow-up request was sent. |
| TC23 | AUTOMATED ONLY | Native Claude resume argument construction is unit-tested; live continuation was not tested. |
| TC24 | AUTOMATED ONLY | Mock cancellation is tested; Claude live cancellation was not tested. |
| TC25 | PASS | The desktop process was relaunched with an isolated profile. |
| TC26 | AUTOMATED ONLY | Local store persistence is unit-tested; no authenticated Claude session existed to restore. |
| TC27 | PENDING_OWNER_LOGIN | Native resume implementation is covered by tests; authenticated resume remains unverified. |
| TC28 | AUTOMATED ONLY | Agent selection and Codex adapter argument tests pass. |
| TC29 | AUTOMATED ONLY | Claude adapter argument/output tests pass. |
| TC30 | AUTOMATED ONLY | Profile selection and isolation helpers are tested; live switching was not exercised. |
| TC31 | AUTOMATED ONLY | Project state selection is tested; desktop switching was not exercised. |
| TC32 | AUTOMATED ONLY | Per-project/profile history isolation is tested. |
| TC33 | AUTOMATED ONLY | Codex legacy and Claude-prefixed session key isolation is tested. |
| TC34 | AUTOMATED ONLY | Priority selection is tested. |
| TC35 | AUTOMATED ONLY | Active-agent-first fallback order is tested; provider outage fallback was not run live. |
| TC36 | NOT_TESTED | Missing-CLI state was not exercised in the app. |
| TC37 | PARTIAL | Claude is not signed in; the CLI command returned nonzero status, but the desktop toast was not exercised. |
| TC38 | NOT_TESTED | No live network/provider error was induced. |
| TC39 | AUTOMATED ONLY | Mock CLI timeout and process-tree termination test passes. |
| TC40 | AUTOMATED ONLY | Mock CLI cancellation and process-tree termination test passes. |
| TC41 | AUTOMATED ONLY | Legacy Codex profile defaults and session key compatibility are tested. |
| TC42 | AUTOMATED ONLY | Session store round-trip and malformed-store preservation are tested; full UI restart recovery was not exercised. |
| TC43 | NOT_TESTED | Installer installation qualification is pending final build. |
| TC44 | NOT_TESTED | Installed-app launch is pending final build. |
| TC45 | NOT_TESTED | CLI discovery from an installed package is pending. |
| TC46 | NOT_TESTED | Project creation from an installed package is pending. |
| TC47 | NOT_TESTED | Installed-app restart is pending. |
| TC48 | NOT_TESTED | Upgrade is not tested. |
| TC49 | NOT_TESTED | Uninstall is not tested. |
| TC50 | NOT_TESTED | Installed data-preservation behavior is not tested. |

## Desktop and performance observations

Windows UI Automation detected the native application window but exposed only the outer WebView pane, not its inner controls/text. A screenshot was captured at `docs/screenshots/main-workspace.png` using the isolated profile. The owner must inspect it visually; it was not sent to an AI model or visually interpreted here. Only the main workspace capture is available. Profile management, Codex conversation, Claude profile state, chat-history, and workspace-switch screenshots were not captured.

Process launch to top-level window: cold 234 ms; warm 128 ms. These timings do not measure first painted WebView content. MultiAI process RAM after launch was 23.1 MiB. A five-second idle sample recorded 0.053 CPU seconds on the cold run and 0.022 on the warm run. These process-only figures exclude WebView2 child processes. RAM during an agent request and aggregate WebView2 RAM were not measured.

## Installation and release package

The MSI (3,252,224 bytes) and NSIS setup (2,189,503 bytes) were rebuilt from the current source tree. The NSIS installer completed an isolated install, app launch, and uninstall. The non-elevated MSI isolated install returned exit code 1603, so MSI install/launch/uninstall remain unverified. Clean-machine, upgrade, and Windows Sandbox checks were not run. Both packages are unsigned. `src-tauri/target/release/release-0.2.0-1/SHA256SUMS.txt` verifies the MSI, NSIS, LICENSE, notices, npm SBOM, and Rust SBOM. Gitleaks 8.30.1 scanned the MSI and text files in the package directory without findings; it skipped the binary NSIS installer and installed app payload, so those binary files were not checked by Gitleaks.

## Security and release gates

Gitleaks 8.30.1 scanned the current Git history (14 commits) and current release directory with 0 findings; npm audit reported 0 vulnerabilities. A separate historical privacy issue remains: a development path containing a Windows user-profile segment exists at `6d6389e:src/App.jsx:75`. No credential was identified there. The path remains in public history and cannot be removed without a prohibited history rewrite. The owner has confirmed MIT rights for owner-authored source and project artwork. Do not push or publish while the historical privacy finding remains unresolved.

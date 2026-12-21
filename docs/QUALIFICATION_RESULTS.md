# Beta qualification results

Run date: 2026-12-21. Host: Windows x64, Node 24.22.1, npm 11.19.1, Rust 1.100.1. The profile data folder and demo project used for desktop checks were isolated under ignored build output. Codex prompts were text-only. No image was sent to a provider.

## Automated regression

| Check | Result |
| --- | --- |
| Fresh npm ci | PASS |
| npm audit | PASS — 0 vulnerabilities |
| npm run lint | PASS |
| Node tests | PASS — 7/7 |
| Rust tests | PASS — 12/12, including mock CLI process, cancellation race, and timeout |
| cargo fmt --check | PASS |
| cargo check | PASS |
| Frontend production build | PASS |
| Windows NSIS installer build | PASS — rebuilt after the cancellation fix |

These automated tests do not establish authenticated CLI E2E behavior.

## Requested test cases

| ID | Status | Evidence |
| --- | --- | --- |
| TC01 | PASS | Native MultiAI process created a top-level window in an isolated profile. |
| TC02 | PASS | Created an isolated demo workspace through the desktop UI. |
| TC03 | PASS | Selected the existing Codex profile in the app. |
| TC04 | PASS | The app displayed the installed, signed-in Codex CLI as ready. |
| TC05 | PASS | Sent one minimal text-only prompt through the app. |
| TC06 | PASS | The expected response text appeared in the app accessibility/text tree. |
| TC07 | PASS | A text-only follow-up in the same chat returned the expected response. |
| TC08 | PASS | Follow-up completed in the same app conversation with the native session retained. |
| TC09 | PASS | Clicked the desktop Stop agent control during the isolated Codex request; the request settled without returning the prompted response, the Stop control disappeared, and the app returned to idle. |
| TC10 | NOT_TESTED | Switching to a second project in the desktop UI was not completed. |
| TC11 | NOT_TESTED | Returning from a second project was not completed. |
| TC12 | PASS | Both response markers remained in the demo chat after app restart. |
| TC13 | PASS | The app was closed and relaunched in an isolated profile. |
| TC14 | PASS | After restart, the demo project, Codex ready status, and both chat responses were present. |
| TC15 | PASS | After app restart, prior demo history was visible and a text-only follow-up returned the expected marker through MultiAI. No session-reset warning was shown. |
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
| TC43 | PASS | Final NSIS installer completed a silent isolated install under the ignored build output. |
| TC44 | PASS | Installed app process remained alive during the isolated launch smoke check. |
| TC45 | NOT_TESTED | CLI discovery from an installed package is pending. |
| TC46 | NOT_TESTED | Project creation from an installed package is pending. |
| TC47 | NOT_TESTED | Installed-app restart is pending. |
| TC48 | NOT_TESTED | Upgrade is not tested. |
| TC49 | PASS | Isolated NSIS uninstaller returned success and removed the isolated install directory. |
| TC50 | NOT_TESTED | Installed data-preservation behavior is not tested. |

## Desktop and performance observations

Windows UI Automation detected the native application window and the app's accessible/text content during the Codex smoke run. The screenshot `docs/screenshots/main-workspace.png` was captured from an isolated demo profile; the owner must inspect it visually because it was not sent to an AI model or visually interpreted here. Only the main workspace capture is available. Profile management, Claude profile state, and workspace-switch screenshots were not captured.

Process launch to top-level window: cold 234 ms; warm 128 ms. These timings do not measure first painted WebView content. MultiAI process RAM after launch was 23.1 MiB. A five-second idle sample recorded 0.053 CPU seconds on the cold run and 0.022 on the warm run. These process-only figures exclude WebView2 child processes. RAM during an agent request and aggregate WebView2 RAM were not measured.

## Installation and release package

The final NSIS setup was rebuilt from the source containing the cancellation fix; isolated install, launch, and uninstall passed. The non-elevated MSI isolated install returned exit code 1603, so MSI is excluded from release. Clean-machine, upgrade, and Windows Sandbox checks were not run. The NSIS package is unsigned. Gitleaks 8.30.1 skips its compressed binary payload; source/build inputs and text release artifacts are scanned separately. Installer size and checksum are recorded in `SHA256SUMS.txt`.

## Security and release gates

Gitleaks 8.30.1 scanned available Git history and the current source tree with 0 credential findings; npm audit reported 0 vulnerabilities. A generic development placeholder path remains at `6d6389e:src/App.jsx`; the owner inspected it locally and accepted the risk. The owner confirmed MIT rights for owner-authored source and project artwork. No history rewrite was performed.

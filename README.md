# MultiAI

MultiAI is a local-first Windows desktop workspace for developers who switch between multiple projects and AI coding CLIs. It keeps project selection, agent profiles, and agent-specific conversation history in one app while letting Codex CLI and Claude Code manage their own authentication and native sessions. MultiAI is an independent community project and is not an official product of OpenAI, Anthropic, or another provider.

## Desktop preview

![MultiAI desktop workspace](docs/screenshots/main-workspace.png)

Captured from the Windows desktop application in an isolated smoke-test profile. The window launch was verified with Windows UI Automation; the WebView content was not visually inspected by the maintainer during this qualification.

## Current capabilities

- Windows x64 desktop application built with Tauri 2, React, and Rust.
- Local project list, workspace switching, bounded file explorer, and read-only text preview.
- Profiles for OpenAI Codex CLI and Anthropic Claude Code. Codex profiles can select CODEX_HOME; Claude Code uses its official local authentication and is supported in the desktop application.
- Agent selection, profile ordering, fallback after a CLI failure, and clear missing or unauthenticated CLI status.
- Project/profile-scoped chat history and separate native session IDs. Existing Codex profile and session formats remain readable.
- Optional MULTIAI.md checkpoint context in the selected project. Checkpoints are local project files and are sent only to the selected CLI when the user starts a request.
- Process cancellation, CLI version detection, native output parsing, and recovery-oriented errors.

## Verification status

- **Automated tests:** 7 Node state tests and 12 Rust tests pass, including mock process communication, session isolation, cancellation race handling, and timeout handling.
- **Live Codex in MultiAI:** text-only request and follow-up returned visible responses in the desktop app. A separate text-only request was stopped from the UI. After app restart, the demo history was visible and a follow-up returned the expected response without a session-reset warning. Multi-project switching remains unverified.
- **Live Claude:** pending owner login. The app does not ask users to paste credentials and does not bypass provider access controls.
- **NSIS installation:** isolated install, launch, and uninstall passed for the final build. MSI installation returned 1603 in the available non-elevated environment and is not included in this beta package. Clean-machine installation and upgrade are not verified.

See the qualification results in docs/QUALIFICATION_RESULTS.md for test-by-test status and limits.

## Platform and requirements

Windows x64 is the only configured and qualified target. The desktop app requires the Microsoft WebView2 runtime. Runtime requests require the selected CLI to be installed and authenticated using its provider's official flow. macOS and Linux are not verified.

## Install

**[Download MultiAI 0.2.0-1 Beta for Windows x64](https://github.com/2301NTTuan/multiple-ai/releases/download/v0.2.0-1/MultiAI_0.2.0-1_x64-setup.exe)**

See the [release page](https://github.com/2301NTTuan/multiple-ai/releases/tag/v0.2.0-1) for SHA256 checksums, license notices, and dependency SBOMs. The historical placeholder path in public Git history was reviewed and accepted by the owner. The NSIS installer is unsigned. MSI is not included because it did not pass installation qualification.

## Build from source

1. Install Node.js, npm, Rust stable, and the Windows C++ build tools.
2. Install WebView2 if the runtime is not already present.
3. Clone the repository and run npm ci.
4. Run npm run lint, npm test, and npm run build.
5. Run npm run desktop:build -- --bundles msi,nsis to create Windows installers.

## Privacy and security

MultiAI stores project/profile settings and visible chat history in local WebView storage, and native session IDs in the operating system app-data directory. The chosen CLI receives the prompt and can access the selected project according to that CLI's permissions and sandbox settings. CLI authentication remains with the official provider CLI. Provider configuration folders may contain secrets and must not be committed or shared. See docs/PRIVACY.md, SECURITY.md, and docs/SECURITY_AUDIT.md.

## Known limitations

- One active request at a time; concurrent sessions are not supported.
- One continuing native session per profile. Session resume is implemented but authenticated app-level resume has not been qualified in this release pass.
- Claude Code requires the desktop application; browser development mode supports Codex only. Authenticated Claude requests remain pending owner login.
- The project checkpoint is prompt-based; automatic quality and completeness of updates are not guaranteed.
- The initial beta is unsigned and clean-machine installation/upgrade remain unverified.
- MultiAI-authored source and branded artwork use MIT; third-party terms are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Contributing and roadmap

See CONTRIBUTING.md, CODE_OF_CONDUCT.md, ROADMAP.md, and docs/DEVELOPMENT.md.

## License

MultiAI-authored source and project artwork are licensed under the MIT License. Third-party packages and assets retain their own licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

# MultiAI

MultiAI is an early-stage Windows desktop workspace for local projects and multiple AI coding CLI profiles. It currently has native adapters for OpenAI Codex CLI and Anthropic Claude Code, with separate native session IDs and per-profile conversation history. MultiAI is an independent community project and is not affiliated with OpenAI, Anthropic, or other AI vendors.

## Verified capabilities

- Windows desktop application built with Tauri 2, React, and Rust.
- Local project list, project switching, file explorer, and read-only text preview.
- Codex CLI profiles selected by `CODEX_HOME`; configurable profile folders and CLI command.
- Claude Code profiles use Claude Code's official local authentication and are supported in the native desktop app. The optional browser development server remains Codex-only.
- Profile priority, immediate switching, and fallback after a CLI failure.
- Native session IDs persist per project, agent, and profile. Existing Codex session keys remain compatible; Claude sessions use a separate namespace.
- The local `MULTIAI.md` checkpoint is included as bounded context for the selected agent.
- Desktop process launch, output parsing, cancellation, CLI version detection, and error reporting are implemented.
- Chat and settings are stored in the app's local WebView storage.

Claude CLI installation and unauthenticated capabilities were checked, but live Claude request/resume remains pending owner login. Concurrent jobs are not supported or advertised.

## Platform and requirements

The supported and build-configured target is Windows x64. The desktop app uses the Microsoft WebView2 runtime. Users need Node.js/npm, Rust, and the Windows build tools to build from source. Runtime use requires the relevant CLI installed and authenticated through its official flow. No owner account or credentials are included.

## Install

No public release has been published yet. Build the installer from source using the instructions below. Do not install old locally generated artifacts from `src-tauri/target`.

## Build from source

1. Install a supported Node.js LTS release, Rust stable, and Windows C++ build tools.
2. Install WebView2 if the machine does not already have its runtime.
3. Clone this repository and run `npm ci`.
4. Run `npm run lint` and `npm run build`.
5. Run `npm run desktop:build` to create Windows installers under `src-tauri/target/release/bundle`.

## Basic use

Open the desktop app, add a project using its folder picker, add a Codex or Claude Code profile, then select it and send a prompt. Codex profile folders may contain authentication data and must remain private; Claude authentication remains managed by Claude Code. `MULTIAI.md` is created in the selected project on its first request and can be committed with that project. App session IDs are stored in the platform app-data directory.

## Privacy and security

Project files are available to the selected CLI in the local project working directory. Requests go to the provider authenticated by that CLI. MultiAI stores chat/history in local WebView storage and native session IDs in app data. The local checkpoint is shared with the selected agent as prompt context. See [Privacy](docs/PRIVACY.md) and [Security](SECURITY.md).

## Known limitations

- Windows x64 is the only target configured and inspected; macOS/Linux support is not verified.
- Claude Code was installed and its CLI/help capabilities were checked, but authenticated requests and resume remain pending owner login.
- Codex live request, resume, cancellation, and restart recovery still need desktop regression verification.
- The project checkpoint is a prompt-based workflow; automatic quality and completeness of its updates are not guaranteed.
- Seven Node state tests and eleven Rust tests pass, including Windows mock CLI process, cancellation, and timeout tests; authenticated live E2E coverage remains incomplete.
- No license has been added pending confirmation that the owner can license all authored and bundled material.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Read the [Code of Conduct](CODE_OF_CONDUCT.md) and [Security policy](SECURITY.md) before participating.

## Roadmap

See [ROADMAP.md](ROADMAP.md). Items there are proposals, not delivered features.

## License

No license is currently declared. All rights remain reserved unless the owner adds a license after confirming rights and compatibility.

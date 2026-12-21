# MultiAI

MultiAI is an early-stage Windows desktop workspace for managing local projects and multiple Codex CLI profiles. It gives developers one place to switch projects, keep per-project chat history, browse files, and continue Codex sessions. MultiAI is an independent community project and is not affiliated with OpenAI, Anthropic, or other AI vendors.

## Verified capabilities

- Windows desktop application built with Tauri 2, React, and Rust.
- Local project list, project switching, file explorer, and read-only text preview.
- Codex CLI profiles selected by `CODEX_HOME`; configurable profile folders and CLI command.
- Profile priority, immediate switching, and fallback after a CLI failure.
- The current implementation persists Codex session IDs per project and profile, and creates a `MULTIAI.md` project checkpoint. These recently added behaviors still need end-to-end verification with valid provider accounts.
- Chat and settings are stored in the app's local WebView storage.

Claude Code and other coding agents are not currently supported. Multi-project management is available; simultaneous agent jobs have not been verified and are not advertised as supported.

## Platform and requirements

The supported and build-configured target is Windows x64. The desktop app uses the Microsoft WebView2 runtime. Users need Node.js/npm, Rust, and the Windows build tools to build from source. Runtime use of Codex requires a compatible `codex` CLI, local profile configuration, and provider access configured by the user. No owner account or credentials are included.

## Install

No public release has been published yet. Build the installer from source using the instructions below. Do not install old locally generated artifacts from `src-tauri/target`.

## Build from source

1. Install a supported Node.js LTS release, Rust stable, and Windows C++ build tools.
2. Install WebView2 if the machine does not already have its runtime.
3. Clone this repository and run `npm ci`.
4. Run `npm run lint` and `npm run build`.
5. Run `npm run desktop:build` to create Windows installers under `src-tauri/target/release/bundle`.

## Basic use

Open the desktop app, add a project using its folder picker, configure a Codex profile folder and command, then select the profile and send a prompt. Profile folders may contain authentication data and must remain private. `MULTIAI.md` is created in the selected project on its first request and can be committed with that project. App session IDs are stored in the platform app-data directory.

## Privacy and security

Project files and provider credentials are read locally by the app and Codex CLI. Requests go to the provider configured in the selected Codex profile. MultiAI stores chat/history in local WebView storage and session IDs in app data. Do not share profile folders or app data. See [Privacy](docs/PRIVACY.md) and [Security](SECURITY.md).

## Known limitations

- Windows x64 is the only target configured and inspected; macOS/Linux support is not verified.
- Only Codex CLI is integrated.
- Session resume and fallback between provider-specific sessions need live provider testing.
- The project checkpoint is a prompt-based workflow; automatic quality and completeness of its updates are not guaranteed.
- No automated unit or integration test suite currently exists.
- No license has been added pending confirmation that the owner can license all authored and bundled material.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Read the [Code of Conduct](CODE_OF_CONDUCT.md) and [Security policy](SECURITY.md) before participating.

## Roadmap

See [ROADMAP.md](ROADMAP.md). Items there are proposals, not delivered features.

## License

No license is currently declared. All rights remain reserved unless the owner adds a license after confirming rights and compatibility.

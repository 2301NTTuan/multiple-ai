# Windows installation

MultiAI 0.2.0-1 Beta is published for Windows x64 at https://github.com/2301NTTuan/multiple-ai/releases/tag/v0.2.0-1. The owner confirmed MIT licensing for owner-authored source and project artwork and accepted the generic development placeholder in historical Git data.

## Candidate installers

The published NSIS installer was installed into an isolated directory, launched successfully, and uninstalled successfully. This did not use or modify the normal MultiAI user-data directory. Clean-machine installation and upgrade have not been tested. MSI is excluded after an installation error (1603) in the available non-elevated environment. The NSIS installer is unsigned; Windows may show the standard publisher warning.

Download the Windows x64 NSIS setup package from the release page and verify it with the adjacent SHA256SUMS.txt file.

## Requirements

- Windows 10 or 11 x64 with Microsoft WebView2 Runtime.
- Codex CLI and/or Claude Code installed separately from the provider's official distribution.
- Authentication completed in each CLI's supported flow. MultiAI does not install agents or handle account credentials.

Claude Code may be installed in the standard per-user .local/bin directory; MultiAI checks the command on PATH and that standard location.

## Build locally

Install Node.js/npm, Rust stable, and Windows C++ build tools, then run npm ci and npm run desktop:build -- --bundles msi,nsis.

The resulting packages are under src-tauri/target/release/bundle. They are local build outputs and are not signed or a substitute for a published release.

## Data

Settings and chat history are kept in local WebView storage; native session IDs are stored in the OS application data directory. NSIS uninstall was exercised only against the isolated smoke-test install. Data preservation across an upgrade/uninstall has not been qualified. Back up projects and provider configuration independently.

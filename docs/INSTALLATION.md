# Windows installation

The candidate beta is version 0.2.0-1 for Windows x64. Publication remains blocked by the historical local development path in public Git history. The owner has confirmed MIT licensing for owner-owned source and project artwork. Do not download or install a local target build as a public release.

## Candidate installers

The local NSIS candidate was installed into an isolated directory under ignored build output, launched successfully, and uninstalled successfully. This did not use or modify the normal MultiAI user-data directory. Clean-machine installation, upgrade, and MSI installation have not been tested. The final MSI and NSIS files are unsigned; Windows may show the standard publisher warning.

Once an approved beta release is published, download the Windows x64 MSI or NSIS setup package from its GitHub Releases page and verify it with the adjacent SHA256SUMS.txt file.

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

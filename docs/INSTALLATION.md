# Installation

There is no verified public installer yet. Build locally with `npm ci` and `npm run desktop:build` on Windows x64 after installing Node.js, Rust stable, Windows C++ build tools, and WebView2. Resulting MSI/NSIS artifacts are in `src-tauri/target/release/bundle`.

For agent use, install Codex CLI and/or Claude Code separately from the provider's official distribution and complete authentication in that CLI. MultiAI does not install agents or manage credentials. Claude Code's current native Windows installer may place `claude.exe` in the user-local `.local/bin` directory; MultiAI checks PATH and that standard per-user location.

A clean-machine install, upgrade, and uninstall have not been verified. Do not treat artifacts built on a maintainer workstation as a published release.

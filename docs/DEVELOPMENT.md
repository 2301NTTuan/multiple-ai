# Development

Install Node.js/npm, Rust stable, and Windows build tools. Run `npm ci`, `npm run lint`, `npm test`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo check --manifest-path src-tauri/Cargo.toml`, and `npm run build`. Start the desktop development app with `npm run dev:desktop`; package with `npm run desktop:build`.

The Node suite covers project creation, profile migration/selection, profile-scoped chat persistence, legacy chat recovery, and priority reordering. The Rust suite covers adapter arguments/output, profile migration, auth-state classification, session isolation/persistence, mock process launch, and Windows cancellation and timeout handling. It does not replace authenticated provider E2E checks.

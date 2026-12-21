# Development

Install Node.js/npm, Rust stable, and Windows build tools. Run `npm ci`, `npm run lint`, and `npm run build`. Start the desktop development app with `npm run dev:desktop`; package with `npm run desktop:build`. Rust dependency checks can be run using `cargo check --manifest-path src-tauri/Cargo.toml`.

No dedicated test suite or formatter/type-check script is currently configured. Do not infer test coverage from lint/build success.

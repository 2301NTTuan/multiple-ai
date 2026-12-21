# Architecture

MultiAI is a Tauri 2 desktop shell with a React/Vite frontend and Rust command layer. The frontend stores project/provider settings and visible chat history in WebView local storage. Native directory selection comes from the Tauri dialog plugin.

The Rust command enumerates a bounded project tree and reads text previews. A small agent adapter dispatches each profile to Codex CLI or Claude Code. Codex uses its native `exec --json` and `exec resume` flow and gets the selected profile through `CODEX_HOME`; Claude Code uses `--print --output-format json` and native `--resume`, retaining its own official authentication/configuration. Both run with the workspace as their working directory.

Enabled profiles are tried in priority order. The persistent session JSON remains a map of strings: Codex keeps its legacy project-path/profile key, while Claude gets a `claude:` namespaced key. This lets old Codex session IDs remain readable and prevents native session mixing. WebView chat history is now keyed by project and profile; legacy project-only history remains readable for Codex. `MULTIAI.md` is created/read in the project folder and added as bounded prompt context.

Process execution is synchronous per request with a five-minute watchdog. A process registry exposes cancellation for the active native child (Windows uses `taskkill /T`; other platforms send `TERM`). This is single active request behavior, not concurrent job scheduling. CLI detection runs `--version` and the official auth-status command; the UI receives only a signed-in boolean. The Node local API used for browser development remains Codex-only.

## Trust boundaries

Provider config folders can contain credentials. The child CLI receives the selected config through `CODEX_HOME`; project access follows Codex CLI sandbox settings. Session identifiers and chat history are local data. Logs and diagnostics should not include provider contents or tokens.

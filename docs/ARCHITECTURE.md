# Architecture

MultiAI is a Tauri 2 desktop shell with a React/Vite frontend and Rust command layer. The frontend stores project/provider settings and visible chat history in WebView local storage. Native directory selection comes from the Tauri dialog plugin.

The Rust command enumerates a bounded project tree and reads text previews. Chat execution resolves a configured Codex CLI command, sets `CODEX_HOME` to the selected profile folder, and launches it with the project as its working directory. Enabled profiles are tried in priority order. Session IDs are stored in Tauri app data keyed by canonical project path and provider ID. `MULTIAI.md` is created/read in the project folder and included as a bounded checkpoint in prompts.

There is also a Node local API implementation for web development. The desktop path invokes Rust directly. Neither Claude Code nor a general agent protocol adapter is implemented. Provider processes are currently synchronous from the app's perspective, so simultaneous jobs have not been demonstrated.

## Trust boundaries

Provider config folders can contain credentials. The child CLI receives the selected config through `CODEX_HOME`; project access follows Codex CLI sandbox settings. Session identifiers and chat history are local data. Logs and diagnostics should not include provider contents or tokens.

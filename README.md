# MultiAI

MultiAI is a local Windows desktop workspace for projects and multiple Codex CLI profiles. The Tauri app uses the system WebView2 runtime and does not start a browser or a local web API server.

## Run in development

```powershell
npm install
npm run dev:desktop
```

## Build the Windows app

```powershell
npm run desktop:build
```

Installers are written to `src-tauri/target/release/bundle`.

## Current features

- Keep multiple local project folders and separate chat history by project.
- Browse project files and open a read-only text preview.
- Start with the OpenAI, Business, Xingchi, and OpenMinds Codex profiles, using their matching `~/.codex-*` folders.
- Add extra Codex CLI profiles by pointing to folders containing their config and credentials.
- Reorder or disable profiles, switch immediately, and fall back to another enabled profile after a CLI failure.
- Keep app settings and chat history in local WebView storage.

The current CLI adapter runs Codex with the selected folder as `CODEX_HOME`. Other providers and simultaneous jobs across projects are not implemented yet.

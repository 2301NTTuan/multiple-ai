# Switchboard

Local workspace prototype for managing projects and switching between Codex CLI profiles.

## Run locally

```sh
npm install
npm run dev
```

The command starts the Vite UI and a local API service on `127.0.0.1:4317`. Add each Codex profile using the folder that contains its config and credentials. Switchboard passes that folder to Codex through `CODEX_HOME` and runs prompts with the selected project's folder as the working directory.

## Current behavior

- Switch between local project folders and keep a separate conversation for each project.
- Add multiple Codex CLI profiles, reorder or disable profiles, and switch profiles immediately.
- If the selected profile cannot answer, try the following enabled profiles in priority order.
- Keep UI state and conversations in the browser's local storage.

This first integration supports Codex CLI profiles. Other CLI and direct API adapters, file browsing, and true simultaneous project jobs still need implementation. The included projects and profiles are sample UI data; replace their paths with folders that exist on your machine.

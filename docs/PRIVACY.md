# Privacy

MultiAI is designed to run locally. Project files are accessed by the desktop app and configured Codex CLI. Prompts and code are sent to the provider associated with the selected Codex profile according to that provider's service and configuration.

The frontend stores settings and visible chat messages in local WebView storage. The desktop backend stores Codex session IDs in the operating system app-data directory. A `MULTIAI.md` checkpoint is written into each project on first chat use and may be committed with the project. Provider config folders can contain credentials; keep them outside public repositories and backups you do not control.

No telemetry service is intentionally configured in this repository. Third-party runtime behavior and provider data handling are governed by their own policies. This privacy description should be revisited before a public binary release.

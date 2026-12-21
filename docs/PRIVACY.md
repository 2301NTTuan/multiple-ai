# Privacy

MultiAI is designed to run locally. Project files are accessed by the desktop app and selected agent CLI. Prompts, bounded `MULTIAI.md` checkpoint content, and code that the agent reads are sent to the provider associated with the selected profile according to that provider's service and configuration.

The frontend stores settings and visible chat messages in local WebView storage, separated by project and profile. The desktop backend stores native session IDs in the operating system app-data directory, with separate Codex and Claude keys. A `MULTIAI.md` checkpoint is written into each project on first chat use and may be committed with the project; it is shared as prompt context with whichever agent you select. Codex profile folders can contain credentials; keep them outside public repositories and backups you do not control. Claude authentication is managed by Claude Code. MultiAI does not read/export credentials or log request bodies.

No telemetry service is intentionally configured in this repository. Third-party runtime behavior and provider data handling are governed by their own policies. This privacy description should be revisited before a public binary release.

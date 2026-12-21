# Troubleshooting

- **CLI not found:** install Codex CLI or Claude Code from the provider's official distribution. MultiAI checks PATH and the standard Claude per-user install location; custom commands can be entered in the profile.
- **Profile unavailable:** Codex requires a valid selected config folder and Codex authentication. Claude Code uses its own official login/configuration. MultiAI does not inspect credentials or restore expired quota.
- **403/quota error:** this is returned by the configured provider; switch to another enabled profile or wait for its stated reset.
- **Resume fails:** a session is isolated by project, agent, and profile. A fresh session can use `MULTIAI.md` as a checkpoint. Native Claude resume and Codex resume still need authenticated live validation.
- **Claude says authentication is needed:** sign in using Claude Code's own official CLI flow; MultiAI never performs login for you.
- **Agent takes too long:** the native process is stopped after five minutes and reports a timeout. Use Stop to cancel sooner; a cancelled request does not start fallback.
- **Folder picker or app startup problem:** update WebView2 and reinstall from a trusted build. Capture redacted error text without including config files or tokens.

# Troubleshooting

- **CLI not found:** install the Codex CLI and configure its command name or executable path in the provider.
- **Profile unavailable:** check that the selected config folder exists and that Codex is authenticated there. MultiAI cannot restore expired provider quota.
- **403/quota error:** this is returned by the configured provider; switch to another enabled profile or wait for its stated reset.
- **Resume fails:** a session is isolated by project and profile. A fresh profile session can use `MULTIAI.md` as a checkpoint. This behavior needs broader live-provider validation.
- **Folder picker or app startup problem:** update WebView2 and reinstall from a trusted build. Capture redacted error text without including config files or tokens.

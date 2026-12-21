# Beta release qualification

Target version: `0.2.0-1` (Windows x64 beta). The owner accepted the generic placeholder path in commit `6d6389e`; no history rewrite was performed. The owner has confirmed MIT rights for owner-authored source and project artwork.

The final NSIS package was rebuilt after the cancellation-race fix and passed isolated install, launch, and uninstall. The MSI non-elevated install returned exit code 1603 and is excluded from the beta assets. Gitleaks skips the compressed NSIS binary payload; the app source and package inputs are scanned separately. Clean-machine installation, upgrade, and authenticated Claude E2E remain unverified. Live Codex cancellation passed through the desktop Stop control. Build outputs and test data are ignored and must not be committed.

Publish only as a GitHub pre-release. Include the qualified Windows x64 NSIS installer, `SHA256SUMS.txt`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, and the npm and Cargo CycloneDX SBOMs. State that the installer is unsigned and MSI installation was not qualified. Do not label this beta production-ready.

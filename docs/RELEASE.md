# Beta release qualification

Version `0.2.0-1` was published as a GitHub pre-release on December 21, 2026. Tag `v0.2.0-1` points to commit `b154287754f4eda626ce319af75908e207015e15`. The owner accepted the generic placeholder path in commit `6d6389e`; no history rewrite was performed. The owner has confirmed MIT rights for owner-authored source and project artwork.

The final NSIS package was rebuilt after the cancellation-race fix and passed isolated install, launch, and uninstall. The MSI non-elevated install returned exit code 1603 and is excluded from the beta assets. Gitleaks skips the compressed NSIS binary payload; the app source and package inputs are scanned separately. Clean-machine installation, upgrade, and authenticated Claude E2E remain unverified. Live Codex cancellation passed through the desktop Stop control. Build outputs and test data are ignored and must not be committed.

The public release is https://github.com/2301NTTuan/multiple-ai/releases/tag/v0.2.0-1. It contains the qualified Windows x64 NSIS installer, `SHA256SUMS.txt`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, and npm and Cargo CycloneDX SBOMs. The installer is unsigned; MSI installation was not qualified. This beta is not production-ready.

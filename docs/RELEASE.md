# Initial public release checklist

Status: **prepared locally, not published**. Source version is `0.2.0-1` (SemVer prerelease; Beta 1). Windows x64 MSI and NSIS installers were rebuilt from the current working tree. Local artifact directory: `src-tauri/target/release/release-0.2.0-1/`; checksums are in `SHA256SUMS.txt`. Gitleaks found no secrets in the bundle.

This is not a cleared public release: clean-machine installation and upgrade are not tested, authenticated agent E2E is incomplete, owner licensing confirmation is pending, and an owner-specific UI demo name/path remains in existing public Git history. Build artifacts are ignored and are not committed. Rebuild from the final reviewed commit before publishing; this working-tree build must not be claimed as built from a committed source revision.

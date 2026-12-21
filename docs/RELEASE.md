# Beta release qualification

Target version: `0.2.0-1` (Windows x64 beta). **Release status: BLOCKED.** The public history contains a development path with a Windows user-profile segment at `6d6389e:src/App.jsx:75`. The owner has confirmed MIT rights for owner-authored source and project artwork. History rewrite and force push remain prohibited.

The current MSI and NSIS packages were rebuilt from the qualified working tree. Local package copies, the MIT license, third-party notices, and npm/Cargo CycloneDX SBOMs are in the ignored `src-tauri/target/release/release-0.2.0-1/` directory with `SHA256SUMS.txt`. Gitleaks scanned both installers and found no leaks. The NSIS package installed, launched, and uninstalled in an isolated target. The MSI non-elevated isolated install returned exit code 1603. Clean-machine installation, upgrade, and authenticated desktop E2E are not verified. Build outputs and test data are ignored and must not be committed.

If the blockers are resolved, publish only as a GitHub pre-release. Include the Windows x64 MSI and NSIS installer, `SHA256SUMS.txt`, `THIRD_PARTY_NOTICES.md`, and a CycloneDX SBOM generated from the exact npm and Cargo dependency locks. State that installers are unsigned if signing is absent. Do not label this beta production-ready.

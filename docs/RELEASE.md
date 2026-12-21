# Beta release qualification

Target version: `0.2.0-1` (Windows x64 beta). **Release status: BLOCKED.** The public history contains a local path with a Windows user-profile segment at `6d6389e:src/App.jsx:75`, and owner confirmation of MIT rights is pending. No history rewrite or push is authorized under the current constraints.

The local MSI and NSIS packages currently present under `src-tauri/target/release/bundle/` were built from the pre-qualification source. Rebuild after the final documentation commit and scan the exact artifacts before considering publication. Build outputs and test data are ignored and must not be committed. Clean-machine installation, upgrade, and authenticated desktop E2E are not verified.

If the blockers are resolved, publish only as a GitHub pre-release. Include the Windows x64 MSI and NSIS installer, `SHA256SUMS.txt`, `THIRD_PARTY_NOTICES.md`, and a CycloneDX SBOM generated from the exact npm and Cargo dependency locks. State that installers are unsigned if signing is absent. Do not label this beta production-ready.

# License compatibility review

Status: **OWNER CONFIRMED** for owner-authored source and project artwork. The repository's `LICENSE` applies MIT terms to those project-owned materials. It does not relicense third-party components.

## Reviewed components

- **Application source:** React/JavaScript and Rust application source is owner-authored, with AI coding assistance. The owner confirmed authority to license the project-owned source under MIT.
- **JavaScript dependencies:** versions and metadata are locked in `package-lock.json`. Direct runtime packages include Tauri APIs, React, and Lucide React. Their package metadata declares permissive MIT, Apache-2.0, or ISC terms. Development tools also remain under their own upstream licenses.
- **Rust dependencies:** the locked graph is recorded in `src-tauri/Cargo.lock`; package license expressions are captured in the release CycloneDX SBOM. Cargo metadata declares MIT for the application crate.
- **Icons and artwork:** the MultiAI branded Tauri icon set and `public/favicon.svg` are project artwork covered by the owner confirmation. The unreferenced `public/icons.svg` social-mark sprite had no recorded provenance and has been removed. Unused scaffold artwork and `src/assets/hero.png` were removed from the current tree; their historical copies remain governed by the public-history constraint documented in `docs/SECURITY_AUDIT.md`. Lucide React's ISC and Feather-derived MIT notices remain in `THIRD_PARTY_NOTICES.md`.
- **Fonts:** no separately bundled font files were found. The interface uses system font stacks.
- **Redistributed components:** no provider CLI executable is intentionally bundled. Tauri and other compiled dependencies remain subject to their upstream notices. Final installer contents need the same post-build scan and package inspection.

## Compatibility and decision

The MIT license covers original MultiAI source and project-owned artwork. Third-party packages retain their upstream licenses; the final CycloneDX SBOM records resolved package license expressions.

No unresolved ownership question remains for the owner-authored source or branded artwork covered by the owner's confirmation.

# Licensing review

Status: **PENDING_OWNER_CONFIRMATION**. No license is granted by this report or `LICENSE.draft`.

## Components reviewed

- **Owner-authored application source:** React/JavaScript and Rust files are maintained in this repository. The owner must confirm they hold the rights to license all contributions under MIT and have permission from any other contributors.
- **Third-party dependencies:** JavaScript packages are pinned by `package-lock.json`; Rust packages are pinned by `src-tauri/Cargo.lock`. Their upstream licenses remain in force. The current `THIRD_PARTY_NOTICES.md` is an inventory warning, not a complete generated notice/SBOM. A release must generate and review notices from the exact dependency graph.
- **Icons and assets:** Lucide React is a third-party icon package. Tauri icon files, `src/assets/hero.png`, and the Vite/React sample SVGs are present. Ownership/source and redistribution rights for the raster artwork and bundled icons are not established by repository evidence. The sample assets should be removed if unused or documented with their source/license before distribution.
- **Copied/bundled executables:** No agent CLI executable is intentionally bundled. Release bundles still require inspection.
- **Unknown ownership:** The app icon/raster assets and any unrecorded contributions must be confirmed.

## MIT assessment

MIT is compatible with the project's permissively licensed dependency ecosystem in principle, but dependency compatibility does not establish ownership of this repository's source or artwork. The owner must confirm rights and fill in the copyright holder and year in `LICENSE.draft`. Until then, do not rename the draft to `LICENSE`, advertise an MIT license, or publish a source/binary release as MIT-licensed.

# License compatibility review

Status: **PENDING_OWNER_CONFIRMATION**. `LICENSE.draft` is not a license grant. Do not describe this repository as MIT-licensed until the owner confirms rights and supplies the copyright line.

## Reviewed components

- **Application source:** the React/JavaScript and Rust application files appear to be project-authored. The owner must confirm authority to license all source contributions under MIT and that no unrecorded contributor rights are present.
- **JavaScript dependencies:** versions and metadata are locked in `package-lock.json`. Direct runtime packages include Tauri APIs, React, and Lucide React. Their package metadata declares permissive MIT, Apache-2.0, or ISC terms. Development tools also remain under their own upstream licenses.
- **Rust dependencies:** the locked graph in `src-tauri/Cargo.lock` contains 386 packages including the application crate. Cargo metadata reported a license expression for every registry package; the application crate itself has no declared license. The final SBOM records the resolved graph and package license expressions.
- **Icons and raster assets:** `src-tauri/icons/*` are MultiAI branded application artwork and appear to be project-specific. The owner must confirm their rights along with the source. Lucide React icons are third-party ISC-licensed assets included in the frontend bundle and must retain the ISC notice. Unused Vite/React scaffold artwork and `src/assets/hero.png` had no provenance recorded and were removed from the current tree; their old history remains subject to the repository's history constraints.
- **Fonts:** no separately bundled font files were found. The interface uses system font stacks.
- **Redistributed components:** no provider CLI executable is intentionally bundled. Tauri and other compiled dependencies remain subject to their upstream notices. Final installer contents need the same post-build scan and package inspection.

## Compatibility and decision

MIT can be used for owner-authored application code after the owner confirms rights. It cannot replace third-party licenses for Lucide, Tauri, or other dependencies. No MIT license has been granted and the beta release is blocked until the owner confirms source and branded icon rights.

The owner confirmation required is: **Do you hold the rights to license all project-authored source and the MultiAI branded icons under MIT, with no other contributor whose permission is missing?** The final `LICENSE` must use the owner's chosen public copyright holder and year after confirmation.

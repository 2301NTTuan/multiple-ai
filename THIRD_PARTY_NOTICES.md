# Third-party notices

MultiAI's original application source and branded artwork are licensed under the MIT License. Third-party components retain their upstream licenses; the project license does not replace them. Resolved versions and license expressions are recorded in the CycloneDX SBOM generated for the beta package and in `package-lock.json` / `src-tauri/Cargo.lock`.

## Frontend runtime packages

- `@tauri-apps/api` 2.13.0 — Apache-2.0 OR MIT.
- `@tauri-apps/plugin-dialog` 2.9.0 — MIT OR Apache-2.0.
- `lucide-react` 1.94.0 — ISC; the package also identifies certain icons derived from Feather under MIT.
- `react` and `react-dom` 19.3.1 — MIT.

## Lucide React notice

The package ships with these required notices:

ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

Lucide reports that the following icons are derived from Feather: airplay,
alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle,
arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left,
arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right,
arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left,
chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right,
chevrons-up, circle, clipboard, clock, code, columns, command, compass,
corner-down-left, corner-down-right, corner-left-down, corner-left-up,
corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair,
database, divide-circle, divide-square, dollar-sign, download, external-link,
feather, frown, hash, headphones, help-circle, info, italic, key, layout,
life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize,
minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal,
more-vertical, move, music, navigation-2, navigation, octagon, pause-circle,
percent, plus-circle, plus-square, plus, power, radio, rss, search, server,
share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet,
target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle,
x-octagon, x-square, x, zoom-in, and zoom-out.

The Feather-derived icons are available under the MIT License:

Copyright (c) 2013-present Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Rust dependencies

The direct runtime crates `base64` 0.22.1, `serde` 1.0.230, `serde_json` 1.0.157,
`tauri` 2.13.1, and `tauri-plugin-dialog` 2.9.0 declare MIT OR Apache-2.0
licenses. The build crate `tauri-build` 2.8.1 declares Apache-2.0 OR MIT. The full
resolved Rust dependency graph and all package license expressions are listed in
the release SBOM. Build-time dependencies are identified there as part of the
locked graph; the application does not distribute their source separately.

## Artwork and platform components

The MultiAI application icon files and `public/favicon.svg` are project-branded
artwork covered by the owner's MIT grant. `public/icons.svg` contained unused
social platform marks with no recorded source or redistribution license; it is
not referenced by the application and has been removed. Unused scaffold artwork
with unknown provenance was also removed from the current source tree.
Microsoft's WebView2 runtime is a system prerequisite and is not bundled by this
release.

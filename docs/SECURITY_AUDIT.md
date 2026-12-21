# Security and privacy audit snapshot

Checked 2026-12-21 against the current working tree, tracked files, available Git refs/history, dependency audit, and current release/build inputs. Gitleaks 8.30.1 scanned the Git repository and current tree with redaction enabled: **0 findings**. `npm audit` reported **0 vulnerabilities** after a fresh `npm ci`. This does not guarantee future revisions or provider/CLI security.

| Finding | Severity | Status | Evidence / handling |
| --- | --- | --- | --- |
| Credential patterns in scanned repository/history | High | FIXED (no findings) | Gitleaks scanned 10 commits and the current tree; no secret findings. Values were not emitted. |
| Owner-specific UI demo identity and local project path in earlier public source | Moderate privacy | BLOCKED | Removed from the current source. Existing public Git commit history still contains the old demo strings; history was not rewritten under the owner directive. No credential was found in this item. |
| Claude/Codex CLI account data | High | ACCEPTED | MultiAI uses official CLI status/auth flows and returns only a boolean state. CLI profiles remain local; no account output or credentials are stored by the app. |
| WebView content security policy unset | Moderate | FIXED | Added an explicit production CSP in `src-tauri/tauri.conf.json`; desktop startup still needs visual smoke testing. |
| Dependency license notices and bundled artwork rights | Moderate | BLOCKED | See [Licensing review](LICENSING_REVIEW.md); exact release SBOM/notices and owner rights confirmation are still needed. |
| npm dependency vulnerabilities | Moderate | FIXED (current lockfile) | Fresh install audit reported 0 vulnerabilities. Re-run before release. |

Build artifacts are not release-cleared until they are built from the final committed source and scanned. This snapshot is not a claim that the public Git history contains no personal information: the historical UI demo identity/path remains in the public history and cannot be removed without an owner-approved history rewrite, which is prohibited in the current task.

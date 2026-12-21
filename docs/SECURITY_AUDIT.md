# Security and privacy qualification

Snapshot date: 2026-12-21. Scope: current working tree, all 13 locally available commits and refs, npm dependency audit, previously built Windows installers, and the historical match in commit `6d6389e`.

## Results

| Area | Result | Evidence and handling |
| --- | --- | --- |
| Credential scan | PASS | Gitleaks 8.30.1 scanned all 13 available commits and the current tree with redaction enabled. It reported 0 findings. No secret values were emitted. |
| npm vulnerabilities | PASS | `npm ci` completed and `npm audit` reported 0 vulnerabilities. |
| Current installer scan | PASS for the previously built local packages | Gitleaks reported 0 findings in the MSI and NSIS files. Re-scan final artifacts after the final source commit. |
| Public Git history privacy | BLOCKED | Commit `6d6389e` contains one development path in `src/App.jsx:75` that includes a Windows user-profile segment. This is personal path data, not an authentication credential. The path remains in public history. History rewriting and force push are prohibited by the current owner directive. |
| Git author metadata | ACCEPTED AS PUBLIC METADATA | The commit author identity is ordinary Git attribution, not a credential. This finding is separate from the user-profile path above. |
| Current source paths | PASS | No owner profile path was found in current tracked source outside the historical commit. |
| Provider account data | ACCEPTED | MultiAI invokes official CLI status/authentication flows and does not store CLI auth output or credentials. Users must keep provider configuration directories private. |
| Release visibility | BLOCKED | Do not push or publish a beta release while the historical personal path remains unresolved. Do not rewrite history without an explicit change to the current constraint. |

## Required owner action

The historical match identifies a local Windows user-profile path. Its value is intentionally omitted here. Gitleaks did not classify it as a credential. The owner must decide how to resolve public-history privacy under the no-rewrite constraint. Until resolved, public release remains blocked. No history was changed by this audit.

## Scope limits

This scan does not establish that provider CLIs or their authenticated accounts are secure. It also does not replace a review of future commits. The exact final installers must be scanned after the final build.

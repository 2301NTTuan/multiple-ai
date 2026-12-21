# Security and privacy qualification

Snapshot date: 2026-12-21. Scope: current working tree, locally available commits and refs, npm dependency audit, final NSIS installer, and the historical match in commit `6d6389e`.

## Results

| Area | Result | Evidence and handling |
| --- | --- | --- |
| Credential scan | PASS | Gitleaks 8.30.1 scanned the available Git history and current tree with redaction enabled. It reported 0 credential findings. No secret values were emitted. |
| npm vulnerabilities | PASS | `npm ci` completed and `npm audit` reported 0 vulnerabilities. |
| Current installer scan | ACCEPTED LIMITATION | Gitleaks reports no findings in text artifacts, but skips the compressed NSIS binary payload. The installer was isolated-installed and its installed files were checked against the build output; Gitleaks results alone are not claimed as proof of binary payload safety. The MSI is excluded because it did not pass installation qualification. |
| Public Git history privacy | ACCEPTED LIMITATION | Commit `6d6389e` contains a development placeholder path in `src/App.jsx`. The owner inspected it locally and explicitly accepted keeping the existing history. It contains no actual Windows username or credential. No history was rewritten. |
| Git author metadata | ACCEPTED AS PUBLIC METADATA | The commit author identity is ordinary Git attribution, not a credential. This finding is separate from the user-profile path above. |
| Current source paths | PASS | No owner profile path was found in current tracked source outside the historical commit. |
| Provider account data | ACCEPTED | MultiAI invokes official CLI status/authentication flows and does not store CLI auth output or credentials. Users must keep provider configuration directories private. |
| Release visibility | ACCEPTED LIMITATION | The owner accepted this specific historical placeholder path for public release. The decision does not cover any future finding. No rewrite or force push was performed. |

## Required owner action

The historical match is a generic development placeholder using the `you` segment, not the owner's real profile name. The owner viewed the exact match in the local terminal and accepted the limited privacy risk on 2026-12-21. The value is omitted from this public report.

## Scope limits

This scan does not establish that provider CLIs or their authenticated accounts are secure. It also does not replace a review of future commits. Final release files must be rechecked before publication.

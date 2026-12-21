# Changelog

All notable changes are recorded here. Versions and release dates are not assigned until a tagged release is prepared.

## Unreleased

## 0.2.0-1 (Beta 1; prepared 2026-12-21, not published)

- Prepare initial open-source documentation and community contribution files.
- Add per-project, per-profile Codex session resume and `MULTIAI.md` checkpoint handling; end-to-end verification remains pending.
- Add separate Codex CLI and Claude Code adapters, native session namespaces, CLI version detection, and process cancellation.
- Stop hung native agent processes after five minutes and report timeout errors.
- Preserve legacy Codex profile/session storage while adding profile-scoped chat history.
- Add Rust automated regression tests for legacy profile parsing, adapter arguments/output, session isolation, and persistence.

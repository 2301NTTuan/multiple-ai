# Claude for Open Source application draft

Snapshot date: 2026-12-21. This is a draft, not an application submission. Refresh GitHub activity and verify the official eligibility page before applying.

## Project overview

MultiAI is an early-stage Windows desktop workspace for developers who move among local projects and AI coding command-line tools. It brings project switching, profile selection, profile priority, and agent-specific session history into one local desktop application. It currently implements adapters for OpenAI Codex CLI and Anthropic Claude Code, using each CLI's official local authentication and native session handling. MultiAI is an independent community project and is not an official product of OpenAI or Anthropic.

## Verified features and reach

Implemented features include the Tauri/React desktop interface, local project selection, bounded file browsing and read-only preview, Codex and Claude Code profiles, agent selection, priority/fallback, cancellation, per-project/profile chat persistence, separate native session identifiers, and optional MULTIAI.md project context.

Automated verification: 7 Node tests and 11 Rust tests pass. These cover legacy profile handling, project/profile selection, session isolation, adapter arguments and output parsing, persistence, mock process communication, timeout, and cancellation. They are not authenticated CLI E2E tests.

Desktop launch was observed in an isolated Windows profile. Codex desktop request/continuation and authenticated Claude Code E2E remain pending. Claude CLI authentication was not initiated. MSI and NSIS candidate builds are local and have not been published.

Public GitHub API snapshot: 0 stars, 0 forks, 0 open issues, 0 releases, 0 release downloads, 0 pull requests, and 1 listed contributor (the owner; no external contribution claimed). No verified user or dependent-project count is available.

## Roadmap

Resolve the public-history privacy issue and confirm source/artwork licensing; qualify the desktop flows with real authenticated CLIs; verify isolated and clean-machine installation; improve failure recovery and automated coverage; then invite community feedback and contributions. Cross-platform support is an investigation, not a current feature.

## Draft application answers

### A. Tell us about the project's reach and impact

MultiAI is an early-stage desktop project for developers who work across several local projects and AI coding command-line tools. It addresses a practical workflow problem: switching between projects and agent sessions while keeping each agent's native session separate. The Windows desktop app currently implements Codex CLI and Claude Code adapters, project/profile-scoped history, profile priority, and local workspace management. As of December 21, 2026, the public repository has 0 stars, 0 forks, 0 releases, no release downloads, no pull requests, and one listed contributor, the owner. I do not have verified user or dependent-project metrics, so I am not claiming adoption or ecosystem dependency. The project is being prepared for transparent community development, and I would welcome an exception review based on its practical workflow gap and open-source roadmap.

### B. How will you use the subscription for your project?

I would use Claude to maintain and review the open-source codebase, improve the Claude Code adapter, investigate compatibility issues reported by users, design and expand regression coverage, improve documentation, and review community contributions. I would keep automated test results distinct from authenticated live E2E results and preserve separate native sessions for each agent. Cross-platform support is a future investigation, not a delivered capability. MultiAI does not require a Claude subscription at runtime and is not an Anthropic product.

### C. Other info

MultiAI is a local-first Windows beta candidate that supports Codex CLI and Claude Code through their official command-line authentication flows. The current automated suite has 7 Node tests and 11 Rust tests. Authenticated desktop E2E, clean-machine installation, and public beta distribution remain pending. The GitHub repository is public, but no release or adoption metrics are available. I am seeking an exception review because the project is early-stage and does not currently meet the program's published dependency, contribution, or project-impact thresholds. I will submit only after resolving the repository privacy blocker and confirming the project and branded icon licensing rights.

## Eligibility review

The official program page currently describes maintainers with 500 dependent repositories, 100 dependent packages, or 200,000 combined monthly downloads; recognized core contributors; contributors with 100 merged PRs to repositories they do not own in the prior year; community builders with 20 unique external contributors; and repositories with an OpenSSF criticality score of at least 0.4. It invites applicants who do not fit to apply if the ecosystem quietly depends on their project. MultiAI has no evidence for those thresholds and should be presented as an exception request, not as meeting the standard criteria. Recheck the official page on the day of submission.

Official program page: https://claude.com/contact-sales/claude-for-oss

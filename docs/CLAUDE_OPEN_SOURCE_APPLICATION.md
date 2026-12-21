# Claude for Open Source application draft

Snapshot date: 2026-12-21. This is a draft, not an application submission. Refresh GitHub activity and verify the official eligibility page before applying.

## Project overview

MultiAI is an early-stage Windows desktop workspace for developers who move among local projects and AI coding command-line tools. It brings project switching, profile selection, profile priority, and agent-specific session history into one local desktop application. It currently implements adapters for OpenAI Codex CLI and Anthropic Claude Code, using each CLI's official local authentication and native session handling. MultiAI is an independent community project and is not an official product of OpenAI or Anthropic.

## Verified features and reach

Implemented features include the Tauri/React desktop interface, local project selection, bounded file browsing and read-only preview, Codex and Claude Code profiles, agent selection, priority/fallback, cancellation, per-project/profile chat persistence, separate native session identifiers, and optional MULTIAI.md project context.

Automated verification: 7 Node tests and 12 Rust tests pass. These cover legacy profile handling, project/profile selection, session isolation, adapter arguments and output parsing, persistence, mock process communication, timeout, cancellation, and the cancellation-registration race. A text-only Codex request and follow-up, UI cancellation, and continued response after app restart were exercised through the desktop app. Authenticated Claude E2E remains unverified.

The Windows x64 NSIS beta installer passed isolated install, launch, and uninstall, and was published on December 21, 2026. The MSI install returned 1603 in the available non-elevated environment and is excluded. Claude CLI authentication was not initiated.

Public GitHub API snapshot after the first beta release: 0 stars, 0 forks, 0 open issues, 1 pre-release, 7 reported asset downloads across 6 assets (including 2 installer downloads), 1 open pull request (not merged), and 1 listed contributor (the owner). One installer download is known to be the maintainer's anonymous release-integrity check; the public API does not identify the other downloaders. Asset downloads are not unique-user metrics. No external merged pull request, verified user count, or dependent-project count is available.

## Roadmap

Continue qualification with authenticated Claude use when an owner-authorized session is available, complete clean-machine installation checks, improve failure recovery based on community reports, and invite contributions. Owner rights for the MIT-licensed source and project artwork are confirmed. Cross-platform support is an investigation, not a current feature.

## Draft application answers

### A. Tell us about the project's reach and impact

MultiAI is an early-stage desktop project for developers who work across several local projects and AI coding command-line tools. It addresses a practical workflow problem: switching between projects and agent sessions while keeping each agent's native session separate. The Windows desktop app implements Codex CLI and Claude Code adapters, project/profile-scoped history, profile priority, and local workspace management. The project has passed a text-only Codex desktop request/follow-up, cancellation, and post-restart continuation smoke check and has a public Windows x64 NSIS beta installer. As of December 21, 2026, the public repository has 0 stars, 0 forks, 1 pre-release, 7 reported asset downloads across 6 assets (including one known maintainer integrity check), 1 open (unmerged) pull request, and one listed contributor, the owner. These asset counts do not identify unique users, so I am not claiming adoption or ecosystem dependency. I would welcome an exception review based on the workflow gap it addresses and its open-source roadmap.

### B. How will you use the subscription for your project?

I would use Claude to maintain and review the open-source codebase, improve the Claude Code adapter, investigate compatibility issues reported by users, design and expand regression coverage, improve documentation, and review community contributions. I would keep automated test results distinct from authenticated live E2E results and preserve separate native sessions for each agent. Cross-platform support is a future investigation, not a delivered capability. MultiAI does not require a Claude subscription at runtime and is not an Anthropic product.

### C. Other info

MultiAI is a local-first Windows beta that supports Codex CLI and Claude Code through their official command-line authentication flows. The current automated suite has 7 Node tests and 12 Rust tests. The NSIS installer passed isolated installation, launch, and uninstall checks and is available in the public beta release. Authenticated Claude desktop E2E and clean-machine installation remain pending. The repository has one beta pre-release and no verified adoption metrics. I am seeking an exception review because the project is early-stage and does not currently have evidence for the program's standard ecosystem-reach thresholds.

## Eligibility review

The official program page currently describes maintainers with 500 dependent repositories, 100 dependent packages, or 200,000 combined monthly downloads; recognized core contributors; contributors with 100 merged PRs to repositories they do not own in the prior year; community builders with 20 unique external contributors; and repositories with an OpenSSF criticality score of at least 0.4. It invites applicants who do not fit to apply if the ecosystem quietly depends on their project. MultiAI has no evidence for those thresholds and should be presented as an exception request, not as meeting the standard criteria. Recheck the official page on the day of submission.

Official program page: https://claude.com/contact-sales/claude-for-oss

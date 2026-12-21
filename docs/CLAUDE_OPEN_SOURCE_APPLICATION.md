# Claude for Open Source application draft

This draft reflects repository evidence and public GitHub API data checked on 2026-12-21. It is not a claim of eligibility and has not been submitted. Refresh all metrics and program criteria before submission.

## A. Project overview

MultiAI is an early-stage Windows desktop workspace for local projects and multiple AI coding CLIs. The source includes Codex CLI and Claude Code adapters. It is an independent project, not an official OpenAI or Anthropic product.

## B. Problem

Developers who use multiple coding agents and projects currently switch among workspaces and agent sessions manually. MultiAI puts local project selection, profile priority, fallback, profile-scoped chat history, and agent-native session continuity into one desktop workspace.

## C. Target community

Developers using Codex CLI and Claude Code across local software projects, especially those who need to switch agent profiles while keeping native sessions separate.

## D. Verified features

Implemented: Tauri/React Windows desktop UI, local project management, bounded file explorer/read-only preview, Codex and Claude Code profiles, profile ordering/fallback, CLI version detection, cancellation, project/profile chat persistence, and separate native session IDs with bounded `MULTIAI.md` context. Unit-tested: legacy profile parsing, adapter arguments/output parsing, session isolation and persistence. Live verified: Claude CLI installation/version/help without authentication. Live authenticated E2E for both agents is pending. Seven Node state tests and eleven Rust tests pass, including project/profile selection and Windows mock process, cancellation, and timeout checks.

## E. Actual activity

Public GitHub API snapshot on 2026-12-21: repository public; 0 stars; 0 forks; 0 open issues; 0 releases; 1 listed contributor (owner only; no external contributor claimed); 0 closed pull requests; 0 merged pull requests; 0 external merged pull requests; no release downloads. No verified user or dependent-project counts are available.

## F. Adoption and reach

No verified adoption metrics are available. The project is at an early stage; it aims to consolidate local project and agent workflows for developers who use multiple coding-agent profiles. This is a potential community benefit, not a measured impact claim.

## G. Roadmap

Validate authenticated session behavior for both adapters, expand recovery tests, verify clean-machine installation, finish asset/license review, and gather contributor feedback.

## H. How Claude would support development

A Claude subscription would support code review, debugging, test design, documentation, and implementation of the open-source roadmap, including Claude Code integration verification. It would not be represented as runtime dependency or Anthropic endorsement.

## I. Eligibility gaps

MultiAI is early-stage, with no releases or verified adoption. No actual license has been granted; owner confirmation of source and asset rights is pending. Confirm current official eligibility and exception criteria before applying.

## Draft answers

### Tell us about the project's reach and impact

“MultiAI is an early-stage Windows desktop project for developers who work across local projects and multiple AI coding CLIs. It brings workspace switching, profile priority, separate agent sessions, and local project context into one interface. As of December 21, 2026, its public repository has 0 stars, 0 forks, 0 releases, no release downloads, and 0 merged pull requests. There are no verified user or dependent-project counts. I am not claiming adoption I cannot substantiate. The project addresses the practical workflow gap of manually switching between workspaces and agent sessions and is being prepared for transparent community development.”

### How will you use the subscription for your project?

“I would use the subscription for code review, debugging, test design, documentation, and implementation. A near-term priority is validating Claude Code session behavior alongside Codex CLI. I will distinguish automated tests from live E2E checks and preserve agent-native session isolation. Claude would support development; MultiAI is not an official Anthropic product.”

### Other info

“MultiAI is an independent early-stage community project. Both CLI adapters are implemented, but authenticated live E2E is pending. There are no published release downloads or verified adoption metrics. Windows clean-machine installation is still under verification. The repository contains only a draft MIT license until I confirm ownership of source and bundled assets. I will apply only if the current program criteria or an applicable exception are met.”

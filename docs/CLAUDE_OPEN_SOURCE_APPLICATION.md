# Claude for Open Source application draft

This draft reflects repository evidence available on 2026-12-21. It is not a claim of eligibility and has not been submitted. Actual adoption metrics are not available from the local clone and must be gathered from GitHub before submission.

## A. Project overview

MultiAI is an early-stage Windows desktop workspace for managing local projects and multiple Codex CLI profiles. It is an independent project, not an official OpenAI or Anthropic product.

## B. Problem

Developers who use separate CLI profiles currently switch among project folders and provider configurations manually. MultiAI aims to put project selection, profile priority, fallback, and session continuity into one local desktop workspace.

## C. Target community

Developers using multiple Codex CLI profiles across local software projects, especially those who need to switch projects or provider accounts while preserving project context.

## D. Verified features

Repository code includes a Tauri/React Windows desktop UI, local project management, a bounded file explorer and read-only preview, configurable Codex CLI profile folders, profile ordering and fallback, local chat persistence, and recently implemented per-project/profile session ID handling with `MULTIAI.md` checkpoints. The last two behaviors still need live end-to-end verification. Claude Code is not integrated.

## E. Actual activity

The inspected clone has nine commits on `main` and no local tags or other branches. This is not a complete GitHub activity or reach metric. Replace this section with actual GitHub stars, forks, issues, contributors, release downloads, and dates at submission time. No download, user, or dependent-project figures are currently claimed.

## F. Adoption and reach

No verified adoption metrics were available during preparation. The project is at an early stage; its potential value is consolidating local project and provider workflows for developers who use multiple coding-agent profiles.

## G. Roadmap

Validate session behavior, add automated coverage, improve clean-machine installation, and evaluate other coding-agent integrations only when they can be tested reliably.

## H. How Claude would support development

A Claude subscription would be used by maintainers for code review, debugging, documentation, test design, and implementation work on this open-source project, subject to the program's terms and eligibility. It would not be represented as a runtime dependency or as evidence of Anthropic endorsement.

## I. Eligibility gaps

Program criteria and application requirements must be checked against the current official program page. MultiAI is early-stage and has no verified downloads, adoption figures, or release history in this audit. The owner must confirm ownership/licensing, organization status, actual metrics, and eligibility before applying.

## Draft answers

### Tell us about the project's reach and impact

“MultiAI is an early-stage open-source desktop project for developers who work across multiple local projects and Codex CLI profiles. It brings project switching, profile priority, fallback, and session continuity into a local workspace. The repository is still being prepared for an initial public release, so I do not yet have verified download, adoption, or dependent-project numbers to report. I will provide current GitHub activity and release metrics when available.”

### How will you use the subscription for your project?

“I would use Claude to help maintainers review changes, investigate bugs, design and improve tests, and write clear documentation for MultiAI. The goal is to make the project more reliable and approachable for developers using multiple coding-agent profiles. Claude would support development; it is not currently integrated as a runtime agent.”

### Other info

“MultiAI is an independent, early-stage community project and is not an official product of Anthropic, OpenAI, or another provider. Features and platform support are documented according to what has been implemented and verified. The initial target is Windows x64, and additional agent integrations are roadmap work.”

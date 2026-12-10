---
trigger: model_decision
description: "Applies when planning or executing any milestone, deciding whether work is done, reporting results, or considering a system-level action. Enforces milestone gating, real verification, worklog updates, and stop-and-ask rules."
---

# Delivery process

## 1. Milestone gating

- `KICKOFF.md` §4 and `docs/05-roadmap.md` define the current milestone.
- Do **one milestone per session**. Do not start the next milestone until the user confirms the
  previous one meets its exit criteria.
- No feature work outside the current milestone, even if it looks small.

## 2. Plan before editing

1. Read `AGENTS.md`, the current milestone in `KICKOFF.md` §4, `docs/09-worklog.md`, and the
   relevant skill.
2. Produce a plan (`/plan`) and wait for approval before modifying files.
3. Prefer small, reviewable changes. Put risky work behind a feature flag.

## 3. Verification is real

- Run the milestone's acceptance commands. Paste actual output; never claim a test passed if it
  did not run.
- The gate is `powershell -ExecutionPolicy Bypass -File scripts/check.ps1 -Strict`.
- If a check is skipped because a tool or file is missing, say so explicitly. In `-Strict` mode this
  is a failure, not a pass.
- Security-sensitive changes additionally get a `security-auditor` review.

## 4. Documentation and memory

- Update `docs/02-protocol.md`, `docs/03-security.md`, `docs/06-platform-notes.md`, or an ADR when
  the change affects them.
- Append a dated entry to `docs/09-worklog.md` every session, including blockers.
- Decisions live in ADRs/worklog, not only in chat history.

## 5. Reporting

Use the template in `KICKOFF.md` §6: what changed, files, security impact, real test results,
remaining risks, next step. Propose a Conventional Commit message; do not push without permission.

## 6. Stop and ask

Stop before any of the following, and present safe options with a recommended default:

- installing drivers, services, startup tasks, or changing firewall/network profile;
- using admin/root privileges;
- adding strong-copyleft or license-unclear dependencies;
- incompatible wire/protocol/ALPN changes without an ADR;
- weakening any security invariant;
- deleting user data, force-pushing, or overwriting uncommitted work;
- needing signing keys, cloud accounts, or paid services;
- continuing with a red security test.

## 7. Context hygiene

- Before a long session or after a context reset, summarize state into `docs/09-worklog.md`.
- If the agent's plan conflicts with the docs, stop and resolve the conflict in the docs first.
- Never duplicate implementation logic across languages; share the Rust core (see M6/ADR before
  choosing UniFFI or another binding strategy).

---
trigger: glob
globs: "**/*.ts, **/*.tsx"
description: "TypeScript and React standards for the OmniLink desktop and web UI."
---

# TypeScript / React standards

- `strict: true`. No `any` in shared types; generate types from the protocol schema.
- The UI **never** performs privileged actions directly; it calls typed IPC commands.
- No `dangerouslySetInnerHTML` with untrusted data. No `eval`.
- Do not render remote/mesh-provided HTML.
- Externalize user-facing strings for localization (vi + en first).
- Keep components small; put network/state logic in typed hooks or services, not JSX.
- Format with Prettier; lint with ESLint; both must pass in CI.
- Treat all data from the daemon as untrusted input: validate before display or action.

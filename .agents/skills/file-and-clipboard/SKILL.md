---
name: file-and-clipboard
description: Implement secure chunked file transfer with hashing and resume, plus clipboard sync with size/MIME limits and privacy pause. Use for milestone M2 and any data-channel change.
---

# File & clipboard

Read `docs/01-architecture.md` §4.3–4.4 and `docs/03-security.md` §8.

## File transfer protocol

```text
offer{ name, size, sha256, mime }  →  accept/deny (permission file_receive)
   → chunks (stream, backpressure)  →  verify hash  →  atomic rename
```

Rules:
- Reject `size` > configured max; reject unknown/invalid `sha256`.
- Sanitize name: strip directory separators, reject `..`, control chars, reserved Windows names.
- Never follow symlinks; write to a temp file with `O_EXCL`, then `rename` atomically.
- Verify full-file SHA-256 (and optionally per-chunk) before exposing the file.
- Resume: store offset + rolling hash; verify on resume; never trust the peer's offset blindly.
- Keep a bounded receive directory; never write into arbitrary locations without user choice.

## Clipboard

- Sync text and (optionally) images; enforce max size and allowed MIME types.
- Default: sync only **new changes** after connect, not the historical clipboard.
- Provide a **privacy pause** toggle that stops sync without changing permissions.
- Never log clipboard contents.
- On permission revoke, stop immediately and drop queued items.

## Permissions

- `file_send` gates outgoing; `file_receive` gates incoming.
- `clipboard_out` gates sending local clipboard; `clipboard_in` gates applying remote clipboard.
- All gated by the central permission engine; no bypass.

## Tests (required)

- Path traversal (`../`, absolute paths) rejected.
- Symlink target not followed.
- Corrupted chunk → transfer fails, temp file removed.
- Resume after disconnect completes with correct hash.
- Clipboard respects size limit and privacy pause.
- Revoke stops transfer/clipboard within one event loop.

## Anti-patterns

- Writing directly to the final path while downloading.
- Trusting peer-provided hashes for local integrity decisions.
- Syncing clipboard history on first connect.
- Logging file paths that reveal sensitive user info without need.

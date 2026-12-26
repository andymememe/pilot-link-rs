# Palm OS HotSync · Rust 2024

Follow local Rust conventions and preserve existing changes. Run Cargo at the repository root. See [README](README.md) and [CI](.github/workflows/rust.yml).

## Finding and running tests

- In a fresh Codex session or when using a local LLM through Oh My Pi, read [the testing guide](tools/README.md) before selecting tests. If project instructions were not loaded, open `AGENTS.md` and `tools/README.md` from the repository root. No previous chat is required.
- Run `python tools/test.py list` (Linux: `python3`) at the repository root. Use the guide to select a job and interpret its JSON result. For emulator setup, see [Palm OS testing](tools/palm-os/README.md). The operation approvals below still apply.

## Milestones

- Branch before planning. Define scope, outcomes, acceptance criteria and the verification matrix in `doc/milestone/<milestone>.md`. Get user approval before implementation or material changes.
- Run focused regressions, `cargo test` and Windows/Linux builds. Verify user workflows on every approved emulator and hardware combination. Record commands, platform, emulator or device, model, Palm OS version and results. Reuse valid evidence. Mark gaps `UNVERIFIED`. Full verification requires all mandatory checks and matrix entries to pass.
- After user acceptance, open a PR with evidence. Confirm merge before cleaning up both branches and updating the local `status.md`.

## Operations and records

- Get fresh confirmation for each device, card reader, safe eject or transfer interruption operation. State the command, target, connection, card, write protection and stop conditions. Stop on mismatch, timeout, failed release or unexpected result. Preserve evidence. Never retry automatically.
- Keep raw evidence locally. Once a feature or test group is complete, summarize results, evidence paths, blockers and next steps in `doc/task/<milestone>.md`, commit with the changes and push the milestone branch. This replaces per-step reporting and commits in older plans.
- On request, save an early checkpoint (e.g. low usage remaining). Commit or push early only when requested. Keep `status.md` for project summaries.

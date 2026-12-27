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

## Local status.md in Harness checks

The user reviewed and approved this section on 2026-12-27 for M7 PIM and future milestones. Cite this section on handoff or resume. No renewed approval is needed when the checks below pass.

- The root `status.md` is a local, untracked project summary. After the confirmed merge and cleanup, update it as part of normal closeout without asking again. Never stage or commit it. Use its current contents as the next milestone's baseline, even when they differ from the previous milestone's snapshot.
- Before planning, record whether `git ls-files --others --exclude-standard -- status.md` lists the file. If present, record its SHA-256 (`Get-FileHash -LiteralPath status.md -Algorithm SHA256` or `sha256sum status.md`) and preserve a private, byte-for-byte local snapshot for the milestone. Keep this evidence across phases and handoffs. For formal attribution retain the required independent evidence and classify it as external.
- This is standing approval for read-only scope accounting. Before every observed planning or retrospective check, verify the file is still untracked and its SHA-256 matches the recorded baseline. Only then include `--allow status.md` alongside the approved paths without prompting. If absent throughout, omit it. A new, missing, ignored, tracked or changed file, or missing baseline evidence for an existing file, requires investigation before passing the gate. Never reset the baseline mid-milestone to clear a difference. This rule covers no other path.

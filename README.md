# Alloraagent: Rust port of allora-agent-v2

This repository holds the Rust port of
[allora-agent-v2](https://github.com/surendrarongal74-jpg/allora-agent-v2), a TypeScript
pnpm/turbo monorepo. The port is made one unit at a time with
[rust-anything](https://github.com/erkamyaman/rust-anything): each unit's behavior is recorded from
the original TypeScript (`cases.jsonl`), ported by hand in `src/port.rs`, and counts as done only
when `rust-anything gate` passes with exact comparison and no loosening flags.

The scope is backend-first: the web and mobile React UI stays in TypeScript behind a Rust (axum)
front door that is still to come.

## Layout

- One crate per unit (`<name>-rs/`), listed as members of the Cargo workspace in `Cargo.toml`.
  Each has `src/port.rs` (the port), generated napi bindings (`src/lib.rs`, `index.cjs`), the
  recording (`cases.jsonl`, `recorded-from.json`) and `rust-anything.json`.
- `inputs/`: real-world inputs fed to `rust-anything record --inputs`.
- `audit.jsonl`: rust-anything's audit log for the port.
- `rust-migration-plan.md`: the whole-app plan from `rust-anything analyze --whole-app`
  (unit order, dependencies, decisions).
- `rust-port-progress.md`: progress log per wave.

`gate`, `diff` and `record` run against a checkout of allora-agent-v2 with the crates under its
`rust/` folder, because they compare against the original source there.

## Ported units (gate passes, exact comparison)

| Crate | Original | Cases |
|---|---|---|
| text-rs | packages/contracts/src/text/ | 1308/1308 |
| passkey-rs | packages/auth/src/passkey.ts | 481/481 |
| locale-rs | packages/core/src/locale/ | 1651/1651 |
| context-rs | packages/logging/src/context.ts (getLogContext only) | 1/1 |
| ids-rs | packages/logging/src/ids.ts (random IDs stay in TS) | 717/717 |
| bounded-event-rs | packages/logging/src/bounded-event.ts | 222/222 |
| mermaid-rs | packages/chat-ui/src/mermaid.ts | 710/710 |
| personal-calendar-rs | packages/contracts/src/personal-calendar/ | 41/41 |
| redaction-rs | packages/logging/src/redaction.ts | 1587/1587 |
| deployment-rs | packages/core/src/deployment/ | 7235/7235 |
| meetings-rs | packages/core/src/meetings/ (showCalendarStatusRetry) | 57/57 |
| opencode-rs | packages/adapters/src/providers/agent-cli/opencode/ (openCodeConfig) | 262/262 |
| social-presentation-rs | packages/auth/src/social-presentation.ts | 223/223 |

## What is left

About 377 units in the plan: 166 ready, 130 caution, 3 blocked, 78 that stay in TypeScript (UI).
All ten "Start here" units of the plan are ported; the next ten are listed in the progress log. See [rust-migration-plan.md](rust-migration-plan.md) for the order
and [rust-port-progress.md](rust-port-progress.md) for the current state.

## Build

```sh
cargo build --release
```

Requires Rust 1.97 or newer. Build output (`target/`, `*.node`) is not committed.

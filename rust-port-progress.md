# Rust port progress
## 2026-12-16 wave 1 (stopped partway, user hit daily limit)
- Passed gate (exact): contracts/text -> rust/text-rs (1308/1308); auth/passkey.ts -> rust/passkey-rs (481/481).
- locale-rs: 1651/1651 match, needs `rust-anything gate rust/locale-rs` re-run.
- Bridged, not ported: context-rs (getLogContext only), mermaid-rs, personal-calendar-rs, redaction-rs, ids-rs, deployment-rs, bounded-event-rs.
- Local branch rust-port in /workspace/work/allora-agent-v2, NOTHING committed/pushed, no PR.
- Env: `. ~/env.sh` (Node 24.15, pnpm, rust 1.100.1, rust-anything, zig cc wrapper ~/bin/cc).

## 2026-12-19 wave 2 (stopped at daily limit 19:33 IST; resets 21:36 IST)
- Gated today: locale-rs (1651/1651), context-rs (1/1, getLogContext only), ids-rs (717/717, random IDs stay in TS), bounded-event-rs (222/222), mermaid-rs (710/710), personal-calendar-rs (41/41).
- Eight units now pass gate exactly (with text-rs, passkey-rs from wave 1).
- Still bridged, not ported: redaction-rs, deployment-rs.
- Branch rust-port local, `rust/` untracked, nothing committed/pushed, no PR. GitHub connector disconnected — reconnect before push/PR.
- Toolchain reinstalled into /workspace/work/toolchain (persists).

## 2026-12-21 wave 3: redaction-rs and deployment-rs gated; all 10 "Start here" units done
- redaction-rs (packages/logging/src/redaction.ts): diff 1587/1587, gate passed (exact). Cases = 32 real inputs (rust/inputs/redaction.jsonl) + generated; held-out 98 fresh + 50 perturbed match.
- deployment-rs (packages/core/src/deployment/): diff 7235/7235, gate passed (exact) after one fix: 3 clippy `cmp_owned` errors in port.rs (`Value::from("x")` comparisons -> `== "x"`); behavior was already exact. 114 real inputs (rust/inputs/deployment.jsonl) + generated; held-out 816 fresh + 1050 perturbed match. Note: 1726 recorded errors compared by class only (rust-anything default; `record --messages` would compare text too).
- TS repo /workspace/work/allora-agent-v2, local branch rust-port (NOT pushed, no PR): wave 1 commit ab9fc0e (8 units), wave 2 commit 22c5d66 (redaction-rs, deployment-rs). packages/ clean.
- Standalone repo /workspace/work/allora-agent-v2-rust (github.com/surendrarongal74-jpg/Alloraagent, main): ffe4bba (8 units); wave 3 commit 338892c adds redaction-rs, deployment-rs, pushed to origin main 2026-12-21. Workspace `cargo check --workspace` and `cargo build --release` pass with 10 members.

### Gate results, all 10 units (exact comparison, no loosening flags)
| # | Crate | Original | Cases | TS commit |
|---|---|---|---|---|
| 1 | text-rs | packages/contracts/src/text/ | 1308/1308 | ab9fc0e |
| 2 | passkey-rs | packages/auth/src/passkey.ts | 481/481 | ab9fc0e |
| 3 | locale-rs | packages/core/src/locale/ | 1651/1651 | ab9fc0e |
| 4 | context-rs | packages/logging/src/context.ts (getLogContext only) | 1/1 | ab9fc0e |
| 5 | ids-rs | packages/logging/src/ids.ts (random IDs stay in TS) | 717/717 | ab9fc0e |
| 6 | bounded-event-rs | packages/logging/src/bounded-event.ts | 222/222 | ab9fc0e |
| 7 | mermaid-rs | packages/chat-ui/src/mermaid.ts | 710/710 | ab9fc0e |
| 8 | personal-calendar-rs | packages/contracts/src/personal-calendar/ | 41/41 | ab9fc0e |
| 9 | redaction-rs | packages/logging/src/redaction.ts | 1587/1587 | 22c5d66 |
| 10 | deployment-rs | packages/core/src/deployment/ | 7235/7235 | 22c5d66 |

### Next 10 units
rust-migration-plan.md's "Start here" lists exactly the 10 units above, so it has no further ranked picks. The next 10 come from re-running `rust-anything analyze` on the current repo with those 10 units excluded (its own "Start here" order; all status ready, napi-rs bridge, runtime wave 0):
1. packages/core/src/meetings/ (17 lines, readiness 100)
2. packages/adapters/src/providers/agent-cli/opencode/ (69 lines; async, JSON)
3. packages/auth/src/social-presentation.ts (41 lines)
4. packages/testkit/src/model-connection-fixture.ts (28 lines; async, exceptions)
5. packages/testkit/src/infra/ (22 lines)
6. infra/sandboxes/supervisor/src/computer-locale.ts (44 lines; Intl, ordered maps)
7. infra/sandboxes/supervisor/src/egress-probe.ts (115 lines; async, regex)
8. apps/web/src/pwa/ (187 lines; async, regex, string offsets)
9. packages/i18n/src/run-error.ts (234 lines)
10. packages/i18n/src/plugin-catalog.ts (45 lines)
(A `--whole-app` re-run agrees on #2-#7 in the same order.) Testkit units are test fixtures; consider skipping them in favour of runtime code (e.g. packages/i18n/src/user-error.ts, packages/core/src/pages/).

## Next
1. Wave 4: record/port/gate the next 10 above 2. push rust-port / open draft PR on allora-agent-v2 only when the user asks 3. front door (axum)

## 2026-12-21 wave 4 (evening)
Batch order: meetings, opencode, social-presentation, computer-locale, egress-probe, i18n run-error, i18n plugin-catalog, i18n user-error, core pages. UI (apps/web/src/pwa/) and testkit skipped.
- meetings-rs (packages/core/src/meetings/, showCalendarStatusRetry; meetingPlatformNames is a constant, not bridged): 57/57, gate passed (exact). Port returns the JS `&&`/`||` value, so non-boolean flags come back as themselves.
- opencode-rs (packages/adapters/src/providers/agent-cli/opencode/, openCodeConfig; the openCodeAgent descriptor with fs launch stays in TS): 262/262, gate passed; held-out 46 fresh + 50 perturbed.
- social-presentation-rs (packages/auth/src/social-presentation.ts): 223/223, gate passed; held-out 15 + 50.
- TS clone commit ba18838 (local rust-port). Standalone push: see below.

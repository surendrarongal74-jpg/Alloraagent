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

## Next
1. Port redaction-rs, deployment-rs 2. commit+push rust-port, open draft PR (GitHub reconnect first) 3. front door (axum)

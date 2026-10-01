---
name: planet-trader-slice
description: Scope and review one Planet Trader milestone slice with an Astra lead and a Luna xhigh worker. Use for requested milestone implementation or read-only work-order review; setup alone starts no implementation.
---

# Planet Trader slice workflow

Paths below are relative to the Planet Trader repository root. Read `AGENTS.md`,
`CODE_STANDARDS.md`, `README.md`, `TODO.md`, `docs/MILESTONE_PLANS.md`, and the
selected completion plan. Read `UI_STYLE.md` before any screen design/change.
Work directly in the actual checkout on `master`, preserving existing work.

## Roles and invocation

- Lead: `gpt-6-astra`; owns task choice, design, acceptance, and review.
- Worker: `planet_trader_luna`, configured as `gpt-6-luna` with `xhigh` effort.
  Use one worker at a time. Never edit shared state/UI/save files concurrently.
- In a host with explicit model/effort spawn arguments instead of custom roles,
  pass those exact values and supply the worker instructions and work order.
  Use a fresh/bounded context when required for model overrides. Do not silently
  inherit Astra or substitute another model. If delegation is unavailable,
  report the limitation; do not simulate a worker result.
- Check runtime model/effort metadata when exposed. Configuration, a successful
  spawn, and a worker's self-description are not proof of actual selection.

This workflow grants no permissions. Apply the current user's scope and existing
approval/sandbox rules. A setup or review request stays read-only except for
explicitly requested setup documents/configuration. An implementation request
covers only its named slice, not an unattended milestone campaign.

## Astra: settle one work order

1. Inspect Git status and the relevant source/tests. Follow plan dependencies;
   choose the smallest independently useful slice within the requested work.
   The prepared first slice is
   `docs/work_orders/PLAN6_DATA_TEST_MIGRATION.md` (Plan 6, task 1).
2. Resolve routine design choices before delegating. Record the goal, mode
   (inspection/implementation), allowed files, preserved behavior/regressions,
   exclusions, acceptance criteria, checks, and stop conditions. Escalate only
   consequential questions that the existing request cannot settle.
3. Send that work order to the single Luna worker. Astra may read while Luna
   works but must not edit the worker's files. No second worker or nested
   delegation. Worker uncertainty goes back to Astra; it does not expand scope.

## Luna: bounded execution and report

Implement only when the current assignment explicitly requests implementation.
For inspection, read and return scope/risks without edits or build/test commands.
Keep tests and test helpers in `tests/`; do not expand legacy source suites.
Keep every Rust file within 800 physical lines and preserve the empty source-gate
exception list. Use the real workspace and shared Cargo wrapper; report actual
workspace failures instead of creating alternate manifests or source copies.

Return:

- Changed files and why, or explicitly no changes for inspection.
- Acceptance criteria addressed and relevant file/symbol/diff evidence.
- Exact commands actually run, exit/results, and checks not run with reasons.
- Runtime/capture evidence where required; historical captures are not new proof.
- Limitations, blockers, design questions, and any necessary scope expansion.
- Requested model/effort and independently exposed runtime selection, separately.

Do not update milestone status, commit, push, publish, or begin another slice.

## Astra: independently review and stop

Read the actual diff and relevant surrounding code, compare original assertions
and behavior, and inspect real check output/evidence. A worker's summary is not
acceptance. Check the allowed-file boundary and preserve unrelated changes.
For UI work, perform the repository's normal/minimum-size and touch review.

If correction is needed, return a bounded numbered list to the same worker,
stating files, defects, required outcomes, and focused rechecks. If the worker
is unavailable, report that before starting any replacement. Repeat review after
correction. Missing evidence leaves the affected criterion open.

Accept only this slice on evidence. During future authorized implementation,
follow repository validation and commit rules, including no-argument publishing
after meaningful game changes (or report the blocker), required history/style
review, and committing all project changes including pre-existing work unless
the user says otherwise. The worker defers these final steps to Astra. Report
commit/status honestly; this setup request explicitly excludes them.

Keep `TODO.md` outstanding-only: remove or narrow completed work after acceptance,
leave unfinished portions open, retain existing UI IDs and six milestone names.
Record accepted evidence in the owning plan without rewriting shipped Phase 1
history. Finish the current slice before taking another; do not automatically
start the next slice without an applicable user request.

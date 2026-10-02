# Plan 3, task 1: authoritative intervention contract

Status: accepted 2026-10-02; UI composition and browser acceptance remain open.
Starting revision: `b94931c`, clean `master`, verified 2026-10-02.
Parent: [3. Acquisition and workshop strategy](../MILESTONE_3_ACQUISITION_WORKSHOP.md),
task 1, the state/data foundation of UI-02. UI composition follows separately.

## Assignment and ownership

Astra owns design, independent diff/evidence review, status, publisher and commit.
One configured `planet_trader_luna` (`gpt-6-luna`, `xhigh`) worker implements and
runs most verification, including the native observations below. You are not
alone in the checkout: preserve all other edits. No nested delegation, commits,
push, publishing or next-slice work. Ask Astra before expanding the allowlist.

Worker owns:

- `assets/data/engineering_rules.json` (new): existing intervention multipliers,
  uncertainty, clamp bounds, analysis research references, intensity access level
  and new intensity/accounting guard messages.
- `src/data.rs`, `src/data/engineering.rs` (new), `src/data/validation.rs`:
  typed toolkit loading, exports and semantic validation. Keep validation
  cohesive; the existing validator is already 710 lines.
- `src/state.rs`, `src/state/terraforming.rs`, `src/state/forecast.rs` (new),
  `src/state/progression.rs`: named forecast results, shared projection/execution
  and data-driven analysis/intensity access. Parent state changes should only
  wire modules/imports; do not change generation, trade, save or research purchase.
- `src/game/actions.rs`: pass rules to tool execution and validate
  SetToolIntensity through the same access rule before changing selection.
- `src/ui.rs`, `src/ui/workshop.rs`: mechanical rule/signature adaptations and
  cohesive extraction of touched oversized functions. Preserve existing layout,
  labels, input bounds and displayed legacy raw-effect forecast for this slice.
  Use the loaded rules for existing cost/intensity/analysis/uncertainty displays;
  do not keep duplicate numeric rules. Add the missing Workshop purpose comment.
- `tests/state_intervention.rs`, `tests/state_guards.rs`,
  `tests/data_validation.rs`, `tests/support/state_data.rs`,
  `tests/support/intervention.rs` (new focused helper if needed): adapt signatures,
  preserve existing useful scenarios and expand meaningful contract coverage.
- `docs/verification/ui_biosphere.png`, `docs/verification/ui_advanced.png`:
  replace directly through the existing capture wrapper; no other artifacts.

No dependencies, manifests/locks, workspace, CI, other assets/screens, save
schema, labels/copy overhaul, economy balance, stochastic effects or new axes.
Do not edit plans/TODO/work-order status. Every Rust file stays <=800 physical
lines; every new/touched function <=100 through cohesive extraction, not packing.

## Data contract

Use a separate typed engineering object on GameData, loaded with the toolkit's
embedded JSON loader and validated by GameData::validate. Do not cache global
rules, duplicate fallback tables in Rust/tests, or add rules to saved sessions.
Pass a rules reference at use sites; the state test fixture can clone the rules
from real loaded GameData while retaining its deliberately minimal other data.

Initial authored values must exactly preserve current behavior:

- Low/Standard/Heavy multipliers 0.5/1.0/1.5; cost retains current nonnegative
  base cost, f32 multiplication, rounding and integer conversion semantics.
- Uncertainty for levels 0/1/2/3: 0.25/0.12/0.05/0.0.
- Temperature [-100,200], atmosphere [0,3], water [0,1], gravity [0.1,5],
  radiation [0,2], biosphere [0,3]. These are intervention clamps, not authored
  starting-world constraints; the existing 3.5-atmosphere world stays valid.
- Analysis references in order: Atmospheric Chemistry, Planetary Systems
  Modeling, Precision Climate Grid. Resolve exact existing research identities;
  remove the duplicate ANALYSIS_RESEARCH_NAMES constant. Highest completed
  configured stage determines level, preserving current behavior.
- Standard is always available; Low/Heavy require analysis level 2 or above.
  The access level is validated data. Store new guard messages here: intensity
  text refers to Systems Modeling; accounting text explains an unrepresentable
  ledger amount. Preserve existing other error/notification wording.

Reject nonfinite/nonpositive or unordered multipliers, nonfinite/negative or
increasing uncertainty, nonzero final uncertainty, invalid access level, blank/
duplicate/unresolved analysis references, blank guard text and nonfinite/reversed
clamp bounds. Preserve physical domains (positive gravity, nonnegative pressure/
radiation, water within [0,1], biosphere within [0,3]). Validate scaled authored
effect/uncertainty arithmetic if it could become nonfinite. Errors identify
engineering_rules and the field. Required typed fields must not silently default.

## Forecast and execution contract

Provide a named InterventionForecast (or equally clear name) from the session,
tool, intensity and rules. Include selected planet identity, intensity/analysis,
cost, current/remaining credits and one named outcome for every affected axis.
Use a stable six-axis order and combine primary/side entries of the same axis
into one outcome, retaining whether a side effect contributes. Use named ranges
with lower/upper fields, before value, after range and change range. Document
units: C, ATM, water fraction (UI converts to percentage points), G, and the
existing radiation/biosphere scales. Do not expose a hidden exact result to early
renderers. No tuple return remains for forecast ranges.

The projection and execution must share the same ordered rule: for each axis,
apply its primary delta and clamp, then its side-effect delta and clamp. Do not
sum deltas before clamping. Projection can process axes in stable order because
axes are independent; do not alter RNG or unrelated fields.

For uncertain endpoints, begin both at the current value. At each applicable
primary/side step, scale the delta by intensity, take spread = abs(delta) * the
configured uncertainty, apply lower delta minus spread and upper delta plus
spread, then clamp each endpoint. The actual bounded outcome must lie inside
the resulting range, including opposing effects and starts outside the clamp.
At level 3 the after/change ranges equal the actual bounded outcome exactly.

Forecast creation must not mutate session state. A valid selected intervention
can report negative remaining cash for a blocked purchase; execution rejects it
without mutation. Preserve started-session, selected/stale-world and locked-tool
guards, and enforce intensity access in state plus action selection. Cost,
investment, credits and total spending change exactly once after all checks.
Reject unrepresentable accounting rather than partially mutating the session.
Keep the actual projection helper shared between forecast and execution.

The current UI raw-delta formatter remains temporarily for the next composition
slice; adapt it to named ranges and loaded rules while preserving its current
output. Do not claim full UI-02 acceptance or add a second new preview here.

## Acceptance and worker verification

Preserve biological persistence and existing guard scenarios. Strongly target
five cases in each state feature suite using table-driven coverage, expanding
the current four cases where useful. Cover all six axes and both clamps,
primary/side overlap with opposing deltas, zero deltas/out-of-bound starts,
all intensities and rounding, each research level's narrowing/exactness, actual
results within disclosed ranges, locked intensity and insufficient funds with
no planet/credits/investment/spending mutation. Include real authored multi-effect
tools where useful; separate unlock-access checks from numerical projection.
Extend the five existing data-validation cases with invalid engineering inputs
and a loaded-data acceptance check; use helpers to keep functions under 100 lines.

Run in the actual checkout and report exact completed results:

```powershell
cargo fmt --check
..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings
..\rust_management\cargo.ps1 test
.\scripts\capture_ui.ps1 -Scenes @('biosphere','advanced') -Frames 60 -WindowWidth 1920 -WindowHeight 1080 -Fullscreen
```

Use ordinary cargo fmt if needed. The full suite includes the source gate.
Inspect both native captures, check actual PNG dimensions are 1920x1080 and
verify the launched game process exits. Report scene settings, visible state
and any new regression; known layout defects remain tracked. Do not claim
browser, Large-text, touch interaction or human proof from these captures.
No scratch files/logs/projects, alternate manifests, backup images or shared
cache changes. Return promptly with actual command results, changed files,
coverage, function/file sizes and requested versus exposed runtime metadata.

Astra independently reviews the actual diff and evidence, requests bounded
corrections if needed, then runs the no-argument local preview publisher and
records partial Plan 3 acceptance before committing all project changes.

## Accepted evidence

Astra reviewed the actual diff against `b94931c`, including the loaded rules,
semantic validation, shared projection/accounting, action guard and mechanical
UI adaptations. Primary effects still clamp before side effects, including
opposing changes to one axis. The renderer receives ranges rather than the
private exact projection. Guard failures precede mutation, and representable
cash deficits remain available to the forecast. Save schema and authored
research identities, prices and effect values are unchanged.

Review corrections extracted the remaining 111-line tool rail, replaced tuple
setup with explicit fixtures, and strengthened boundary/access coverage. The
eight intervention cases include all twelve axis endpoints, all eight available
analysis/intensity combinations, opposing effects, zero deltas/outside starts,
rounding, biological persistence and the authored Heat Generator. Seven guard
cases cover started/selected/stale/locked states, insufficient cash and checked
accounting failures. Five semantic-validation cases retain prior scenarios and
include engineering rules. Additional cases remain separate where they describe
different regressions; the five-case guideline was a target, not a ceiling.

Luna ran ordinary formatting, `cargo fmt --check`, shared-wrapper all-target
Clippy with `-D warnings`, and the full shared-wrapper test suite: all exited 0,
with 55 integration tests including the source-size gate. A separate source gate
also passed. No touched function exceeds 100 lines; the largest touched Rust
file is 699 lines and the empty-exception project gate passes. Astra checked the
allowlist, function sizes, original regression scenarios and `git diff --check`.

The required native capture command exited 0 and replaced `ui_biosphere.png`
and `ui_advanced.png` directly. Both are 1920x1080 fullscreen at Standard text.
Luna and Astra inspected the beginner Heat Generator and researched Precision
Climate Grid states; launched PID 43920 was confirmed exited. Existing duplicated
primary-only previews, tiny secondary labels and advanced UP/DN overlap remain
for the planned UI work. These images prove preserved capture/layout behavior;
they do not establish the new forecast UI, Large text, browser, touch or human
playtesting.

Astra's no-argument `publish.ps1` exited 0, built and packaged Windows/WebGL
releases with the same two registered assets, and deployed to the authorized
local preview at `\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`.
No external publishing ran. The configured worker request was
`planet_trader_luna` / `gpt-6-luna` / `xhigh`; delegation exposed no independent
runtime model/effort metadata. Plan 3 task 1's state/data foundation is accepted;
UI-02 remains open until the complete forecast is displayed and exercised.

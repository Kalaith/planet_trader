# Plan 6, task 2: validate embedded game data

Status: accepted after independent review and local preview verification, 2026-10-02.
Parent: [6. Finish and prove](../MILESTONE_6_FINISH.md), ordered task 2.
Starting revision: `adf138e`, clean `master`, verified 2026-10-02.

## Assignment and boundary

Mode: implementation. Astra owns design, acceptance, documentation, local
publishing and commits. One `planet_trader_luna` worker at `gpt-6-luna`/`xhigh`
owns the implementation. No nested delegation or concurrent source editing.
The user explicitly selected semantic validation after the accepted data-test
migration. That library seam is ready; the six other suite migrations remain
required before expanding state/UI behavior coverage.

Goal: reject unusable embedded content after toolkit parsing and the existing
legacy fallbacks, with source/entity/field-labeled errors. Preserve valid game
behavior, saved research identities, authored balance and all existing tests.

Worker-owned files:

- `src/data.rs`: call validation after loading/fallbacks, expose the intentional
  `GameData::validate(&self) -> Result<(), String>` API, correct the missing-branch
  default to the existing `frontier` key, and share knowledge field identities.
- `src/data/validation.rs` and cohesive named child modules if needed: private
  game-specific semantic validation. Keep helpers private.
- `src/state/progression.rs`: only move/re-export the existing `KNOWLEDGE_FIELDS`
  table from data so validation and existing consumers use the same identities;
  share the three existing analysis research names through data constants and
  reference those constants from `analysis_level`; add the module-purpose
  comment. No progression rule changes.
- `assets/data/terraforming_tools.json`: only replace unresolved legacy
  `upgradeRequired` aliases with each tool's existing same-name research node.
  Preserve the valid Precision Climate Grid -> Planetary Systems Modeling link.
- `tests/data_validation.rs` and `tests/support/data_validation.rs` if needed:
  at most five cohesive semantic-validation cases with table-driven mutations.
  Keep the two accepted tests in `tests/data_loading.rs` unchanged.

No dependency/manifest/lockfile/workspace changes, broad formatting, UI/save
changes, new capabilities, semantic loader replacement, test suppression or
scratch files. Existing toolkit parsing and embedded paths remain in use.
Report any necessary expansion to Astra before changing other files.

## Settled validation contract

1. `GameData::load` parses through the toolkit, performs the existing blank
   planet-color and blank-tool-ID fallbacks, then calls `validate`. Validation
   is read-only; it must not silently rewrite identities or references.
2. Require nonempty planet types, tools, planet names and research. Require at
   least one usable buyer source (authored species or templates), preserving
   the existing template fallback. Each template needs nonempty prefix, suffix
   and color lists with nonblank entries. Config identity/display/save/version
   fields must be nonblank; starting credits nonnegative; refresh seconds finite
   and positive.
3. Names identifying planet types, tools, research, authored species and planet
   names must be trimmed/nonblank and unique within their table after lowercase
   normalization. Tool IDs must be nonempty canonical `slugify` values and
   unique after the legacy fallback. Do not invent IDs for other schemas.
4. Numeric environmental values must be finite. Ranges must be ordered.
   Temperature is signed; atmosphere and radiation are nonnegative; gravity is
   positive; water is within 0..=1; biosphere is within 0..=3. Apply these rules
   to planet bases and species/template ranges as applicable. Do not impose
   intervention clamp maxima on authored values: Clouded Giant atmosphere 3.5
   is valid existing content. Preserve equal range endpoints.
5. Tool/research costs are nonnegative; buyer base prices positive. Tool primary
   effects must be nonempty; both primary and side-effect maps accept only
   temperature, atmosphere, water, gravity, radiation and biosphere, with finite
   deltas. Validate existing tool categories (temperature, atmosphere, water,
   gravity, radiation, biological). Sort effect keys when selecting an error
   so diagnostics do not depend on HashMap iteration order.
6. Expertise and research branches must reference the shared six knowledge
   keys. The three existing analysis research names (Atmospheric Chemistry,
   Planetary Systems Modeling, Precision Climate Grid) must resolve. Share these
   names between validation and `analysis_level`, retaining the current levels
   1/2/3 and highest-completed selection. Research category/reveal prose is
   descriptive text, not an identifier registry. Do not add a capability schema
   in this slice; moving these capabilities into typed JSON remains later work.
7. Each present `upgradeRequired` and prerequisite must exactly resolve to a
   research name; reject blank/unresolved references and self/multi-node cycles.
   Every locked tool must have an existing unlock path through its own name or
   `upgradeRequired`. Each `unlocksTool: true` research node must correspond to
   an existing tool by that same runtime relationship. Preserve the current OR
   unlock rule and all current valid references. The ten obsolete aliases are
   replaced by already-effective same-name paths; no prices, effects, saved
   research names or actual available capabilities change.
8. Validate colors using the formats the current renderer accepts: optional
   leading # and three or six hexadecimal digits. Blank planet colors are
   already filled before validation. Error strings name the source table,
   entity name or index, field and defect. Return errors rather than panic.

## Acceptance and checks

- Embedded data loads with the same counts, IDs, fallbacks and effective unlock
  relationships. The two accepted data tests remain unchanged.
- New integration cases cover invalid identities/lists/config, environmental
  ranges/nonfinite numbers, costs/effects, research references/cycles/unlock
  relationships, and knowledge/color/default metadata. Include useful accepted
  boundaries and the template-only buyer fallback. Tests exercise the production
  `validate` API; fixtures/helpers stay under `tests/`.
- All existing 47 tests remain; no unrelated legacy suite changes. Every Rust
  file stays within 800 physical lines, functions within 100 lines, and the
  source-size exception list remains empty.
- Run `cargo fmt --check`, then shared-wrapper focused `test --test
  data_validation`, `clippy '--' -D warnings`, and full `test`. Fix formatting
  with normal Cargo only if needed; inspect that no unrelated file changed.
  Wait for pooled commands to finish and collect actual exit/output evidence.
- Astra reads the actual diff, challenges validation boundaries, compares JSON
  changes and existing regression assertions, inspects real check results and
  runs the no-argument publisher to the already-reviewed local preview only.
  External publishing requires the user's approval. No UI captures or human
  playtesting claims belong to this source/data slice.

The worker returns changed files, case/assertion mapping, exact commands and
outcomes, limitations and requested versus observed model metadata. It does not
edit plans/TODO, publish or commit. Stop at this work order and await review.

## Accepted evidence

The worker changed only the five allowlisted implementation files. The lead
reviewed the full validator, loader/progression diff, all five integration cases
and every JSON edit. Validation runs after the unchanged toolkit parsing and
legacy fallbacks. The two data-loading tests and all 43 binary tests are intact.
The knowledge keys and analysis levels retain their existing identities and
precedence; the missing-branch default now uses the valid `frontier` key.

An independent comparison of all 16 tools against all 13 current research names
found all 208 unlock relationships unchanged. The ten repaired aliases point to
already-effective same-name nodes. Prices, effects and the Precision Climate
Grid alternate unlock are unchanged. Authored atmosphere 3.5, equal endpoints,
zero costs and template-only buyers remain valid.

Review corrected a duplicate-name fixture that did not create a duplicate and
added blank/duplicate IDs, empty/blank template lists, self-cycles, template
expertise and sorted error-selection coverage within the same five tests.
The worker also fixed closure type inference, two expected entity labels and
module-comment placement before the final passing checks.

All commands ran in the actual checkout and exited 0:

| Owner | Command | Result |
| --- | --- | --- |
| Worker | `cargo fmt --check` | Passed |
| Worker | `..\rust_management\cargo.ps1 test --test data_validation` | 5 passed |
| Worker | `..\rust_management\cargo.ps1 clippy '--' -D warnings` | Passed |
| Worker and lead | `..\rust_management\cargo.ps1 test` | 52 passed: 43 binary, 2 existing gates, 2 data-loading, 5 validation |
| Lead | `.\publish.ps1` | Windows/WebGL releases packaged and local preview deployed |

The lead independently observed the complete 52-test run, with no ignored or
filtered cases. The largest Rust files are 710 lines; the new validator's largest
function is 62 lines and the new test suite's largest function is 70 lines.
The empty source-size exception list, manifests, both lockfiles and shared
workspace configuration are unchanged. Whitespace checks pass.

Preview destination: `\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`.
No external publishing, new UI captures, live browser/touch review or human
playtesting was performed. The user's 1920x1080 fullscreen decision was recorded
in README, TODO and the plans; it remains a future implementation/verification
target. The other six source suites and broader milestone gates remain open.

Requested worker: `planet_trader_luna`, configured as `gpt-6-luna` with `xhigh`.
The delegation tools exposed no independent runtime model/effort metadata.

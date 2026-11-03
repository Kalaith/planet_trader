# Planet Trader milestone completion plans

Planning baseline: 2026-10-01, source HEAD `b3d4aa7`. No game, build, test,
capture, or publisher was run for this planning pass.

## Authority and status

These plans use the six numbered delivery steps and exact names in
[Phase 1 Direction](PHASE_1_DESIGN.md#delivery-sequence). That document records
all six as shipped. Preserve that achievement: the plans below finish the
outstanding audit work and establish fresh demo evidence, not rebuild Phase 1
or declare its historical verification invalid. No new milestone numbering is
introduced. Milestone completion criteria remain open. The source-test
migrations and semantic-validation slices were accepted on 2026-10-02; see
[Plan 6](MILESTONE_6_FINISH.md#accepted-slices).

[TODO](../TODO.md) remains the outstanding-work checklist, including UI-01
through UI-11 and the remaining code-standards tasks. Its source audit is more
recent than [Phase 1 proof](PHASE_1_COMPARISON.md) and the
[knowledge/precision rebuild](KNOWLEDGE_AND_PRECISION_REBUILD.md). Existing
screenshots and walkthrough claims are historical evidence, not proof of this
checkout. The project has no separate milestone file, GDD, PROJECT_AGENTS.md,
or `.agents/skills` directory at this baseline.

## Plans and coverage

| Existing delivery step | Completion plan | Outstanding work owned |
| --- | --- | --- |
| 1. Front door and onboarding | [Plan 1](MILESTONE_1_FRONT_DOOR.md) | UI-08; first-session and return paths |
| 2. Navigation and visual language | [Plan 2](MILESTONE_2_NAVIGATION.md) | UI-01, UI-04; shared composition and input |
| 3. Acquisition and workshop strategy | [Plan 3](MILESTONE_3_ACQUISITION_WORKSHOP.md) | UI-02, UI-03, UI-05, UI-06; honest forecasts and recovery |
| 4. Market and biosphere economy | [Plan 4](MILESTONE_4_MARKET.md) | UI-07; varied deals and buyer-value proof |
| 5. Company and research progression | [Plan 5](MILESTONE_5_PROGRESSION.md) | UI-09, UI-10; ledger, save controls, earned discovery |
| 6. Finish and prove | [Plan 6](MILESTONE_6_FINISH.md) | UI-11; foundations, save failure/migration proof, release gate |

## Bounded demo and execution order

### Current execution authorization — 2026-10-02

The user authorized continuing between accepted slices from `adf138e`, with
one Luna xhigh implementation worker under Astra's independent review. Each
slice needs a bounded work order, verification, plan/TODO updates and its own
commit before the next starts. The user selected semantic JSON validation next;
the accepted data library provides its test seam. Remaining source test migration
still precedes expanded state/UI coverage. Local preview publishing is allowed;
external publishing requires approval. Pause for necessary user design decisions,
authorization, an unresolved blocker or completion of available work. Human
playtesting remains open until actual people complete the protocol.

Verification delegation: the user subsequently requested that the configured
Luna xhigh worker perform most testing, Clippy and observed-behavior checks.
Assign those checks and durable evidence to the single worker in each work
order. Astra retains independent diff/evidence review, acceptance and commits.

Display decision: the user selected **1920x1080, fullscreen only** for this
stage. Both normal and minimum supported canvases use that size. Future UI
acceptance uses Standard/Large text and visible touch controls there; phone,
tablet and smaller/windowed layouts are outside this stage. Historical captures
at other sizes remain historical evidence, not current acceptance.

### Planned scope and dependencies

Finish the existing acquire -> rough intervention -> sale or salvage -> research
-> changed next deal loop. Use existing worlds, six environmental axes, rotating
buyers, tools, portfolio, and knowledge. Show an earned capability changing a
later decision. No new simulation axes, atmospheric chemistry model, campaign,
multiplayer/backend, DLC, monetization, or full art replacement is required.
Concept art remains reference material. Rough early control and progressive
planetary understanding are requirements; exact control remains earned.

Delivery numbers preserve the original sequence; dependencies determine the
remaining work order:

1. Plan 6's test migration, semantic validation and action/capture extraction,
   and Plan 2's screen briefs for the settled viewport are accepted. Use those
   foundations for the following UI slices.
2. Plan 3's state/data forecast contract, bounded Workshop preview and portfolio
   paging, and Plan 2's shared shell/Settings metrics are accepted. Confirmed
   salvage is next when work resumes. Broader Workshop browser/touch and human proof stays
   open. Plan 4's shared eligibility/quote result must
   precede Plan 3's acquisition comparisons, which consume that result.
3. Finish Plan 4's market and deal comparison, then Plan 5's research/company
   slices together with Plan 6 task 4's persistence handling. Feed balance
   evidence back into the existing content only as needed.
4. Finish Plan 1's orientation against those actual controls, then Plan 6's
   complete browser, persistence, replayability, and release proof.

The user requested stopping after the current paging slice on 2026-10-02 to
conserve usage. Commit the reviewed work and its evidence; do not start salvage
until the user resumes the campaign.

Foundational tasks are dependencies, not a seventh milestone. Each useful
implementation slice should be validated before the next; follow repository
commit rules during implementation. The original planning request authorized
only documents; each implementation request must name its intended scope.

## Retained code-standards coverage

| Existing TODO responsibility | Completion owner |
| --- | --- |
| Library API and migration of seven source test suites | Plan 6 task 1, accepted 2026-10-02 |
| Semantic JSON validation | Plan 6 task 2, accepted 2026-10-02; maintain for later data |
| Typed economy/progression constants and capability references | Plans 3-5 as those rules change; Plan 6 checks coverage |
| Player-facing text in toolkit-loaded JSON | Each screen plan; Plan 6 checks completeness |
| Cohesive extraction of oversized functions | Each touched system; Plan 6 task 1 starts action/capture separation |
| Shared rank/sale calculations and named forecast results | Plans 3-5 |
| Module-purpose comments and artwork parameter shadowing | Plan 6 task 3 |

Keep rule/data changes small and reviewable. Use toolkit loading and shared UI
capabilities; projects own schemas and semantic validation. Keep Rust files at
800 total physical lines or fewer with no exceptions. `src/state.rs` and
`src/game.rs` are already near 700 lines; extract cohesive responsibilities
before expanding them. New tests and helpers belong in `tests/`.

## Verification contract for future implementation

Use the actual checkout and real workspace. After meaningful game changes,
the repository requires the following checks; these commands are instructions,
not results from this planning pass:

```powershell
cargo fmt --check
..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings
..\rust_management\cargo.ps1 test
..\rust_management\cargo.ps1 test --test code_standards
.\publish.ps1
```

The full test run includes the source-size gate; the explicit gate command is
useful for diagnosis and need not duplicate a successful run. Preserve useful
regressions and strongly target five cases per major feature, using related
table-driven cases. Do not write tests that merely reproduce drawing code.
Report workspace/tooling failures with the offending path; never fabricate a
workspace or copy the project to obtain a pass.

Each affected screen also needs real browser interaction and UI_STYLE review:
1920x1080 fullscreen, Standard/Large text, relevant dense and failure states,
touch-only controls, and fullscreen entry/re-entry from the browser host page.
Use the existing shared capture wrapper through `scripts/capture_ui.ps1`, its
hidden-window default, and stable filenames directly in `docs/verification/`;
wait and verify its game process exits. The local wrapper now exposes width,
height and fullscreen options; verify actual PNG dimensions because fullscreen
uses the monitor framebuffer. Extend existing capture setup when needed.
The user's 2026-10-04 verification preference overrides automated fullscreen
launches: use headless/hidden or web GUI checks, omit `-Fullscreen`, and do not
invoke browser fullscreen controls. Keep 1920x1080 hidden render evidence
separate from physical fullscreen/touch acceptance, which remains open.
Unsuffixed capture scenes use Standard text (1.0); the `_large` suffix uses
Large text (1.15) with the same scene profile. Generated buyers/prices can differ
between batch entries because session creation does not reseed the RNG.
Captures cannot substitute for browser or human playtesting.

Record future gate results in the relevant plan: revision, commands/results,
browser/device/canvas/text scale, interactions, capture paths, replay findings,
and limitations. Leave gates open when evidence is missing.

## Decisions to settle at the point of need

- **Plan 2 (settled 2026-10-02):** 1920x1080 fullscreen only for this stage.
  Implement and verify that target; no smaller viewport or phone layout.
- **Plans 3/5 (settled 2026-10-02):** the user approved
  [the disclosure policy](MILESTONE_3_ACQUISITION_WORKSHOP.md#disclosure-decision--settled-2026-10-02).
  All six current readings, buyer requirements, prices and cash consequences
  stay visible. Research narrows forecasts; Systems Modeling unlocks Low/Heavy;
  Precision Climate Grid gives exact forecasts. Replace unsupported composition
  and stability promises with descriptions of implemented effects.
- **Plan 6:** confirm demo positioning and distribution target. Suggested demo
  payoff is first species discovery, an unlocked tool used, and a subsequent
  deal; continuation can remain available without adding an endgame or paywall.
  `itch.json` still contains `owner/game-slug`; confirm the real target and
  intended channels if itch is in scope. Reconcile package `0.1.0`, save/config
  `1.4.0`, and release labeling deliberately; they need not be identical.

No duration, sales, or revenue estimate is implied. Completion depends on
observed clarity, reliability, and repeated decisions, not the number of systems.

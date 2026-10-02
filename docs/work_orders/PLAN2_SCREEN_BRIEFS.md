# Plan 2, task 1: screen decision briefs

Status: accepted 2026-10-02.
Starting revision: `2edb861`, clean `master`, verified 2026-10-02.
Parent: [2. Navigation and visual language](../MILESTONE_2_NAVIGATION.md), task 1.

## Assignment and boundary

Astra defines the design below and owns review, work-order/plan/TODO status and
commit. The single configured `planet_trader_luna` (`gpt-6-luna`, `xhigh`) worker
records it in the two allowed documents. You are not alone in this checkout:
preserve other changes; do not edit files outside your ownership or delegate.

Worker owns only:

- `docs/PHASE_1_DESIGN.md`: append a clearly dated completion-design section
  with seven-part UI_STYLE briefs for Acquire, Workshop, Alien Market, Research
  and Company. Preserve the existing product diagnosis, delivery sequence and
  shipped history verbatim. These briefs describe intended completion work.
- `README.md`: link the new briefs beside the current display target. Do not
  rewrite the current controls or claim planned UI is already delivered.

No source, asset, test, script, shared-document or configuration changes. No
builds, captures, publisher, status updates, commits or next-slice work by Luna.

## Astra's design contract

Use exactly the seven UI_STYLE questions as each mode's table rows: Current
decision; Dominant focus; Primary action; Supporting information; Deferred
information; Layout and camera; Input and feedback. Keep language specific and
concise. Do not prescribe another grid of equally prominent panels.

Shared constraints: only 1920x1080 fullscreen, both normal and minimum. Standard
and Large (1.15) text, at least 44x44 effective CSS-pixel touch targets, visible
navigation/dismissals/paging, toolkit layout and input coordinates. One dominant
decision, one supporting area and quiet utilities, at most 2-3 strong attention
regions. Fixed framing suits these menu decisions; no invented pan/zoom. Give
cash one relevant home by spending/closing actions. Settings/Home and mode tabs
remain visible but subordinate; manual save management belongs in Company.
Existing art/palette remain. Geometry/type metrics and live proof follow later.

- **Acquire:** compare the selected opportunity with current buyer routes;
  its world/conditions dominate. Scan leads when no offers exist. Put purchase
  price and remaining engineering cash beside Acquire, with an explicit
  unaffordable reason. Show all six readings and relevant buyer requirements;
  label fewer than 4/6 matches ineligible and margins as excluding future
  engineering. Offer browsing supports the selected world. Defer other offer
  details and lore until selection, never spending risk. Visible offer controls
  and cancel; ownership/cash/selection changes show the purchase result.
- **Workshop:** decide an intervention on the active world. World plus one
  authoritative selected-tool preview dominate; compact tool picker supports.
  Put cost, available/remaining credits, uncertainty, all primary/side effects,
  affected current values and relevant buyer targets beside Apply. Keep all six
  current readings available without research gates. Research narrows forecasts;
  Systems Modeling unlocks Low/Heavy, Precision Climate Grid gives exact results.
  Defer other tool descriptions; remove duplicate forecasts. Empty state leads
  to Scan. Reserve visible portfolio paging below/near the world; clip tool
  drawing and input together. Recovery is a separate disclosure showing
  investment/recovered credits/loss with Confirm salvage and Cancel for the
  intended world. Feedback updates world/readings/cash and retrievable ledger.
- **Alien Market:** compare buyers and decide a real sale. Current requirements
  beside world readings and the selected deal dominate; compact buyer summaries
  support. Put eligibility, payout, profit, RP and knowledge rewards beside Close
  Deal. Distinguish eligible sale from hypothetical higher payout and explicitly
  name failed requirements. Defer lore/old deals to selection or Company. Avoid
  repeating environmental tables. Keep market refresh state and expired-selection
  feedback by the offers; require fresh selection after rotation. Visible touch
  selection plus updated ownership/cash/ledger confirms the transaction.
- **Research:** choose the next earned capability. Known branches and selected
  capability dominate. Put exact RP/credit costs and shortages, named research
  prerequisites and earned knowledge requirement beside research purchase.
  Knowledge is nonspendable progress. Unknown fields use one visible discovery
  disclosure with a concise initial hint; completed descriptions on selection.
  Preserve saved research names/prices/order. Describe actual forecast/intensity
  effects; no chemistry/stability promises. Visible branch/disclosure controls;
  purchase feedback identifies the unlocked control/tool and its Workshop route.
- **Company:** understand company outcomes and find a saved session/older record.
  Ledger and selected transaction dominate, with a compact useful summary.
  View ledger and visible paging reach all retained records; details show real
  recorded investment/cash/profit/knowledge without inventing legacy facts.
  Defer undiscovered knowledge details behind inspection. Give Save/Load/confirmed
  reset a quiet separate group; unavailable Load and failed writes show a reason
  and recovery/retry. Save existence never means current state saved. Keep
  accounting and save/navigation controls separate. Selection/pages and persistent
  result details remain understandable after temporary feedback expires.

Reference the settled Plan 3 disclosure table instead of defining a competing
policy. Keep UI-01 through UI-11 and all six milestone names unchanged.

## Acceptance

Astra reviews all 35 table rows against UI_STYLE, the plans and settled choices;
each table must cover an actual decision and both touch discovery and result
recognition. Verify internal Markdown targets and `git diff --check`. No game
checks/publishing are needed for this documentation-only slice. Implementation,
browser, visual, Large-text, touch and human acceptance remain open. Return
changed paths, exact checks/results and requested versus exposed model/effort;
stop before any subsequent task.

## Accepted evidence

Luna added all 35 required rows across the five modes and the README link.
Astra reviewed the actual diff against the design contract and UI_STYLE;
the historical design content is preserved verbatim and the new section clearly
describes future completion work. The shared constraints and Plan 3 policy link
retain the user's display and disclosure decisions without adding systems.

The row/Markdown-target checks passed and `git diff --check` exited 0. Only the
two assigned content files were changed by Luna. No game checks or publisher
were needed for this documentation-only change. UI-01's composition and all
live acceptance remain open. Requested worker: `gpt-6-luna`/`xhigh`; runtime
model/effort metadata was not exposed.

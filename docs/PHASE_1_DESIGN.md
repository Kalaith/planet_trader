# Planet Trader Phase 1 Direction

## Product diagnosis

The Rust port is a faithful, sturdier reproduction of the legacy React game:
both open on the same three-column dashboard, use the same one-card tutorial,
and expose the same buy-adjust-sell loop. Persistence, research, history,
salvage, and biosphere were added behind that shell, but the first minute still
reads as Phase 0 because those systems do not change the player's journey or
the game's visual identity.

Phase 1 treats Planet Trader as a company-building fantasy rather than a single
dashboard. The player should feel that they are running a frontier brokerage:
choosing contracts, shaping worlds in a workshop, reading a changing market,
and growing a company whose capabilities open new strategies.

## Retain, replace, add

Retain the typed data, deterministic rule helpers, save migration, planet/tool
simulation, buyer compatibility, trade ledger, research definitions, and the
Macroquad Toolkit integration. These are useful foundations rather than the
finished experience.

Replace the tutorial-first dashboard entry, flat three-column information
hierarchy, utility-button header, and modal-only progression. The dashboard may
remain temporarily available while its responsibilities move into focused
screens, but it is not the Phase 1 destination.

Add a branded home screen; functional settings; a persistent action-driven
tutorial; focused Acquisition, Workshop, Market, Research, and Company modes;
meaningful biosphere demand; attainable research; company reputation and
progression; clearer recovery; richer planet rendering; and state-specific
feedback.

## Delivery sequence

1. **Front door and onboarding.** Ship a home screen with New Company,
   Continue, Settings, save-aware summaries, and an action-driven tutorial.
   Settings use the toolkit's persistent display controls and expose only
   behavior that works.
2. **Navigation and visual language.** Replace the three-column shell with a
   persistent command deck and focused modes. Establish the Phase 1 palette,
   typography, planet hero treatment, transitions, and responsive hierarchy.
3. **Acquisition and workshop strategy.** Turn planet buying into contract
   evaluation; make tool effects, side effects, investment, target ranges, and
   recovery legible before committing credits.
4. **Market and biosphere economy.** Give species explicit biosphere demand,
   make every displayed stat affect compatibility, add market signals, and
   explain projected profit and RP before a sale.
5. **Company and research progression.** Tune RP awards/costs, add company
   reputation and milestones, make unlocks change strategies, and surface the
   ledger as progress rather than bookkeeping.
6. **Finish and prove.** Complete settings/about/save flows, polish transitions
   and feedback, migrate old saves, replace verification captures, and compare
   Phase 0/Phase 1 at 1280x720 and 1024x768.

Each step must end in a player-visible vertical slice that passes tests,
Clippy, `publish.ps1`, and interactive WebGL checks before it is committed and
pushed. Internal hardening supports a slice but is never the slice itself.

## Delivery status

- Front door and onboarding: shipped.
- Navigation and visual language: command-deck modes shipped and verified.
- Market/biosphere and company/research depth: six-axis demand, attainable RP,
  reputation ranks, and expanding contract reach shipped.
- Acquisition/workshop decision previews: live buyer routes, best-deal margins,
  six-stat workshop hierarchy, and disclosed salvage recovery shipped.
- Final finish/proof: shipped. The complete onboarding and first-sale journey
  was exercised in the published WebGL build at 1280x720, then Research and
  Company were checked at 1024x768. Phase 0/Phase 1 captures and the visible
  feature comparison are preserved in `docs/PHASE_1_COMPARISON.md`.

## Screen decision briefs — 2026-10-02

These briefs define intended completion work; the shipped history above remains
unchanged. The selected target is 1920x1080 fullscreen only, with normal and
minimum supported canvas sizes both 1920x1080. Support Standard and Large text
(1.15), effective touch targets of at least 44x44 CSS pixels, visible navigation,
dismissal and paging controls, and Macroquad Toolkit layout/input coordinates.
Keep one dominant decision, one supporting area and quiet utilities, with no
more than two or three strong attention regions. Use fixed framing without
pan/zoom. Give cash one relevant home beside spending or closing actions. Keep
Settings, Home and mode tabs visible but subordinate; manual save management
belongs in Company. Retain the existing art and palette. Exact geometry and
type metrics, plus live proof, follow later.

For shared forecast and disclosure rules, use the [settled Plan 3 disclosure table](MILESTONE_3_ACQUISITION_WORKSHOP.md#disclosure-decision--settled-2026-10-02).

### Acquire

| UI_STYLE question | Brief |
| --- | --- |
| Current decision | Decide whether the selected world is worth buying for a current buyer route while preserving enough credits for planned engineering. |
| Dominant focus | The selected opportunity and its six current environmental readings lead; current buyer routes make the contract context clear. |
| Primary action | Lead with Scan when no offers exist. Otherwise put Acquire beside the purchase price and remaining engineering cash, with a plain reason when the purchase is unaffordable. |
| Supporting information | Show the six readings and relevant buyer requirements. Keep route browsing available; label fewer than four of six matches ineligible and say that displayed margins exclude future engineering. |
| Deferred information | Keep unselected offer details and lore quiet until selection. Never defer or conceal purchase price, remaining cash, or another spending risk. |
| Layout and camera | Use a fixed composition with the world dominant, selected route details supporting, and price/reserve beside Acquire. Do not add pan or zoom. |
| Input and feedback | Give offers visible selection and paging controls plus a visible cancel path. On purchase, show the ownership, cash and selection result. |

### Workshop

| UI_STYLE question | Brief |
| --- | --- |
| Current decision | Choose an intervention for the active world and judge its full cost, likely outcome and side effects before applying it. |
| Dominant focus | Keep the active world and one authoritative preview of the selected tool as the two leading areas; use a compact tool picker as support. |
| Primary action | Place Apply beside cost, available and remaining credits, and uncertainty. Show a clear insufficient-funds explanation. |
| Supporting information | Show all primary and side effects, affected current readings and relevant buyer targets. Keep all six readings visible without research gates. Systems Modeling unlocks Low/Heavy intensity; Precision Climate Grid gives exact forecasts. |
| Deferred information | Defer other tools' descriptions and remove duplicate forecasts. In an empty state, lead with Scan. Keep recovery in its own disclosure with investment, recovered credits and loss. |
| Layout and camera | Keep fixed framing, world dominant, a single preview beside Apply and a compact tool picker. Put visible portfolio paging near or below the world; clip tool drawing and input together. |
| Input and feedback | Make tool choice, paging, Confirm salvage and Cancel visible and touchable. Confirm recovery against the intended world; report the changed world/readings/cash and retain the result in the ledger. |

#### Salvage disclosure brief — 2026-10-04

This bounded Workshop disclosure implements the recovery decision above.

| UI_STYLE question | Brief |
| --- | --- |
| Current decision | Keep the selected world or recover the disclosed credits by permanently salvaging it. |
| Dominant focus | The named world and its exact investment, recovery and realized loss form one decision. |
| Primary action | Put CONFIRM SALVAGE beside the financial consequences and permanent-removal notice; provide an equally discoverable CANCEL. |
| Supporting information | Keep the world artwork and full name visible. If the minimum recovery exceeds a small investment, label the result as profit honestly. |
| Deferred information | Dim the Workshop beneath the disclosure; tool forecasts, portfolio browsing and navigation wait until dismissal. |
| Layout and camera | Use a centered overlay in the existing fixed composition at 1920x1080 fullscreen, Standard and Large text, with room for long names and large amounts. |
| Input and feedback | SALVAGE opens without spending or saving. Cancel preserves the world; Confirm validates the intended world and quote, then records recovery once. Block background input and retain the result in the ledger. |

### Alien Market

| UI_STYLE question | Brief |
| --- | --- |
| Current decision | Decide whether to close a deal with the selected buyer using current requirements, eligibility and payout. |
| Dominant focus | Pair current buyer requirements and readable world values with the selected deal; compact buyer summaries support comparison. |
| Primary action | Put eligibility, payout, profit, RP and knowledge rewards beside Close Deal. Distinguish an eligible sale from a hypothetical higher payout and name every failed requirement. |
| Supporting information | Keep buyer selection and concise route summaries available. Surface the facts needed to compare offers without repeating the full environmental table. |
| Deferred information | Defer buyer lore and old deals until selection or Company. Avoid restating environmental readings already visible for the world. |
| Layout and camera | Use a fixed composition with the selected deal and Close Deal together, the world values readable, and buyer choices secondary. Place cash consequences at the action. |
| Input and feedback | Provide visible buyer selection. Explain market refresh and expired selections, requiring a fresh selection after rotation. Confirm a sale with updated ownership, cash and ledger state. |

### Research

| UI_STYLE question | Brief |
| --- | --- |
| Current decision | Choose the next capability the company can earn with its current research and credits. |
| Dominant focus | Keep known research branches and the selected capability central, preserving saved names, prices and order. |
| Primary action | Put exact RP and credit costs, shortages, the named research prerequisite and earned knowledge requirement beside the research action. Make clear that knowledge is progress, not spendable currency. |
| Supporting information | Explain implemented forecast precision and intensity effects. Show the actual branch and unlock relationship without promising unsupported chemistry or stability effects. |
| Deferred information | Put unknown fields in one visible discovery disclosure with a concise hint; show completed descriptions when selected. |
| Layout and camera | Use fixed framing with branches supporting one selected capability and its purchase decision. Keep settings, Home and mode navigation subordinate. |
| Input and feedback | Make branch selection and the disclosure control visible. After purchase, identify the unlocked control or tool and where to use it in Workshop. |

### Company

| UI_STYLE question | Brief |
| --- | --- |
| Current decision | Review company outcomes, locate a saved session, or find an older transaction. |
| Dominant focus | Keep the ledger and selected transaction dominant, with a compact company summary for orientation. |
| Primary action | Make transaction inspection and ledger paging the main actions. Keep Save, Load and confirmed reset in a quiet, separate control group. |
| Supporting information | Make every retained record reachable. Show recorded investment, cash, profit and knowledge details without inventing facts absent from older records. |
| Deferred information | Defer undiscovered knowledge details until inspection. Do not imply that an existing save means the current state has been saved. |
| Layout and camera | Use a fixed ledger-first composition with selected transaction details close to the ledger and save/navigation controls visually separate. |
| Input and feedback | Keep paging and selection visible; preserve the selected page and result details after temporary feedback expires. Explain unavailable Load or failed writes with a reason and a recovery/retry path. |

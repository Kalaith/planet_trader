# Planet Trader

Planet Trader is a planetary trading and terraforming simulation. You run a
frontier brokerage that buys difficult worlds, reshapes their environments for
alien clients, and sells them for a profit.

Every world is a calculated risk. Its purchase price and starting conditions
must be weighed against current buyer demand, the cost of terraforming, and the
credits you need to keep in reserve. A promising planet can become a lucrative
deal; a poor investment may need to be salvaged before it sinks the company.

## How to play

1. **Scan for contracts.** Review a fresh selection of procedurally generated
   planets, including their price, environmental conditions, and best current
   buyer route.
2. **Study the market.** Alien buyers seek different ranges across temperature,
   water, atmosphere, radiation, gravity, and biosphere. A sale requires at
   least four of the six requirements to match.
3. **Acquire a world.** Choose a planet with a plausible route to profit while
   keeping enough credits available for engineering.
4. **Terraform it.** Select the owned world in Workshop, then choose a tool.
   Review all affected readings, side effects, buyer targets and remaining
   credits beside Apply. Early forecasts show ranges; research earns precision.
5. **Close the deal.** Sell to a compatible buyer for credits, research points,
   and reputation. Better matches produce stronger rewards. If a deal becomes
   unworkable, salvage the planet to recover part of your investment.

## Building the company

- Earn non-spendable species knowledge from strong and perfect contracts to
  discover hidden scientific branches, then invest universal research points
  and credits in the revealed capabilities.
- Begin with uncertain, coarse interventions and progress through selectable
  Low / Standard / Heavy intensity to exact late-game climate control.
- Build reputation through successful sales to improve your company rank and
  expand future contract scans from three worlds to as many as five.
- Manage several owned planets and switch the active workshop project as market
  opportunities change.
- Track purchases, engineering costs, sales, and recoveries in the company
  ledger.
- Adapt to rotating alien buyers instead of relying on a single ideal planet
  design.

## Controls

- **Tap or click** visible controls to navigate, buy planets, select tools,
  terraform, research, sell, and salvage.
- Use **Up/Down** to browse Workshop tools and **Previous/Next** to browse
  owned worlds, three per page. A mouse wheel can also navigate either list.
  Select a world to activate it; returning to Workshop reveals its page.
- Save is available from the Company screen, and progress is autosaved after
  important actions. A visible Load control is still tracked in Plan 5.

The title-screen Settings button and Escape pause menu open the same full-window
Settings flow. General holds common display, readability, effects, and audio.
The Company tab keeps orientation restart, reset confirmation, and controls
guidance. Back from Company returns to shared Settings, and Apply or Cancel
returns to the title or pause menu that opened it.

The guided orientation introduces the complete trading cycle using the same
controls as normal play.

The focused Acquire, Workshop, Alien Market, Research, and Company screens use
progressive disclosure: they show the decision and information relevant to the
current task, while unknown science appears only as a concise discovery hint.

### Settings page brief

- **Decision:** change display/audio preferences or review company-level actions.
- **Focus:** the active Settings tab and its relevant controls; no gameplay
  panels remain visible behind the Company page.
- **Primary action:** General edits common preferences; Company offers
  orientation restart and a separately confirmed company reset.
- **Supporting information:** controls guidance stays beside company actions.
  Fullscreen and all common preferences remain in General.
- **Navigation:** title Settings and the Escape menu open the shared page.
  Company Back/Escape returns to that page; Apply/Cancel returns to its caller.
- **Layout/input:** one full-window Settings frame, with the game's Company
  view fitted to its 1280x720 virtual canvas and centered in the actual window.

## Completion plans

### Display target for the current stage

The interface design target remains **1920x1080**. The native window requests
that size without automatically enabling fullscreen. On the current 1920x1080
desktop, Win32 clamps the decorated windowed client to about **1904x1022**. The
game's 16:9 virtual UI centers in that available client area; do not force an
oversize window or change desktop settings to meet the design target.
Fullscreen remains a player-controlled option in General Settings.

Agent verification preference (2026-10-04): keep testing headless, hidden, or
inside the web preview. Do not launch fullscreen windows or invoke browser
fullscreen controls. The hidden harness confirmed native clients of 1904x1022
and 1280x720. Shared Settings PNGs match those dimensions; virtual-UI captures
currently export smaller images (Company Settings 1888x983 and 1264x681;
gameplay fallback 1264x681). Review those as visual captures, not exact-client
evidence. Physical fullscreen and direct touch/input acceptance remain open.

The [Phase 1 screen decision briefs](docs/PHASE_1_DESIGN.md#screen-decision-briefs--2026-10-02)
record the intended Acquire, Workshop, Alien Market, Research and Company
decisions without marking planned UI work as shipped.

See the [milestone completion plans](docs/MILESTONE_PLANS.md) for the remaining
demo work under the six established Phase 1 delivery steps. The
[implementation checklist](TODO.md) retains the outstanding UI and code-standards
tasks; historical delivery and verification records remain in `docs/`.

## Astra lead / Luna worker

The project configuration selects `gpt-6-astra` as lead and one
`planet_trader_luna` worker (`gpt-6-luna`, `xhigh`). Global defaults and permission
settings are inherited unchanged. The reusable
[slice workflow](.agents/skills/planet-trader-slice/SKILL.md) keeps Astra in charge
of scope, design and independent review. The
[first work order](docs/work_orders/PLAN6_DATA_TEST_MIGRATION.md) records the
accepted data-test slice of Plan 6 task 1 (2026-10-02). All retained source tests
now run through the shared production library from `tests/`; later accepted
slices and remaining gates are recorded in [Plan 6](docs/MILESTONE_6_FINISH.md).

Start a new Codex session in this directory with `codex -m gpt-6-astra`, then ask:

> Use $planet-trader-slice to review the first Plan 6 work order read-only with
> one Luna xhigh worker. Report scope and risks; do not implement it.

For a later slice, name its prepared, unimplemented work order:

> Use $planet-trader-slice to implement only
> `<work-order-path>` with one Luna xhigh worker.
> Astra must review the result and stop after this slice.

The same prompt can be used in a project session with Astra selected in the app.
Check the reported runtime model/effort; selecting a model in a file alone does
not prove it ran. This setup starts no implementation campaign and grants no
standing permission. It follows the supported
[project custom-agent mechanism](https://learn.chatgpt.com/docs/agent-configuration/subagents)
and [configuration keys](https://learn.chatgpt.com/docs/config-file/config-reference).

Setup verification (2026-10-01): Codex CLI 0.159.3's configuration reader loaded
the existing trusted project layer with Astra, Luna/xhigh and a one-worker cap.
Both TOML files, the skill validator, local documentation links and Git whitespace
checks passed. A read-only handoff requested Luna/xhigh and returned no scope
corrections; the delegation tools exposed no actual runtime model/effort metadata.
No game code, builds, tests, migration, commits or publishing ran during setup.

# 4. Market and biosphere economy

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-07**.
Historical status: shipped in Phase 1; remaining acceptance below is open.

## Outcome, evidence, and gap

Different planets and buyers create different decisions: sell now, invest again,
hold for another buyer, or recover a loss. [state.rs](../src/state.rs) already
implements six-axis compatibility, a 4/6 sale threshold, profit, RP, knowledge,
and rotating buyer prices. [market_deck.rs](../src/ui/market_deck.rs) repeats
world stats and can badge the highest payout regardless of eligibility.
Refresh clears selection without persistent timing context. Existing tests cover
rules; neither those nor old screenshots establish repeated strategic variety.

## Scope and dependencies

Clarify existing offers and tune existing values only when evidence warrants it.
No new buyer simulation, market events, commodities, axes, or content expansion.
Plan 3 supplies honest investment/forecast feedback; Plan 2 supplies layout;
Plan 6 supplies migrated tests and validation. Plan 5 supplies the research
payoff for replay sessions.

## Ordered tasks

1. Centralize named eligibility/quote results in `src/state.rs` or cohesive
   named child modules. Use them in `src/ui.rs`, acquisition, Workshop, and
   Market: distinguish hypothetical payout, eligible sale, and profit after all
   investment. Keep authoritative sale validation at action time.
2. **UI-07:** recompose `src/ui/market_deck.rs` around compact buyer choices and
   one selected six-axis comparison. Put payout, margin, RP, knowledge, and
   match failures beside Close Deal; explain failures with text/symbols as well
   as color. Remove duplicate stats, reward blocks, and unsupported BEST PAYOUT
   implications; affected copy belongs in toolkit-loaded JSON.
3. Expose quiet refresh timing/state from `src/game.rs` through `UiContext`.
   Invalidate expired selection visibly, reject stale buyer actions, and preserve
   active-orientation pause. Test return from Workshop and another mode while
   quotes rotate; do not silently sell to a replacement buyer.
4. Build reproducible deal fixtures in `tests/` from existing types/data. Compare
   at least three distinct situations: a low-investment 4/6 exit versus quality
   rewards; a hot/dry versus cold/wet buyer route with conflicting tool effects;
   and a poor investment where holding or salvage competes with further spending.
   Include biosphere-sensitive demand. These are verification situations, not
   new content or guaranteed profitable routes.
5. Play those decisions, then ordinary generated deals. If one route repeatedly
   dominates, tune [species](../assets/data/alien_species.json),
   [planet types](../assets/data/planet_types.json),
   [tools](../assets/data/terraforming_tools.json), and validated economy settings.
   Move relevant hardcoded generation/reward values into typed JSON first;
   retain prices and starting capital until evidence justifies changes.

## Acceptance and verification

- [ ] **Automated:** cover 3/6 rejection and 4/6 acceptance, six-axis/biosphere
  boundaries, investment and reward accounting, stale quote rejection, and
  selected-route ranking including negative margins and an ineligible top payout.
- [ ] **Real browser:** inspect a quote through an actual refresh and return from
  Workshop; selection expiry is understandable after the toast and cannot sell
  stale terms. Verify tutorial refresh suspension and touch-only comparison.
- [ ] **Human playtest:** over at least three contrasting deals, players explain
  why they stopped, invested, switched buyer, held, or salvaged. Decisions differ
  because of worlds, demand, costs, or knowledge goals; a universally repeated
  tool sequence is a failed variety gate, even if all deals are profitable.
- [ ] Record cash, investment, matches, chosen intervention, rejected alternative,
  and player reasoning. Use Plan 6's repeat-session protocol to judge interest;
  automated profitability is not proof of fun.
- [ ] Complete 1920x1080 fullscreen Standard/Large-text review, checks/publish, and Market captures.

## Risks and decisions

Free rescans or cheap interventions may dominate; inspect actual play before
adding restrictions. Thirty-second rotation may create pressure or confusion;
tune the existing interval if observed, without inventing a new time system.
No additional product decision is required before collecting this evidence.

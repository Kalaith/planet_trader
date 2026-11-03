//! Quoted salvage, confirmation lifecycle, and action-isolation regressions.

use state_data::test_data;

#[path = "support/state_data.rs"]
mod state_data;

use planet_trader::game::SalvageConfirmation;
use planet_trader::state::{compatibility, GameSession, Planet};
use planet_trader::ui::{portfolio_page, portfolio_page_for_world, UiAction};

#[test]
fn quote_matches_normalized_investment_rounding_and_minimum_recovery() {
    let data = test_data();
    let mut session = session_with_planet(&data, test_planet(&data));
    let cases = [
        (1_000, 1_000, 1_000, 250, -750),
        (1_000, 1_602, 1_602, 401, -1_201),
        (600, 0, 600, 150, -450),
        (50, 50, 50, 100, 50),
    ];

    for (purchase_cost, stored_investment, normalized, recovery, result) in cases {
        session.planets[0].purchase_price = purchase_cost;
        session.planets[0].invested_cost = stored_investment;
        let quote = session
            .current_salvage_quote()
            .expect("an owned selected world should have a quote");

        assert_eq!(quote.purchase_cost, purchase_cost);
        assert_eq!(quote.invested_cost, normalized);
        assert_eq!(quote.recovery_credits, recovery);
        assert_eq!(quote.realized_profit, result);
    }
}

#[test]
fn opening_and_cancelling_preserves_session_and_filters_the_entire_modal_batch() {
    let data = test_data();
    let session = session_with_planet(&data, test_planet(&data));
    let before = save_snapshot(&session);
    let mut confirmation = SalvageConfirmation::default();

    confirmation.open(&session).unwrap();
    let disclosed = confirmation.quote().unwrap().clone();
    assert_eq!(
        confirmation.open(&session),
        Err("A salvage decision is already open.".to_owned())
    );

    let confirm_batch = confirmation.filter_action_batch(vec![
        UiAction::Save,
        UiAction::ConfirmSalvage,
        UiAction::ApplyTool("heat-generator".to_owned()),
        UiAction::DeleteSave,
    ]);
    assert_eq!(confirm_batch, vec![UiAction::ConfirmSalvage]);
    let cancel_batch = confirmation.filter_action_batch(vec![
        UiAction::Load,
        UiAction::CancelSalvage,
        UiAction::SelectPlanet("other-world".to_owned()),
    ]);
    assert_eq!(cancel_batch, vec![UiAction::CancelSalvage]);

    confirmation.cancel();
    assert!(!confirmation.is_open());
    assert_eq!(disclosed.planet.id, "owned-test-world");
    assert_eq!(save_snapshot(&session), before);
    assert_eq!(
        SalvageConfirmation::default().filter_action_batch(vec![
            UiAction::Save,
            UiAction::ScrapPlanet,
            UiAction::Load,
        ]),
        vec![UiAction::ScrapPlanet]
    );
}

#[test]
fn confirmation_salvages_the_quoted_world_once_and_round_trips_its_ledger() {
    let data = test_data();
    let mut session = portfolio_session(&data, 2);
    let intended_id = session.planets[0].id.clone();
    let remaining_id = session.planets[1].id.clone();
    session.current_planet_id = Some(intended_id.clone());
    let credits_before = session.credits;
    let research_before = session.research_points;
    let reputation_before = session.reputation;
    let mut confirmation = SalvageConfirmation::default();
    confirmation.open(&session).unwrap();
    let quote = confirmation.quote().unwrap().clone();

    confirmation.confirm(&mut session).unwrap();

    assert!(!confirmation.is_open());
    assert_eq!(session.credits, credits_before + quote.recovery_credits);
    assert_eq!(session.current_planet_id, None);
    assert_eq!(session.planets.len(), 1);
    assert_eq!(session.planets[0].id, remaining_id);
    assert!(!session
        .planets
        .iter()
        .any(|planet| planet.id == intended_id));
    assert_eq!(session.stats.planets_salvaged, 1);
    assert_eq!(session.stats.total_revenue, quote.recovery_credits);
    assert_eq!(session.stats.total_profit, quote.realized_profit);
    assert_eq!(session.research_points, research_before);
    assert_eq!(session.reputation, reputation_before);
    let trade = session.trade_history.last().unwrap();
    assert_eq!(trade.transaction_type, "salvage");
    assert_eq!(trade.planet_id, intended_id);
    assert_eq!(trade.invested_cost, quote.invested_cost);
    assert_eq!(trade.sale_price, quote.recovery_credits);
    assert_eq!(trade.profit, quote.realized_profit);
    assert_eq!(trade.knowledge_award, 0);

    let saved = session.to_save("1.0.0");
    let loaded = GameSession::from_save(saved, &data);
    assert_eq!(loaded.credits, session.credits);
    assert_eq!(loaded.planets, session.planets);
    assert_eq!(loaded.stats, session.stats);
    assert_eq!(loaded.trade_history, session.trade_history);
    let after_first_confirmation = save_snapshot(&session);
    assert!(confirmation.confirm(&mut session).is_err());
    assert_eq!(save_snapshot(&session), after_first_confirmation);
}

#[test]
fn stale_selection_removal_investment_or_stopped_session_rejects_and_consumes_quote() {
    for stale_case in ["selection", "removed", "investment", "stopped"] {
        let data = test_data();
        let mut session = portfolio_session(&data, 2);
        let mut confirmation = SalvageConfirmation::default();
        confirmation.open(&session).unwrap();
        match stale_case {
            "selection" => session.current_planet_id = Some("owned-world-1".to_owned()),
            "removed" => {
                session.planets.remove(0);
            }
            "investment" => session.planets[0].invested_cost += 1,
            "stopped" => session.game_started = false,
            _ => unreachable!(),
        }
        let before_rejected_confirmation = save_snapshot(&session);

        assert!(confirmation.confirm(&mut session).is_err(), "{stale_case}");
        assert!(!confirmation.is_open(), "{stale_case}");
        assert_eq!(save_snapshot(&session), before_rejected_confirmation);
    }

    let data = test_data();
    let mut session = session_with_planet(&data, test_planet(&data));
    let before = save_snapshot(&session);
    assert!(SalvageConfirmation::default()
        .confirm(&mut session)
        .is_err());
    assert_eq!(save_snapshot(&session), before);
}

#[test]
fn zero_cash_without_an_eligible_buyer_still_allows_recovery_and_last_page_clamps() {
    let data = test_data();
    let mut session = portfolio_session(&data, 4);
    let selected_index = 3;
    let selected_id = session.planets[selected_index].id.clone();
    session.current_planet_id = Some(selected_id.clone());
    session.credits = 0;
    for buyer in &mut session.alien_buyers {
        buyer.temp_range = [1_000.0, 1_001.0];
        buyer.atmo_range = [1_000.0, 1_001.0];
        buyer.water_range = [1_000.0, 1_001.0];
        buyer.grav_range = [1_000.0, 1_001.0];
        buyer.rad_range = [1_000.0, 1_001.0];
        buyer.bio_range = [1_000.0, 1_001.0];
    }
    assert!(session
        .alien_buyers
        .iter()
        .all(|buyer| compatibility(&session.planets[selected_index], buyer) < 0.6));

    let previous_page = portfolio_page_for_world(session.planets.len(), Some(selected_index));
    assert_eq!(previous_page.first_index, 3);
    let mut confirmation = SalvageConfirmation::default();
    confirmation.open(&session).unwrap();
    let quote = confirmation.quote().unwrap().clone();
    confirmation.confirm(&mut session).unwrap();

    assert_eq!(session.credits, quote.recovery_credits);
    assert_eq!(session.planets.len(), 3);
    assert!(!session
        .planets
        .iter()
        .any(|planet| planet.id == selected_id));
    assert_eq!(session.current_planet_id, None);
    let after_removal_page = portfolio_page(session.planets.len(), previous_page.first_index);
    assert_eq!(after_removal_page.first_index, 0);
    assert_eq!(after_removal_page.end_index, 3);
    assert_eq!(after_removal_page.total, 3);
}

fn portfolio_session(data: &planet_trader::data::GameData, count: usize) -> GameSession {
    let mut session = GameSession::new(data);
    session.game_started = true;
    for index in 0..count {
        let mut planet = test_planet(data);
        planet.id = format!("owned-world-{index}");
        planet.name = format!("Owned World {index}");
        planet.purchase_price = 1_000 + index as i64 * 100;
        planet.invested_cost = planet.purchase_price;
        session.planets.push(planet);
    }
    session.current_planet_id = session.planets.first().map(|planet| planet.id.clone());
    session.stats.total_spend = session
        .planets
        .iter()
        .map(|planet| planet.purchase_price)
        .sum();
    session.stats.planets_purchased = count as u32;
    session
}

fn session_with_planet(data: &planet_trader::data::GameData, planet: Planet) -> GameSession {
    let mut session = GameSession::new(data);
    session.game_started = true;
    session.current_planet_id = Some(planet.id.clone());
    session.stats.total_spend = planet.purchase_price;
    session.planets.push(planet);
    session
}

fn test_planet(data: &planet_trader::data::GameData) -> Planet {
    Planet {
        id: "owned-test-world".to_owned(),
        planet_type: data.planet_types[0].clone(),
        name: "Testia".to_owned(),
        temperature: 20.0,
        atmosphere: 1.0,
        water: 0.5,
        gravity: 1.0,
        radiation: 0.1,
        biosphere: 0.0,
        purchase_price: 1_000,
        invested_cost: 1_000,
        color: "#336699".to_owned(),
    }
}

fn save_snapshot(session: &GameSession) -> serde_json::Value {
    serde_json::to_value(session.to_save("1.0.0")).expect("save snapshot should serialize")
}

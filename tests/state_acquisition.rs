//! Acquisition and contract selection state regressions.

use state_data::test_data;

#[path = "support/state_data.rs"]
mod state_data;

use planet_trader::data::GameData;
use planet_trader::state::GameSession;

#[test]
fn purchase_spends_credits_and_selects_owned_planet() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    let starting_credits = session.credits;
    let price = session.planet_options[0].purchase_price;

    session.purchase_planet(&id).unwrap();

    assert_eq!(session.planets.len(), 1);
    assert_eq!(session.credits, starting_credits - price);
    session.select_planet(&id).unwrap();
    assert_eq!(session.current_planet_id.as_deref(), Some(id.as_str()));
}

#[test]
fn reputation_expands_frontier_contract_reach() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;

    session.open_purchase_modal(&data).unwrap();
    assert_eq!(session.planet_options.len(), 3);
    session.close_purchase_modal();

    session.reputation = 25;
    session.open_purchase_modal(&data).unwrap();
    assert_eq!(session.planet_options.len(), 4);
    session.close_purchase_modal();

    session.reputation = 60;
    session.open_purchase_modal(&data).unwrap();
    assert_eq!(session.planet_options.len(), 5);
}

#[test]
fn purchase_modal_requires_start_and_can_be_closed() {
    let data = test_data();
    let mut session = GameSession::new(&data);

    assert!(session.open_purchase_modal(&data).is_err());
    assert!(!session.planet_modal_open);

    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    assert!(session.planet_modal_open);
    assert!(!session.planet_options.is_empty());

    session.close_purchase_modal();
    assert!(!session.planet_modal_open);
}

#[test]
fn unaffordable_purchase_preserves_offer_and_session() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let planet_id = session.planet_options[0].id.clone();
    let price = session.planet_options[0].purchase_price;
    let options_before = session.planet_options.clone();
    session.credits = price - 1;

    assert!(session.purchase_planet(&planet_id).is_err());
    assert_eq!(session.planet_options, options_before);
    assert!(session.planets.is_empty());
    assert_eq!(session.credits, price - 1);
    assert!(session.trade_history.is_empty());
}

#[test]
fn one_scan_uses_distinct_contract_names() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.reputation = 120;
    session.open_purchase_modal(&data).unwrap();
    let mut names: Vec<_> = session
        .planet_options
        .iter()
        .map(|planet| planet.name.as_str())
        .collect();
    names.sort_unstable();
    names.dedup();

    assert_eq!(names.len(), session.planet_options.len());
}

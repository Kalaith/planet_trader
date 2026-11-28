//! Market pricing, sale, and salvage state regressions.

use state_data::test_data;

#[path = "support/state_data.rs"]
mod state_data;

use planet_trader::state::{compatibility, compatibility_matches, sale_price, GameSession};

#[test]
fn sale_requires_four_matching_requirements_and_removes_planet() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    session.alien_buyers[0].temp_range = [999.0, 1_000.0];
    session.alien_buyers[0].atmo_range = [999.0, 1_000.0];
    let buyer_id = session.alien_buyers[0].id;
    assert_eq!(
        compatibility_matches(compatibility(
            session.current_planet().unwrap(),
            &session.alien_buyers[0],
        )),
        4
    );
    let sale_price = sale_price(session.current_planet().unwrap(), &session.alien_buyers[0]);
    let before = session.credits;

    session.sell_planet(buyer_id).unwrap();

    assert!(session.planets.is_empty());
    assert!(session.current_planet_id.is_none());
    assert_eq!(session.credits, before + sale_price);
    assert_eq!(session.stats.planets_sold, 1);
    assert_eq!(session.stats.total_revenue, sale_price);
    assert!(session.research_points >= 20);
    assert!(session.reputation > 0);
    assert_eq!(session.trade_history.len(), 2);
    assert_eq!(session.trade_history[1].sale_price, sale_price);
}

#[test]
fn incompatible_sale_is_rejected_without_mutating_session() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    session.alien_buyers[0].temp_range = [999.0, 1_000.0];
    session.alien_buyers[0].atmo_range = [999.0, 1_000.0];
    session.alien_buyers[0].water_range = [999.0, 1_000.0];
    let buyer_id = session.alien_buyers[0].id;
    let credits_before = session.credits;
    let planet_count_before = session.planets.len();
    let history_len_before = session.trade_history.len();

    assert!(session.sell_planet(buyer_id).is_err());
    assert_eq!(session.credits, credits_before);
    assert_eq!(session.planets.len(), planet_count_before);
    assert_eq!(session.trade_history.len(), history_len_before);
    assert_eq!(session.current_planet_id.as_deref(), Some(id.as_str()));
}

#[test]
fn authored_species_drive_market_prices() {
    let data = test_data();
    let session = GameSession::new(&data);
    let buyer = &session.alien_buyers[0];

    assert_eq!(buyer.name, "Test Species");
    assert_eq!(buyer.base_price, 6_000);
    assert!((4_500..=7_500).contains(&buyer.current_price));
}

#[test]
fn compatibility_changes_sale_price() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();

    let planet = session.current_planet().unwrap().clone();
    let buyer = session.alien_buyers[0].clone();
    let full_price = sale_price(&planet, &buyer);
    let mut poor_buyer = buyer.clone();
    poor_buyer.temp_range = [999.0, 1_000.0];
    let poor_price = sale_price(&planet, &poor_buyer);

    assert!(full_price > poor_price);
    assert_eq!(
        full_price,
        (buyer.current_price as f32 * 2.0).round() as i64
    );
}

#[test]
fn salvage_recovers_part_of_investment_and_records_loss() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    let invested = session.current_planet().unwrap().invested_cost;
    let before = session.credits;

    session.salvage_current_planet().unwrap();

    let salvage = ((invested as f32) * 0.25).round().max(100.0) as i64;
    assert_eq!(session.credits, before + salvage);
    assert!(session.planets.is_empty());
    assert_eq!(session.stats.planets_salvaged, 1);
    assert_eq!(session.trade_history[1].transaction_type, "salvage");
}

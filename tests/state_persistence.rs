//! Save migration and round-trip state regressions.

use state_data::test_data;

#[path = "support/state_data.rs"]
mod state_data;

use planet_trader::state::{migrate_save_value, GameSession, TutorialStep};

#[test]
fn save_round_trip_preserves_market_and_trade_state() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    session.research_points = 27;
    session.reputation = 33;
    session
        .completed_research
        .push("Cryo Engineering".to_owned());

    let saved = session.to_save("1.1.0");
    let loaded = GameSession::from_save(saved, &data);

    assert_eq!(loaded.current_planet_id, session.current_planet_id);
    assert_eq!(loaded.planets, session.planets);
    assert_eq!(loaded.stats, session.stats);
    assert_eq!(loaded.trade_history, session.trade_history);
    assert_eq!(loaded.alien_buyers, session.alien_buyers);
    assert_eq!(loaded.research_points, session.research_points);
    assert_eq!(loaded.reputation, session.reputation);
    assert_eq!(loaded.completed_research, session.completed_research);
    assert_eq!(loaded.tutorial_step, session.tutorial_step);
}

#[test]
fn loading_save_canonicalizes_research_progression() {
    let data = test_data();
    let session = GameSession::new(&data);
    let mut save = session.to_save("1.1.0");
    save.completed_research = vec![
        "Cryo Engineering".to_owned(),
        "Unknown Node".to_owned(),
        "Cryo Engineering".to_owned(),
    ];

    let loaded = GameSession::from_save(save, &data);

    assert_eq!(
        loaded.completed_research,
        vec!["Cryo Engineering".to_owned()]
    );
    assert!(loaded.research_is_complete("Cryo Engineering"));
}

#[test]
fn legacy_planets_receive_their_purchase_cost_as_investment() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    let mut legacy_planet = session.planets[0].clone();
    legacy_planet.invested_cost = 0;

    let migrated = migrate_save_value(
        Some("1.0.0".to_owned()),
        serde_json::json!({
            "game_started": true,
            "credits": session.credits,
            "planets": [legacy_planet]
        }),
        &data.config,
    )
    .unwrap();
    let loaded = GameSession::from_save(migrated, &data);

    assert_eq!(
        loaded.planets[0].invested_cost,
        loaded.planets[0].purchase_price
    );
}

#[test]
fn legacy_save_migrates_to_current_shape() {
    let data = test_data();
    let value = serde_json::json!({
        "credits": 42,
        "game_started": true
    });

    let migrated = migrate_save_value(Some("0.1.0".to_owned()), value, &data.config).unwrap();

    assert_eq!(migrated.version, "1.0.0");
    assert_eq!(migrated.credits, 42);
    assert!(migrated.game_started);
    assert_eq!(migrated.tutorial_step, TutorialStep::Complete);
}

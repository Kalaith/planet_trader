//! Terraforming effects, intensity, and forecast state regressions.

use state_data::test_data;

#[path = "support/state_data.rs"]
mod state_data;

use planet_trader::data::Tool;
use planet_trader::state::{compatibility, forecast_range, GameSession, ToolIntensity};
use std::collections::HashMap;

#[test]
fn tool_applies_primary_and_side_effects_with_bounds() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();

    let mut effect = HashMap::new();
    effect.insert("temperature".to_owned(), 10.0);
    let mut side_effects = HashMap::new();
    side_effects.insert("water".to_owned(), -0.2);
    let tool = Tool {
        id: "heat-generator".to_owned(),
        name: "Heat Generator".to_owned(),
        category: "temperature".to_owned(),
        effect,
        side_effects,
        cost: 100,
        tier: 1,
        unlocked: true,
        upgrade_required: None,
        description: "Test tool".to_owned(),
    };
    let before = session.current_planet().unwrap().clone();

    session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard)
        .unwrap();
    let after = session.current_planet().unwrap();

    assert!((after.temperature - (before.temperature + 10.0)).abs() < f32::EPSILON);
    assert!((after.water - (before.water - 0.2)).abs() < f32::EPSILON);
    assert_eq!(after.invested_cost, before.purchase_price + 100);
    assert_eq!(session.credits, 10_000 - before.purchase_price - 100);
    assert_eq!(session.stats.total_spend, before.purchase_price + 100);
}

#[test]
fn biological_tool_updates_and_persists_biosphere() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    let mut effect = HashMap::new();
    effect.insert("biosphere".to_owned(), 1.0);
    let tool = Tool {
        id: "bio-seeder".to_owned(),
        name: "Bio-Seeder Pods".to_owned(),
        category: "biological".to_owned(),
        effect,
        side_effects: HashMap::new(),
        cost: 400,
        tier: 3,
        unlocked: true,
        upgrade_required: None,
        description: "Test biological tool".to_owned(),
    };

    assert_eq!(session.current_planet().unwrap().biosphere, 0.0);
    session.alien_buyers[0].bio_range = [0.8, 1.2];
    let before_score = compatibility(session.current_planet().unwrap(), &session.alien_buyers[0]);
    session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard)
        .unwrap();
    assert_eq!(session.current_planet().unwrap().biosphere, 1.0);
    let after_score = compatibility(session.current_planet().unwrap(), &session.alien_buyers[0]);
    assert!(after_score > before_score);

    let loaded = GameSession::from_save(session.to_save("1.1.0"), &data);
    assert_eq!(loaded.current_planet().unwrap().biosphere, 1.0);
}

#[test]
fn tool_intensity_scales_cost_and_environmental_change() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    let before_temp = session.current_planet().unwrap().temperature;
    let before_credits = session.credits;
    let tool = Tool {
        id: "test-heat".to_owned(),
        name: "Test Heat".to_owned(),
        category: "temperature".to_owned(),
        effect: HashMap::from([("temperature".to_owned(), 10.0)]),
        side_effects: HashMap::new(),
        cost: 100,
        tier: 1,
        unlocked: true,
        upgrade_required: None,
        description: "Test".to_owned(),
    };

    session
        .apply_tool_with_intensity(&tool, ToolIntensity::Low)
        .unwrap();

    assert_eq!(
        session.current_planet().unwrap().temperature,
        before_temp + 5.0
    );
    assert_eq!(session.credits, before_credits - 50);
}

#[test]
fn better_analysis_narrows_forecasts_to_exact_results() {
    let early = forecast_range(12.0, 0);
    let modeled = forecast_range(12.0, 2);
    let exact = forecast_range(12.0, 3);

    assert!(early.1 - early.0 > modeled.1 - modeled.0);
    assert_eq!(exact, (12.0, 12.0));
}

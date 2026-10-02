//! State mutation guard regressions.

use state_data::test_data;

#[path = "support/state_data.rs"]
mod state_data;

use planet_trader::data::Tool;
use planet_trader::state::{GameSession, Planet, ToolIntensity};
use std::collections::HashMap;

#[test]
fn tool_use_requires_an_active_planet() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    let starting_credits = session.credits;
    let tool = Tool {
        id: "heat-generator".to_owned(),
        name: "Heat Generator".to_owned(),
        category: "temperature".to_owned(),
        effect: HashMap::new(),
        side_effects: HashMap::new(),
        cost: 100,
        tier: 1,
        unlocked: true,
        upgrade_required: None,
        description: "Test tool".to_owned(),
    };

    assert!(session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard)
        .is_err());
    assert_eq!(session.credits, starting_credits);
}

#[test]
fn locked_tool_use_preserves_planet_and_credits() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    let tool = Tool {
        id: "ice-comet".to_owned(),
        name: "Ice Comet Bombardment".to_owned(),
        category: "water".to_owned(),
        effect: HashMap::new(),
        side_effects: HashMap::new(),
        cost: 200,
        tier: 2,
        unlocked: false,
        upgrade_required: Some("Cryo Engineering".to_owned()),
        description: "Test locked tool".to_owned(),
    };
    let planet_before = session.current_planet().unwrap().clone();
    let credits_before = session.credits;

    assert!(session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard)
        .is_err());
    assert_eq!(session.current_planet().unwrap(), &planet_before);
    assert_eq!(session.credits, credits_before);
}

#[test]
fn low_credit_tool_use_preserves_planet_and_credits() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    let mut effect = HashMap::new();
    effect.insert("temperature".to_owned(), 10.0);
    let tool = Tool {
        id: "heat-generator".to_owned(),
        name: "Heat Generator".to_owned(),
        category: "temperature".to_owned(),
        effect,
        side_effects: HashMap::new(),
        cost: 100,
        tier: 1,
        unlocked: true,
        upgrade_required: None,
        description: "Test tool".to_owned(),
    };
    session.credits = tool.cost - 1;
    let planet_before = session.current_planet().unwrap().clone();
    let credits_before = session.credits;

    assert!(session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard)
        .is_err());
    assert_eq!(session.current_planet().unwrap(), &planet_before);
    assert_eq!(session.credits, credits_before);
}

#[test]
fn gameplay_actions_require_a_started_session() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    let planet = Planet::from_type(
        "planet-test".to_owned(),
        data.planet_types[0].clone(),
        "Testia".to_owned(),
    );
    let planet_id = planet.id.clone();
    session.planets.push(planet);
    session.current_planet_id = Some(planet_id.clone());
    let tool = Tool {
        id: "test-tool".to_owned(),
        name: "Test Tool".to_owned(),
        category: "temperature".to_owned(),
        effect: HashMap::new(),
        side_effects: HashMap::new(),
        cost: 100,
        tier: 1,
        unlocked: true,
        upgrade_required: None,
        description: "Test tool".to_owned(),
    };
    let buyer_id = session.alien_buyers[0].id;
    let offer = Planet::from_type(
        "planet-offer".to_owned(),
        data.planet_types[0].clone(),
        "Offeria".to_owned(),
    );
    let offer_id = offer.id.clone();
    session.planet_options.push(offer);

    assert!(session.purchase_planet(&offer_id).is_err());
    assert!(session.select_planet(&planet_id).is_err());
    assert!(session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard)
        .is_err());
    assert!(session.complete_research(&data.research[0]).is_err());
    assert!(session.sell_planet(buyer_id).is_err());
    assert!(session.salvage_current_planet().is_err());
    assert_eq!(session.credits, data.config.starting_credits);
    assert!(session.completed_research.is_empty());
    assert_eq!(session.planets.len(), 1);
    assert_eq!(session.planet_options.len(), 1);
}

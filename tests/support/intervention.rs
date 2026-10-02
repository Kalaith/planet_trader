//! Focused fixtures shared by intervention and guard integration tests.

use planet_trader::data::{GameData, Tool};
use planet_trader::state::{GameSession, Planet};
use std::collections::HashMap;

pub fn test_planet(data: &GameData) -> Planet {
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

pub fn session_with_planet(data: &GameData, planet: Planet) -> GameSession {
    let mut session = GameSession::new(data);
    session.game_started = true;
    session.current_planet_id = Some(planet.id.clone());
    session.stats.total_spend = planet.invested_cost;
    session.planets.push(planet);
    session
}

pub fn test_tool(
    effect: HashMap<String, f32>,
    side_effects: HashMap<String, f32>,
    cost: i64,
) -> Tool {
    Tool {
        id: "test-intervention".to_owned(),
        name: "Test Intervention".to_owned(),
        category: "temperature".to_owned(),
        effect,
        side_effects,
        cost,
        tier: 1,
        unlocked: true,
        upgrade_required: None,
        description: "Test intervention".to_owned(),
    }
}

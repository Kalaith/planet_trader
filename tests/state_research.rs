//! Research and progression state regressions.

use state_data::test_data;

#[path = "support/state_data.rs"]
mod state_data;

use planet_trader::data::{GameData, ResearchDef, Tool};
use planet_trader::state::{tool_is_locked, GameSession};
use std::collections::HashMap;

#[test]
fn research_points_unlock_matching_advanced_tool() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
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

    assert!(tool_is_locked(&tool, &session.completed_research));
    session.research_points = 20;
    session.complete_research(&data.research[0]).unwrap();

    assert!(!tool_is_locked(&tool, &session.completed_research));
    assert_eq!(session.research_points, 0);
}

#[test]
fn research_requires_enough_points_and_cannot_repeat() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;

    assert!(session.complete_research(&data.research[0]).is_err());
    session.research_points = 20;
    session.complete_research(&data.research[0]).unwrap();
    assert!(session.complete_research(&data.research[0]).is_err());
}

#[test]
fn perfect_sales_build_species_knowledge_and_reveal_hidden_fields() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.open_purchase_modal(&data).unwrap();
    let id = session.planet_options[0].id.clone();
    session.purchase_planet(&id).unwrap();
    session.select_planet(&id).unwrap();
    let buyer_id = session.alien_buyers[0].id;

    session.sell_planet(buyer_id).unwrap();

    assert_eq!(session.knowledge("hydrology"), 3);
    assert_eq!(session.trade_history.last().unwrap().knowledge_award, 3);
    let hidden_node = ResearchDef {
        name: "Ice Science".to_owned(),
        category: "Hydrology".to_owned(),
        rp_cost: 10,
        unlocks_tool: false,
        description: "Test".to_owned(),
        branch: "hydrology".to_owned(),
        credit_cost: 100,
        knowledge_required: 2,
        prerequisite: None,
        reveals: None,
        tier: 1,
        hint: "Oceanic clients".to_owned(),
    };
    assert!(session.research_is_discovered(&hidden_node));
}

#[test]
fn research_spends_rp_and_credits_and_honours_prerequisites() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    session.research_points = 30;
    session.credits = 1_000;
    let mut node = data.research[0].clone();
    node.rp_cost = 20;
    node.credit_cost = 400;
    node.prerequisite = Some("Earlier Study".to_owned());

    assert!(session.complete_research(&node).is_err());
    session.completed_research.push("Earlier Study".to_owned());
    session.complete_research(&node).unwrap();

    assert_eq!(session.research_points, 10);
    assert_eq!(session.credits, 600);
}

#[test]
fn complete_research_catalogue_unlocks_every_advanced_tool() {
    let data = GameData::load().unwrap();
    let completed: Vec<_> = data.research.iter().map(|node| node.name.clone()).collect();
    let locked: Vec<_> = data
        .terraforming_tools
        .iter()
        .filter(|tool| tool_is_locked(tool, &completed))
        .map(|tool| tool.name.as_str())
        .collect();

    assert!(locked.is_empty(), "still locked: {locked:?}");
}

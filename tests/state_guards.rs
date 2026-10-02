//! State mutation guard regressions.

use state_data::test_data;

#[path = "support/intervention.rs"]
mod intervention;
#[path = "support/state_data.rs"]
mod state_data;

use intervention::{session_with_planet, test_planet, test_tool};
use planet_trader::data::Tool;
use planet_trader::state::{tool_intensity_is_available, GameSession, Planet, ToolIntensity};
use std::collections::HashMap;

#[test]
fn tool_use_requires_an_active_planet() {
    let data = test_data();
    let mut session = GameSession::new(&data);
    session.game_started = true;
    let starting_credits = session.credits;
    let tool = test_tool(HashMap::new(), HashMap::new(), 100);

    assert!(session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap_err()
        .contains("Select a planet"));
    assert_eq!(session.credits, starting_credits);
}

#[test]
fn locked_tool_use_preserves_planet_and_credits() {
    let data = test_data();
    let mut session = session_with_planet(&data, test_planet(&data));
    let mut tool = test_tool(
        HashMap::from([("water".to_owned(), 0.2)]),
        HashMap::new(),
        200,
    );
    tool.name = "Ice Comet Bombardment".to_owned();
    tool.unlocked = false;
    tool.upgrade_required = Some("Cryo Engineering".to_owned());
    let planet_before = session.current_planet().unwrap().clone();
    let credits_before = session.credits;
    let spending_before = session.stats.total_spend;

    assert!(session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap_err()
        .contains("is locked"));
    assert_eq!(session.current_planet().unwrap(), &planet_before);
    assert_eq!(session.credits, credits_before);
    assert_eq!(session.stats.total_spend, spending_before);
}

#[test]
fn locked_intensities_are_blocked_until_the_configured_analysis_level() {
    let data = test_data();
    let tool = test_tool(
        HashMap::from([("temperature".to_owned(), 10.0)]),
        HashMap::new(),
        100,
    );
    let intensities = [
        ToolIntensity::Low,
        ToolIntensity::Standard,
        ToolIntensity::Heavy,
    ];
    for level in 0..=3 {
        for intensity in intensities {
            let mut session = session_with_planet(&data, test_planet(&data));
            if level > 0 {
                session.completed_research =
                    vec![data.engineering_rules.analysis_research[level - 1].clone()];
            }
            assert_intensity_case(&data, &mut session, &tool, intensity, level);
        }
    }
}

#[test]
fn insufficient_credits_forecast_deficit_and_execution_preserves_ledger() {
    let data = test_data();
    let mut session = session_with_planet(&data, test_planet(&data));
    let tool = test_tool(
        HashMap::from([("temperature".to_owned(), 10.0)]),
        HashMap::new(),
        100,
    );
    session.credits = 99;
    let planet_before = session.current_planet().unwrap().clone();
    let credits_before = session.credits;
    let spending_before = session.stats.total_spend;
    let forecast = session
        .forecast_intervention(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap();

    assert_eq!(forecast.current_credits, 99);
    assert_eq!(forecast.remaining_credits, -1);
    assert_eq!(
        session
            .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
            .unwrap_err(),
        "Not enough credits!"
    );
    assert_eq!(session.current_planet().unwrap(), &planet_before);
    assert_eq!(session.credits, credits_before);
    assert_eq!(session.stats.total_spend, spending_before);
}

#[test]
fn stale_selected_world_is_rejected_without_changing_accounting() {
    let data = test_data();
    let mut session = session_with_planet(&data, test_planet(&data));
    let tool = test_tool(
        HashMap::from([("temperature".to_owned(), 1.0)]),
        HashMap::new(),
        10,
    );
    session.planets.clear();
    let credits_before = session.credits;
    let spend_before = session.stats.total_spend;

    assert_eq!(
        session
            .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
            .unwrap_err(),
        "That planet is no longer in your inventory."
    );
    assert_eq!(session.credits, credits_before);
    assert_eq!(session.stats.total_spend, spend_before);
}

#[test]
fn unrepresentable_ledgers_share_error_and_do_not_mutate() {
    for overflow_in_investment in [true, false] {
        let data = test_data();
        let mut session = session_with_planet(&data, test_planet(&data));
        let tool = test_tool(
            HashMap::from([("temperature".to_owned(), 1.0)]),
            HashMap::new(),
            1,
        );
        if overflow_in_investment {
            session.planets[0].invested_cost = i64::MAX;
        } else {
            session.stats.total_spend = i64::MAX;
        }
        let planet_before = session.current_planet().unwrap().clone();
        let credits_before = session.credits;
        let spending_before = session.stats.total_spend;
        let expected = data.engineering_rules.accounting_overflow_message.clone();

        assert_eq!(
            session
                .forecast_intervention(&tool, ToolIntensity::Standard, &data.engineering_rules)
                .unwrap_err(),
            expected
        );
        assert_eq!(
            session
                .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
                .unwrap_err(),
            expected
        );
        assert_eq!(session.current_planet().unwrap(), &planet_before);
        assert_eq!(session.credits, credits_before);
        assert_eq!(session.stats.total_spend, spending_before);
    }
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
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .is_err());
    assert!(session.complete_research(&data.research[0]).is_err());
    assert!(session.sell_planet(buyer_id).is_err());
    assert!(session.salvage_current_planet().is_err());
    assert_eq!(session.credits, data.config.starting_credits);
    assert!(session.completed_research.is_empty());
    assert_eq!(session.planets.len(), 1);
    assert_eq!(session.planet_options.len(), 1);
}

fn assert_intensity_case(
    data: &planet_trader::data::GameData,
    session: &mut GameSession,
    tool: &planet_trader::data::Tool,
    intensity: ToolIntensity,
    level: usize,
) {
    let planet_before = session.current_planet().unwrap().clone();
    let credits_before = session.credits;
    let spend_before = session.stats.total_spend;
    let available = intensity == ToolIntensity::Standard || level >= 2;
    assert_eq!(
        tool_intensity_is_available(
            intensity,
            &session.completed_research,
            &data.engineering_rules
        ),
        available
    );
    let forecast = session.forecast_intervention(tool, intensity, &data.engineering_rules);
    if available {
        let forecast = forecast.expect("available intensity should forecast");
        assert_eq!(forecast.analysis_level, level as u32);
        assert_eq!(forecast.remaining_credits, credits_before - forecast.cost);
        assert_eq!(session.current_planet().unwrap(), &planet_before);
        session
            .apply_tool_with_intensity(tool, intensity, &data.engineering_rules)
            .expect("available intensity should execute");
        assert_ne!(
            session.current_planet().unwrap().temperature,
            planet_before.temperature
        );
        assert_eq!(session.credits, credits_before - forecast.cost);
        assert_eq!(session.stats.total_spend, spend_before + forecast.cost);
    } else {
        let error = forecast.expect_err("locked intensity must not produce a forecast");
        assert_eq!(error, data.engineering_rules.locked_intensity_message);
        assert_eq!(
            session
                .apply_tool_with_intensity(tool, intensity, &data.engineering_rules)
                .unwrap_err(),
            error
        );
        assert_eq!(session.current_planet().unwrap(), &planet_before);
        assert_eq!(session.credits, credits_before);
        assert_eq!(session.stats.total_spend, spend_before);
    }
}

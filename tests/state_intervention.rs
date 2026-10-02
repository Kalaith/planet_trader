//! Terraforming effects, intensity, and forecast state regressions.

use state_data::test_data;

#[path = "support/intervention.rs"]
mod intervention;
#[path = "support/state_data.rs"]
mod state_data;

use intervention::{session_with_planet, test_planet, test_tool};
use planet_trader::data::{EnvironmentalAxis, GameData};
use planet_trader::state::{
    compatibility, forecast_delta_range, tool_intensity_is_available, GameSession, ToolIntensity,
};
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
    let tool = test_tool(
        HashMap::from([("temperature".to_owned(), 10.0)]),
        HashMap::from([("water".to_owned(), -0.2)]),
        100,
    );
    let before = session.current_planet().unwrap().clone();

    session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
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
    let tool = test_tool(
        HashMap::from([("biosphere".to_owned(), 1.0)]),
        HashMap::new(),
        400,
    );

    assert_eq!(session.current_planet().unwrap().biosphere, 0.0);
    session.alien_buyers[0].bio_range = [0.8, 1.2];
    let before_score = compatibility(session.current_planet().unwrap(), &session.alien_buyers[0]);
    session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap();
    assert_eq!(session.current_planet().unwrap().biosphere, 1.0);
    let after_score = compatibility(session.current_planet().unwrap(), &session.alien_buyers[0]);
    assert!(after_score > before_score);

    let loaded = GameSession::from_save(session.to_save("1.1.0"), &data);
    assert_eq!(loaded.current_planet().unwrap().biosphere, 1.0);
}

#[test]
fn all_intensities_keep_f32_cost_rounding_and_scale_effects() {
    let data = test_data();
    let tool = test_tool(
        HashMap::from([("temperature".to_owned(), 10.0)]),
        HashMap::new(),
        101,
    );
    let cases = [
        (ToolIntensity::Low, 51, 25.0),
        (ToolIntensity::Standard, 101, 30.0),
        (ToolIntensity::Heavy, 152, 35.0),
    ];
    for (intensity, expected_cost, expected_temperature) in cases {
        let session_data = test_data();
        let mut session = session_with_planet(&session_data, test_planet(&session_data));
        session.completed_research = session_data.engineering_rules.analysis_research[..2].to_vec();
        let before_credits = session.credits;
        session
            .apply_tool_with_intensity(&tool, intensity, &data.engineering_rules)
            .unwrap();
        assert_eq!(session.credits, before_credits - expected_cost);
        assert_eq!(session.stats.total_spend, 1_000 + expected_cost);
        assert_eq!(
            session.current_planet().unwrap().temperature,
            expected_temperature
        );
    }
}

#[test]
fn forecast_orders_all_axes_and_clamps_primary_before_side_effects() {
    let data = test_data();
    let mut planet = test_planet(&data);
    planet.temperature = 205.0;
    planet.atmosphere = 2.8;
    planet.water = 0.95;
    planet.gravity = 0.11;
    planet.radiation = 0.1;
    planet.biosphere = 2.9;
    let mut session = session_with_planet(&data, planet);
    session.completed_research = data.engineering_rules.analysis_research.clone();
    let tool = test_tool(
        HashMap::from([
            ("temperature".to_owned(), 10.0),
            ("atmosphere".to_owned(), 1.0),
            ("water".to_owned(), -0.3),
            ("gravity".to_owned(), -0.5),
            ("radiation".to_owned(), 5.0),
            ("biosphere".to_owned(), 0.5),
        ]),
        HashMap::from([
            ("temperature".to_owned(), -10.0),
            ("atmosphere".to_owned(), -1.0),
            ("water".to_owned(), 0.2),
            ("gravity".to_owned(), 0.1),
            ("radiation".to_owned(), -1.0),
            ("biosphere".to_owned(), -0.5),
        ]),
        10,
    );

    let forecast = session
        .forecast_intervention(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap();
    let expected_axes = EnvironmentalAxis::ORDERED;
    assert_eq!(
        forecast
            .outcomes
            .iter()
            .map(|outcome| outcome.axis)
            .collect::<Vec<_>>(),
        expected_axes
    );
    for outcome in &forecast.outcomes {
        assert!(outcome.includes_side_effect);
        assert_eq!(outcome.after_range.lower, outcome.after_range.upper);
    }
    assert_eq!(forecast.outcomes[0].after_range.lower, 190.0);
    assert_eq!(forecast.outcomes[1].after_range.lower, 2.0);
    assert!((forecast.outcomes[2].after_range.lower - 0.85).abs() < 0.0001);
    assert!((forecast.outcomes[3].after_range.lower - 0.2).abs() < 0.0001);
    assert_eq!(forecast.outcomes[4].after_range.lower, 1.0);
    assert_eq!(forecast.outcomes[5].after_range.lower, 2.5);

    session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap();
    for (index, outcome) in forecast.outcomes.iter().enumerate() {
        let actual = axis_value(outcome.axis, session.current_planet().unwrap());
        assert_eq!(actual, outcome.after_range.lower, "axis index {index}");
    }
}

#[test]
fn research_narrows_ranges_and_each_actual_result_stays_inside() {
    let data = test_data();
    let rules = &data.engineering_rules;
    let tool = test_tool(
        HashMap::from([("temperature".to_owned(), 10.0)]),
        HashMap::from([("temperature".to_owned(), -4.0)]),
        0,
    );
    let mut widths = Vec::new();
    let intensities = [
        ToolIntensity::Low,
        ToolIntensity::Standard,
        ToolIntensity::Heavy,
    ];
    let mut available_cases = 0;
    for level in 0..=3 {
        for intensity in intensities {
            let mut session = session_with_planet(&data, test_planet(&data));
            session.completed_research = if level == 0 {
                Vec::new()
            } else {
                vec![rules.analysis_research[level - 1].clone()]
            };
            if !tool_intensity_is_available(intensity, &session.completed_research, rules) {
                continue;
            }
            available_cases += 1;
            let before = session.current_planet().unwrap().clone();
            let forecast = session
                .forecast_intervention(&tool, intensity, rules)
                .unwrap();
            assert_eq!(session.current_planet().unwrap(), &before);
            assert_eq!(forecast.analysis_level, level as u32);
            assert_eq!(forecast.intensity, intensity);
            let outcome = &forecast.outcomes[0];
            if intensity == ToolIntensity::Standard {
                widths.push(outcome.after_range.upper - outcome.after_range.lower);
            }
            let mut executed = session.clone();
            executed
                .apply_tool_with_intensity(&tool, intensity, rules)
                .unwrap();
            let actual = executed.current_planet().unwrap().temperature;
            assert!(actual >= outcome.after_range.lower && actual <= outcome.after_range.upper);
            if level == 3 {
                assert_eq!(outcome.after_range.lower, actual);
                assert_eq!(outcome.after_range.upper, actual);
                assert_eq!(outcome.change_range.lower, actual - outcome.before);
                assert_eq!(outcome.change_range.upper, actual - outcome.before);
            }
        }
    }
    assert_eq!(available_cases, 8);
    assert!(widths[0] > widths[1] && widths[1] > widths[2]);
    assert_eq!(widths[3], 0.0);
    assert_eq!(forecast_delta_range(12.0, 3, rules).lower, 12.0);
}

#[test]
fn every_axis_forecast_and_execution_clamp_to_both_authored_endpoints() {
    let data = test_data();
    let rules = &data.engineering_rules;
    let boundaries = [
        (
            EnvironmentalAxis::Temperature,
            -100.0,
            -90.0,
            -30.0,
            200.0,
            190.0,
            30.0,
        ),
        (EnvironmentalAxis::Atmosphere, 0.0, 0.5, -1.0, 3.0, 2.5, 1.0),
        (EnvironmentalAxis::Water, 0.0, 0.2, -1.0, 1.0, 0.8, 1.0),
        (EnvironmentalAxis::Gravity, 0.1, 0.5, -1.0, 5.0, 4.0, 2.0),
        (EnvironmentalAxis::Radiation, 0.0, 0.5, -1.0, 2.0, 1.5, 1.0),
        (EnvironmentalAxis::Biosphere, 0.0, 0.5, -1.0, 3.0, 2.5, 1.0),
    ];
    for (axis, lower, lower_start, lower_delta, upper, upper_start, upper_delta) in boundaries {
        for (start, delta, expected) in [
            (lower_start, lower_delta, lower),
            (upper_start, upper_delta, upper),
        ] {
            let mut planet = test_planet(&data);
            set_axis_value(axis, &mut planet, start);
            let mut session = session_with_planet(&data, planet);
            session.completed_research = rules.analysis_research.clone();
            let tool = test_tool(
                HashMap::from([(axis.key().to_owned(), delta)]),
                HashMap::new(),
                0,
            );
            let forecast = session
                .forecast_intervention(&tool, ToolIntensity::Standard, rules)
                .unwrap();
            assert_eq!(forecast.outcomes.len(), 1);
            assert_eq!(forecast.outcomes[0].axis, axis);
            assert_eq!(forecast.outcomes[0].after_range.lower, expected);
            assert_eq!(forecast.outcomes[0].after_range.upper, expected);
            session
                .apply_tool_with_intensity(&tool, ToolIntensity::Standard, rules)
                .unwrap();
            assert_eq!(
                axis_value(axis, session.current_planet().unwrap()),
                expected
            );
        }
    }
}

#[test]
fn zero_effects_clamp_only_the_affected_out_of_range_axes() {
    let data = test_data();
    let mut planet = test_planet(&data);
    planet.temperature = 250.0;
    planet.water = -0.1;
    planet.atmosphere = 4.0;
    let mut session = session_with_planet(&data, planet);
    let tool = test_tool(
        HashMap::from([("temperature".to_owned(), 0.0)]),
        HashMap::from([("water".to_owned(), 0.0)]),
        0,
    );

    let forecast = session
        .forecast_intervention(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap();
    assert_eq!(forecast.outcomes.len(), 2);
    assert_eq!(forecast.outcomes[0].axis, EnvironmentalAxis::Temperature);
    assert_eq!(forecast.outcomes[0].after_range.lower, 200.0);
    assert_eq!(forecast.outcomes[1].axis, EnvironmentalAxis::Water);
    assert_eq!(forecast.outcomes[1].after_range.lower, 0.0);
    assert!(forecast.outcomes[1].includes_side_effect);

    session
        .apply_tool_with_intensity(&tool, ToolIntensity::Standard, &data.engineering_rules)
        .unwrap();
    let planet = session.current_planet().unwrap();
    assert_eq!(planet.temperature, 200.0);
    assert_eq!(planet.water, 0.0);
    assert_eq!(planet.atmosphere, 4.0);
}

#[test]
fn authored_heat_generator_forecast_and_execution_include_cost_and_side_axes() {
    let data = GameData::load().expect("authored game data should load");
    let rules = &data.engineering_rules;
    let tool = data
        .terraforming_tools
        .iter()
        .find(|tool| tool.name == "Heat Generator")
        .unwrap();
    let mut session = session_with_planet(&data, test_planet(&data));
    session.completed_research = rules.analysis_research.clone();
    let planet_before = session.current_planet().unwrap().clone();
    let credits_before = session.credits;
    let spend_before = session.stats.total_spend;

    let forecast = session
        .forecast_intervention(tool, ToolIntensity::Standard, rules)
        .unwrap();

    assert_eq!(forecast.outcomes.len(), 3);
    assert_eq!(forecast.outcomes[0].axis, EnvironmentalAxis::Temperature);
    assert_eq!(forecast.outcomes[1].axis, EnvironmentalAxis::Atmosphere);
    assert_eq!(forecast.outcomes[2].axis, EnvironmentalAxis::Water);
    assert!(forecast.outcomes[1].includes_side_effect);
    assert!(forecast.outcomes[2].includes_side_effect);
    let result = session
        .apply_tool_with_intensity(tool, ToolIntensity::Standard, rules)
        .unwrap();
    assert_eq!(result, "Used Heat Generator at STANDARD intensity");
    assert_eq!(session.credits, credits_before - forecast.cost);
    assert_eq!(
        session.current_planet().unwrap().invested_cost,
        planet_before.invested_cost + forecast.cost
    );
    assert_eq!(session.stats.total_spend, spend_before + forecast.cost);
    for outcome in &forecast.outcomes {
        let actual = axis_value(outcome.axis, session.current_planet().unwrap());
        assert_eq!(outcome.after_range.lower, actual);
        assert_eq!(outcome.after_range.upper, actual);
    }
}

fn axis_value(axis: EnvironmentalAxis, planet: &planet_trader::state::Planet) -> f32 {
    match axis {
        EnvironmentalAxis::Temperature => planet.temperature,
        EnvironmentalAxis::Atmosphere => planet.atmosphere,
        EnvironmentalAxis::Water => planet.water,
        EnvironmentalAxis::Gravity => planet.gravity,
        EnvironmentalAxis::Radiation => planet.radiation,
        EnvironmentalAxis::Biosphere => planet.biosphere,
    }
}

fn set_axis_value(axis: EnvironmentalAxis, planet: &mut planet_trader::state::Planet, value: f32) {
    match axis {
        EnvironmentalAxis::Temperature => planet.temperature = value,
        EnvironmentalAxis::Atmosphere => planet.atmosphere = value,
        EnvironmentalAxis::Water => planet.water = value,
        EnvironmentalAxis::Gravity => planet.gravity = value,
        EnvironmentalAxis::Radiation => planet.radiation = value,
        EnvironmentalAxis::Biosphere => planet.biosphere = value,
    }
}

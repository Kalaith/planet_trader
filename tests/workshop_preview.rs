//! Pure Workshop forecast presentation regressions.

use planet_trader::data::{EnvironmentalAxis, GameData};
use planet_trader::state::{AlienBuyer, InterventionForecast, Planet, ToolIntensity};
use planet_trader::ui::{
    present_current_axes, present_preview, WorkshopCurrentInput, WorkshopPreviewInput,
    WorkshopTarget,
};
#[path = "support/intervention.rs"]
mod intervention;

struct ForecastFixture {
    data: GameData,
    planet: Planet,
    forecast: InterventionForecast,
}

fn forecast_fixture(
    analysis_level: usize,
    intensity: ToolIntensity,
    credits: i64,
) -> ForecastFixture {
    let data = GameData::load().expect("embedded data should load");
    let mut planet = intervention::test_planet(&data);
    planet.temperature = 22.0;
    planet.atmosphere = 1.1;
    planet.water = 0.64;
    planet.radiation = 0.18;
    planet.biosphere = 1.0;
    let mut session = intervention::session_with_planet(&data, planet.clone());
    session.credits = credits;
    session.completed_research =
        data.engineering_rules.analysis_research[..analysis_level.min(3)].to_vec();
    session
        .completed_research
        .push("Ice Comet Bombardment".to_owned());
    let authored_tool = data
        .terraforming_tools
        .iter()
        .find(|tool| tool.name == "Ice Comet Bombardment")
        .expect("ice comet tool should exist");
    let tool = intervention::test_tool(
        authored_tool.effect.clone(),
        authored_tool.side_effects.clone(),
        authored_tool.cost,
    );
    let forecast = session
        .forecast_intervention(&tool, intensity, &data.engineering_rules)
        .expect("fixture forecast should be valid");
    ForecastFixture {
        data,
        planet,
        forecast,
    }
}

fn buyer() -> AlienBuyer {
    AlienBuyer {
        id: 7,
        name: "Pelagic Trade Compact".to_owned(),
        description: "Water-focused test buyer".to_owned(),
        temp_range: [10.0, 30.0],
        atmo_range: [0.5, 1.5],
        water_range: [0.4, 0.8],
        grav_range: [0.8, 1.2],
        rad_range: [0.0, 1.0],
        bio_range: [0.0, 2.0],
        base_price: 2_000,
        current_price: 2_000,
        color: "#FFFFFF".to_owned(),
        expertise: "hydrology".to_owned(),
    }
}

fn axis_outcome(
    forecast: &InterventionForecast,
    axis: EnvironmentalAxis,
) -> &planet_trader::state::AxisOutcome {
    forecast
        .outcomes
        .iter()
        .find(|outcome| outcome.axis == axis)
        .expect("fixture should forecast the requested axis")
}

fn assert_display_range_encloses(
    display: &str,
    unit: &str,
    source: planet_trader::data::ValueRange,
    multiplier: f64,
) {
    let bounds = display
        .strip_suffix(unit)
        .expect("display should end with its authored unit");
    let (lower, upper) = bounds
        .split_once(" to ")
        .expect("display should disclose both range endpoints");
    let displayed_lower = lower.parse::<f64>().expect("lower endpoint should parse");
    let displayed_upper = upper.parse::<f64>().expect("upper endpoint should parse");
    assert!(displayed_lower <= f64::from(source.lower) * multiplier);
    assert!(displayed_upper >= f64::from(source.upper) * multiplier);
}

fn present<'a>(
    data: &'a GameData,
    planet: &'a Planet,
    forecast: &'a InterventionForecast,
    target: WorkshopTarget<'a>,
) -> planet_trader::ui::WorkshopPreviewPresentation {
    present_preview(WorkshopPreviewInput {
        planet,
        forecast: Ok(forecast),
        target,
        text: &data.ui_text.workshop.preview,
    })
}

#[test]
fn rough_forecast_discloses_all_axes_side_effects_and_unchanged_values() {
    let fixture = forecast_fixture(0, ToolIntensity::Standard, 5_000);
    let buyer = buyer();
    let presentation = present(
        &fixture.data,
        &fixture.planet,
        &fixture.forecast,
        WorkshopTarget::Selected(&buyer),
    );
    assert_eq!(
        presentation
            .rows
            .iter()
            .map(|row| row.axis)
            .collect::<Vec<_>>(),
        EnvironmentalAxis::ORDERED.to_vec()
    );
    assert_eq!(presentation.rows.len(), 6);
    assert!(presentation.rows[0].is_affected);
    assert!(presentation.rows[1].is_affected);
    assert!(presentation.rows[1].includes_side_effect);
    assert_eq!(presentation.rows[3].after.as_deref(), Some("UNCHANGED"));
    assert_eq!(presentation.rows[3].change, None);
    assert!(!presentation.rows[0]
        .after
        .as_deref()
        .unwrap()
        .contains("17.0 C"));
    assert_eq!(presentation.target_heading, "SELECTED BUYER");
}

#[test]
fn water_ranges_use_percent_and_outward_percentage_point_rounding() {
    let fixture = forecast_fixture(2, ToolIntensity::Heavy, 5_000);
    let buyer = buyer();
    let presentation = present(
        &fixture.data,
        &fixture.planet,
        &fixture.forecast,
        WorkshopTarget::Selected(&buyer),
    );
    let water = &presentation.rows[2];
    assert_eq!(water.current, "64 %");
    assert_eq!(water.after.as_deref(), Some("85 to 88 %"));
    assert_eq!(water.change.as_deref(), Some("+21.3 to +23.7 pp"));
    assert_eq!(water.target, "40 to 80 %");
    let water_outcome = axis_outcome(&fixture.forecast, EnvironmentalAxis::Water);
    assert_display_range_encloses(
        water.change.as_deref().unwrap(),
        " pp",
        water_outcome.change_range,
        100.0,
    );
    let temperature = &presentation.rows[0];
    let temperature_outcome = axis_outcome(&fixture.forecast, EnvironmentalAxis::Temperature);
    assert!(temperature_outcome.change_range.upper < 0.0);
    assert_display_range_encloses(
        temperature.change.as_deref().unwrap(),
        " C",
        temperature_outcome.change_range,
        1.0,
    );
}

#[test]
fn exact_analysis_uses_one_result_while_targets_remain_available() {
    let fixture = forecast_fixture(3, ToolIntensity::Heavy, 5_000);
    let buyer = buyer();
    let presentation = present(
        &fixture.data,
        &fixture.planet,
        &fixture.forecast,
        WorkshopTarget::Suggested(&buyer),
    );
    assert_eq!(presentation.confidence.as_deref(), Some("EXACT"));
    assert_eq!(presentation.rows[0].after.as_deref(), Some("14.5 C"));
    assert_eq!(presentation.rows[0].change.as_deref(), Some("-7.5 C"));
    assert_eq!(presentation.target_heading, "SUGGESTED BUYER");
    assert!(!presentation.rows[0]
        .after
        .as_deref()
        .unwrap()
        .contains("to"));
}

#[test]
fn absent_target_and_current_only_state_are_explicit() {
    let fixture = forecast_fixture(1, ToolIntensity::Standard, 5_000);
    let presentation = present(
        &fixture.data,
        &fixture.planet,
        &fixture.forecast,
        WorkshopTarget::None,
    );
    assert_eq!(presentation.target_heading, "NO BUYER TARGET");
    assert!(presentation.rows.iter().all(|row| row.target.is_empty()));

    let current = present_current_axes(WorkshopCurrentInput {
        planet: &fixture.planet,
        current_credits: 123_456_789,
        target: WorkshopTarget::None,
        text: &fixture.data.ui_text.workshop.preview,
    });
    assert_eq!(current.current_credits, 123_456_789);
    assert!(current.rows.iter().all(|row| row.after.is_none()));
    assert!(current.rows.iter().all(|row| row.change.is_none()));
}

#[test]
fn shortfall_and_forecast_errors_disable_apply_without_fake_accounting() {
    let fixture = forecast_fixture(0, ToolIntensity::Standard, 50);
    let poor = present(
        &fixture.data,
        &fixture.planet,
        &fixture.forecast,
        WorkshopTarget::None,
    );
    assert_eq!(poor.current_credits, Some(50));
    assert_eq!(poor.cost, Some(200));
    assert_eq!(poor.remaining_credits, Some(-150));
    assert_eq!(poor.shortfall, Some(150));
    assert!(!poor.can_apply);

    let failed = present_preview(WorkshopPreviewInput {
        planet: &fixture.planet,
        forecast: Err("accounting overflow"),
        target: WorkshopTarget::None,
        text: &fixture.data.ui_text.workshop.preview,
    });
    assert!(!failed.can_apply);
    assert!(failed.current_credits.is_none());
    assert!(failed.cost.is_none());
    assert_eq!(failed.rows[0].after.as_deref(), Some("NOT AVAILABLE"));
    assert!(failed
        .forecast_error
        .as_deref()
        .unwrap()
        .contains("accounting overflow"));
}

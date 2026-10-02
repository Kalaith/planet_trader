//! Named intervention forecasts and the shared bounded projection.

use super::terraforming::validate_tool_request;
use super::*;
use crate::data::EnvironmentalAxis;

/// Environmental values use C, ATM, water fractions, G, and the existing
/// radiation and biosphere scales, in that stable six-axis order.
#[derive(Debug, Clone, PartialEq)]
pub struct InterventionForecast {
    pub planet_id: String,
    pub planet_name: String,
    pub intensity: ToolIntensity,
    pub analysis_level: u32,
    pub cost: i64,
    pub current_credits: i64,
    pub remaining_credits: i64,
    pub outcomes: Vec<AxisOutcome>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AxisOutcome {
    pub axis: EnvironmentalAxis,
    pub before: f32,
    pub after_range: ValueRange,
    pub change_range: ValueRange,
    pub includes_side_effect: bool,
}

pub(super) struct AxisProjection {
    pub(super) axis: EnvironmentalAxis,
    outcome: AxisOutcome,
    pub(super) exact_after: f32,
}

pub(super) struct ProjectionContext<'a> {
    pub(super) planet: &'a Planet,
    pub(super) tool: &'a Tool,
    pub(super) intensity: ToolIntensity,
    pub(super) analysis_level: u32,
    pub(super) rules: &'a EngineeringRules,
}

impl GameSession {
    pub fn forecast_intervention(
        &self,
        tool: &Tool,
        intensity: ToolIntensity,
        rules: &EngineeringRules,
    ) -> Result<InterventionForecast, String> {
        let request = validate_tool_request(self, tool, intensity, rules)?;
        let planet = &self.planets[request.planet_index];
        let cost = tool_cost(tool, intensity, rules);
        let ledger = self.project_accounting(request.planet_index, cost, rules)?;
        let outcomes = project_intervention(&ProjectionContext {
            planet,
            tool,
            intensity,
            analysis_level: request.analysis_level,
            rules,
        })
        .into_iter()
        .map(|projection| projection.outcome)
        .collect();
        Ok(InterventionForecast {
            planet_id: planet.id.clone(),
            planet_name: planet.name.clone(),
            intensity,
            analysis_level: request.analysis_level,
            cost,
            current_credits: self.credits,
            remaining_credits: ledger.remaining_credits,
            outcomes,
        })
    }
}

pub(super) fn project_intervention(context: &ProjectionContext<'_>) -> Vec<AxisProjection> {
    EnvironmentalAxis::ORDERED
        .into_iter()
        .filter_map(|axis| project_axis(context, axis))
        .collect()
}

fn project_axis(
    context: &ProjectionContext<'_>,
    axis: EnvironmentalAxis,
) -> Option<AxisProjection> {
    let primary = context.tool.effect.get(axis.key()).copied();
    let side = context.tool.side_effects.get(axis.key()).copied();
    if primary.is_none() && side.is_none() {
        return None;
    }

    let before = axis.value(context.planet);
    let clamp = context.rules.clamp_for(axis);
    let multiplier = context.intensity.multiplier(context.rules);
    let uncertainty = context.rules.uncertainty(context.analysis_level);
    let mut exact_after = before;
    let mut after_range = ValueRange {
        lower: before,
        upper: before,
    };
    for delta in [primary, side].into_iter().flatten() {
        let scaled_delta = delta * multiplier;
        exact_after = (exact_after + scaled_delta).clamp(clamp.lower, clamp.upper);
        after_range = advance_range(after_range, scaled_delta, uncertainty, clamp);
    }
    Some(AxisProjection {
        axis,
        outcome: AxisOutcome {
            axis,
            before,
            after_range,
            change_range: ValueRange {
                lower: after_range.lower - before,
                upper: after_range.upper - before,
            },
            includes_side_effect: side.is_some(),
        },
        exact_after,
    })
}

fn advance_range(
    current: ValueRange,
    delta: f32,
    uncertainty: f32,
    clamp: ValueRange,
) -> ValueRange {
    let spread = delta.abs() * uncertainty;
    ValueRange {
        lower: (current.lower + delta - spread).clamp(clamp.lower, clamp.upper),
        upper: (current.upper + delta + spread).clamp(clamp.lower, clamp.upper),
    }
}

impl EnvironmentalAxis {
    fn value(self, planet: &Planet) -> f32 {
        match self {
            Self::Temperature => planet.temperature,
            Self::Atmosphere => planet.atmosphere,
            Self::Water => planet.water,
            Self::Gravity => planet.gravity,
            Self::Radiation => planet.radiation,
            Self::Biosphere => planet.biosphere,
        }
    }

    pub(super) fn set_value(self, planet: &mut Planet, value: f32) {
        match self {
            Self::Temperature => planet.temperature = value,
            Self::Atmosphere => planet.atmosphere = value,
            Self::Water => planet.water = value,
            Self::Gravity => planet.gravity = value,
            Self::Radiation => planet.radiation = value,
            Self::Biosphere => planet.biosphere = value,
        }
    }
}

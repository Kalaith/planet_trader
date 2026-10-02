//! Terraforming tool costs, intensity, and bounded application.

use super::forecast::{project_intervention, ProjectionContext};
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolIntensity {
    Low,
    Standard,
    Heavy,
}

impl ToolIntensity {
    pub fn multiplier(self, rules: &EngineeringRules) -> f32 {
        match self {
            Self::Low => rules.intensity_multipliers.low,
            Self::Standard => rules.intensity_multipliers.standard,
            Self::Heavy => rules.intensity_multipliers.heavy,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Standard => "STANDARD",
            Self::Heavy => "HEAVY",
        }
    }
}

impl GameSession {
    pub fn apply_tool_with_intensity(
        &mut self,
        tool: &Tool,
        intensity: ToolIntensity,
        rules: &EngineeringRules,
    ) -> Result<String, String> {
        let request = validate_tool_request(self, tool, intensity, rules)?;
        let cost = tool_cost(tool, intensity, rules);
        let ledger = self.project_accounting(request.planet_index, cost, rules)?;
        if self.credits < cost {
            return Err("Not enough credits!".to_owned());
        }

        let projected = project_intervention(&ProjectionContext {
            planet: &self.planets[request.planet_index],
            tool,
            intensity,
            analysis_level: request.analysis_level,
            rules,
        });

        let planet = &mut self.planets[request.planet_index];
        for projection in projected {
            projection.axis.set_value(planet, projection.exact_after);
        }
        planet.invested_cost = ledger.invested_cost;
        self.credits = ledger.remaining_credits;
        self.stats.total_spend = ledger.total_spend;
        Ok(format!(
            "Used {} at {} intensity",
            tool.name,
            intensity.label()
        ))
    }
}

pub fn tool_cost(tool: &Tool, intensity: ToolIntensity, rules: &EngineeringRules) -> i64 {
    ((tool.cost.max(0) as f32) * intensity.multiplier(rules)).round() as i64
}

pub fn forecast_delta_range(value: f32, analysis: u32, rules: &EngineeringRules) -> ValueRange {
    let spread = value.abs() * rules.uncertainty(analysis);
    ValueRange {
        lower: value - spread,
        upper: value + spread,
    }
}

pub(super) struct ToolRequest {
    pub(super) planet_index: usize,
    pub(super) analysis_level: u32,
}

pub(super) fn validate_tool_request(
    session: &GameSession,
    tool: &Tool,
    intensity: ToolIntensity,
    rules: &EngineeringRules,
) -> Result<ToolRequest, String> {
    session.require_started()?;
    let planet_id = session
        .current_planet_id
        .as_deref()
        .ok_or_else(|| "Select a planet first!".to_owned())?;
    let planet_index = session
        .planets
        .iter()
        .position(|planet| planet.id == planet_id)
        .ok_or_else(|| "That planet is no longer in your inventory.".to_owned())?;
    if tool_is_locked(tool, &session.completed_research) {
        return Err(format!("{} is locked.", tool.name));
    }
    let analysis = analysis_level(&session.completed_research, rules);
    if !tool_intensity_is_available(intensity, &session.completed_research, rules) {
        return Err(rules.locked_intensity_message.clone());
    }
    Ok(ToolRequest {
        planet_index,
        analysis_level: analysis,
    })
}

pub(super) struct LedgerProjection {
    pub(super) remaining_credits: i64,
    pub(super) invested_cost: i64,
    pub(super) total_spend: i64,
}

impl GameSession {
    pub(super) fn project_accounting(
        &self,
        planet_index: usize,
        cost: i64,
        rules: &EngineeringRules,
    ) -> Result<LedgerProjection, String> {
        let error = || rules.accounting_overflow_message.clone();
        let planet = &self.planets[planet_index];
        Ok(LedgerProjection {
            remaining_credits: self.credits.checked_sub(cost).ok_or_else(error)?,
            invested_cost: planet.invested_cost.checked_add(cost).ok_or_else(error)?,
            total_spend: self.stats.total_spend.checked_add(cost).ok_or_else(error)?,
        })
    }
}

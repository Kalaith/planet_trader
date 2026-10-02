//! Typed intervention tuning, forecast ranges, and intensity progression.

use super::{ResearchDef, Tool};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EngineeringRules {
    pub intensity_multipliers: IntensityMultipliers,
    pub uncertainty_by_analysis_level: [f32; 4],
    pub intervention_clamps: InterventionClamps,
    pub analysis_research: Vec<String>,
    pub intensity_unlock_level: u32,
    pub locked_intensity_message: String,
    pub accounting_overflow_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IntensityMultipliers {
    pub low: f32,
    pub standard: f32,
    pub heavy: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct ValueRange {
    pub lower: f32,
    pub upper: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InterventionClamps {
    pub temperature: ValueRange,
    pub atmosphere: ValueRange,
    pub water: ValueRange,
    pub gravity: ValueRange,
    pub radiation: ValueRange,
    pub biosphere: ValueRange,
}

impl EngineeringRules {
    pub fn uncertainty(&self, analysis_level: u32) -> f32 {
        self.uncertainty_by_analysis_level[analysis_level.min(3) as usize]
    }

    pub fn clamp_for(&self, axis: EnvironmentalAxis) -> ValueRange {
        match axis {
            EnvironmentalAxis::Temperature => self.intervention_clamps.temperature,
            EnvironmentalAxis::Atmosphere => self.intervention_clamps.atmosphere,
            EnvironmentalAxis::Water => self.intervention_clamps.water,
            EnvironmentalAxis::Gravity => self.intervention_clamps.gravity,
            EnvironmentalAxis::Radiation => self.intervention_clamps.radiation,
            EnvironmentalAxis::Biosphere => self.intervention_clamps.biosphere,
        }
    }

    pub(crate) fn validate(&self, research: &[ResearchDef], tools: &[Tool]) -> Result<(), String> {
        self.validate_multipliers()?;
        self.validate_uncertainty()?;
        self.validate_access_level()?;
        self.validate_analysis_references(research)?;
        self.validate_messages()?;
        self.validate_clamps()?;
        self.validate_scaled_effects(tools)
    }

    fn validate_multipliers(&self) -> Result<(), String> {
        let values = [
            ("intensityMultipliers.low", self.intensity_multipliers.low),
            (
                "intensityMultipliers.standard",
                self.intensity_multipliers.standard,
            ),
            (
                "intensityMultipliers.heavy",
                self.intensity_multipliers.heavy,
            ),
        ];
        for (field, value) in values {
            if !value.is_finite() || value <= 0.0 {
                return Err(invalid(field, "must be finite and positive"));
            }
        }
        if self.intensity_multipliers.low >= self.intensity_multipliers.standard
            || self.intensity_multipliers.standard >= self.intensity_multipliers.heavy
        {
            return Err(invalid(
                "intensityMultipliers",
                "values must increase from Low through Heavy",
            ));
        }
        Ok(())
    }

    fn validate_uncertainty(&self) -> Result<(), String> {
        for (level, uncertainty) in self.uncertainty_by_analysis_level.iter().enumerate() {
            if !uncertainty.is_finite() || *uncertainty < 0.0 {
                return Err(invalid(
                    &format!("uncertaintyByAnalysisLevel[{level}]"),
                    "must be finite and nonnegative",
                ));
            }
            if level > 0 && *uncertainty > self.uncertainty_by_analysis_level[level - 1] {
                return Err(invalid(
                    &format!("uncertaintyByAnalysisLevel[{level}]"),
                    "must not increase as analysis improves",
                ));
            }
        }
        if self.uncertainty_by_analysis_level[3] != 0.0 {
            return Err(invalid(
                "uncertaintyByAnalysisLevel[3]",
                "must be zero for exact forecasts",
            ));
        }
        Ok(())
    }

    fn validate_access_level(&self) -> Result<(), String> {
        if !(2..=3).contains(&self.intensity_unlock_level) {
            return Err(invalid(
                "intensityUnlockLevel",
                "must be a research level from 2 through 3",
            ));
        }
        Ok(())
    }

    fn validate_analysis_references(&self, research: &[ResearchDef]) -> Result<(), String> {
        if self.analysis_research.len() != 3 {
            return Err(invalid(
                "analysisResearch",
                "must contain exactly three ordered research references",
            ));
        }
        let research_names: HashSet<&str> =
            research.iter().map(|entry| entry.name.as_str()).collect();
        let mut seen = HashSet::new();
        for (index, name) in self.analysis_research.iter().enumerate() {
            let field = format!("analysisResearch[{index}]");
            if name.trim().is_empty() {
                return Err(invalid(&field, "must not be blank"));
            }
            if !seen.insert(name.as_str()) {
                return Err(invalid(&field, "duplicates an earlier research reference"));
            }
            if !research_names.contains(name.as_str()) {
                return Err(invalid(
                    &field,
                    "does not resolve to an existing research identity",
                ));
            }
        }
        Ok(())
    }

    fn validate_messages(&self) -> Result<(), String> {
        for (field, message) in [
            (
                "lockedIntensityMessage",
                self.locked_intensity_message.as_str(),
            ),
            (
                "accountingOverflowMessage",
                self.accounting_overflow_message.as_str(),
            ),
        ] {
            if message.trim().is_empty() {
                return Err(invalid(field, "must not be blank"));
            }
        }
        Ok(())
    }

    fn validate_clamps(&self) -> Result<(), String> {
        for (field, range) in [
            (
                "interventionClamps.temperature",
                self.intervention_clamps.temperature,
            ),
            (
                "interventionClamps.atmosphere",
                self.intervention_clamps.atmosphere,
            ),
            ("interventionClamps.water", self.intervention_clamps.water),
            (
                "interventionClamps.gravity",
                self.intervention_clamps.gravity,
            ),
            (
                "interventionClamps.radiation",
                self.intervention_clamps.radiation,
            ),
            (
                "interventionClamps.biosphere",
                self.intervention_clamps.biosphere,
            ),
        ] {
            if !range.lower.is_finite() || !range.upper.is_finite() {
                return Err(invalid(field, "bounds must be finite"));
            }
            if range.lower > range.upper {
                return Err(invalid(field, "lower bound must not exceed upper bound"));
            }
        }
        self.validate_physical_clamp_domains()
    }

    fn validate_physical_clamp_domains(&self) -> Result<(), String> {
        let clamps = &self.intervention_clamps;
        if clamps.atmosphere.lower < 0.0 {
            return Err(invalid(
                "interventionClamps.atmosphere",
                "pressure must be nonnegative",
            ));
        }
        if clamps.water.lower < 0.0 || clamps.water.upper > 1.0 {
            return Err(invalid(
                "interventionClamps.water",
                "bounds must stay within [0, 1]",
            ));
        }
        if clamps.gravity.lower <= 0.0 {
            return Err(invalid(
                "interventionClamps.gravity",
                "gravity must remain positive",
            ));
        }
        if clamps.radiation.lower < 0.0 {
            return Err(invalid(
                "interventionClamps.radiation",
                "radiation must be nonnegative",
            ));
        }
        if clamps.biosphere.lower < 0.0 || clamps.biosphere.upper > 3.0 {
            return Err(invalid(
                "interventionClamps.biosphere",
                "bounds must stay within [0, 3]",
            ));
        }
        Ok(())
    }

    fn validate_scaled_effects(&self, tools: &[Tool]) -> Result<(), String> {
        let multipliers = [
            self.intensity_multipliers.low,
            self.intensity_multipliers.standard,
            self.intensity_multipliers.heavy,
        ];
        for tool in tools {
            for (axis, delta) in tool.effect.iter().chain(tool.side_effects.iter()) {
                for multiplier in multipliers {
                    let scaled = delta * multiplier;
                    if !scaled.is_finite() {
                        return Err(invalid(
                            &format!("scaledEffects.{axis}"),
                            &format!("{} produces a nonfinite intensity delta", tool.name),
                        ));
                    }
                    for uncertainty in self.uncertainty_by_analysis_level {
                        let spread = scaled.abs() * uncertainty;
                        if !(spread.is_finite()
                            && (scaled - spread).is_finite()
                            && (scaled + spread).is_finite())
                        {
                            return Err(invalid(
                                &format!("scaledEffects.{axis}"),
                                &format!("{} produces a nonfinite forecast range", tool.name),
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvironmentalAxis {
    Temperature,
    Atmosphere,
    Water,
    Gravity,
    Radiation,
    Biosphere,
}

impl EnvironmentalAxis {
    pub const ORDERED: [Self; 6] = [
        Self::Temperature,
        Self::Atmosphere,
        Self::Water,
        Self::Gravity,
        Self::Radiation,
        Self::Biosphere,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Temperature => "temperature",
            Self::Atmosphere => "atmosphere",
            Self::Water => "water",
            Self::Gravity => "gravity",
            Self::Radiation => "radiation",
            Self::Biosphere => "biosphere",
        }
    }
}

fn invalid(field: &str, issue: &str) -> String {
    format!("engineering_rules [configuration].{field}: {issue}")
}

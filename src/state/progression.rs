//! Research progression rules and shared knowledge field identifiers.

use super::*;
use crate::data::EngineeringRules;
pub use crate::data::KNOWLEDGE_FIELDS;

impl GameSession {
    pub fn research_is_complete(&self, name: &str) -> bool {
        self.completed_research.iter().any(|entry| entry == name)
    }

    pub fn knowledge(&self, field: &str) -> u32 {
        self.species_knowledge.get(field).copied().unwrap_or(0)
    }

    pub fn research_is_discovered(&self, research: &ResearchDef) -> bool {
        research.knowledge_required == 0
            || self.knowledge(&research.branch) >= research.knowledge_required
            || self.research_is_complete(&research.name)
    }

    pub fn research_prerequisite_met(&self, research: &ResearchDef) -> bool {
        research
            .prerequisite
            .as_deref()
            .is_none_or(|name| self.research_is_complete(name))
    }

    pub fn complete_research(&mut self, research: &ResearchDef) -> Result<String, String> {
        self.require_started()?;
        if self.research_is_complete(&research.name) {
            return Err(format!("{} is already researched.", research.name));
        }
        if !self.research_is_discovered(research) {
            return Err("This field has not been discovered yet.".to_owned());
        }
        if !self.research_prerequisite_met(research) {
            return Err(format!(
                "Research {} first.",
                research
                    .prerequisite
                    .as_deref()
                    .unwrap_or("the prerequisite")
            ));
        }
        let rp = research.rp_cost.max(0);
        let credits = research.credit_cost.max(0);
        if self.research_points < rp {
            return Err(format!("{} research points needed.", rp));
        }
        if self.credits < credits {
            return Err(format!("{} credits needed.", credits));
        }
        self.research_points -= rp;
        self.credits -= credits;
        self.completed_research.push(research.name.clone());
        Ok(format!("Research complete: {}", research.name))
    }
}

pub struct CompanyRank {
    pub name: &'static str,
    pub minimum: i64,
    pub next: Option<(&'static str, i64)>,
}

pub fn company_rank(reputation: i64) -> CompanyRank {
    const RANKS: [(&str, i64); 4] = [
        ("Frontier Startup", 0),
        ("Established Broker", 25),
        ("Renowned Terraformer", 60),
        ("Stellar Institution", 120),
    ];
    let index = RANKS
        .iter()
        .rposition(|(_, minimum)| reputation.max(0) >= *minimum)
        .unwrap_or(0);
    let (name, minimum) = RANKS[index];
    CompanyRank {
        name,
        minimum,
        next: RANKS.get(index + 1).copied(),
    }
}

pub fn contract_option_count(reputation: i64) -> usize {
    match reputation.max(0) {
        0..=24 => 3,
        25..=59 => 4,
        _ => 5,
    }
}

pub fn compatibility_matches(score: f32) -> u32 {
    (score.clamp(0.0, 1.0) * 6.0).round() as u32
}

/// A buyer accepts a world when at least four of its six requirements match.
pub fn sale_is_eligible(score: f32) -> bool {
    compatibility_matches(score) >= 4
}

pub fn knowledge_award_for_matches(matches: u32) -> u32 {
    match matches {
        6.. => 3,
        5 => 2,
        4 => 1,
        _ => 0,
    }
}

pub fn analysis_level(completed: &[String], rules: &EngineeringRules) -> u32 {
    rules
        .analysis_research
        .iter()
        .rposition(|research| completed.iter().any(|entry| entry == research))
        .map_or(0, |index| index as u32 + 1)
}

pub fn tool_intensity_is_available(
    intensity: ToolIntensity,
    completed: &[String],
    rules: &EngineeringRules,
) -> bool {
    intensity == ToolIntensity::Standard
        || analysis_level(completed, rules) >= rules.intensity_unlock_level
}

pub fn tool_is_locked(tool: &Tool, completed_research: &[String]) -> bool {
    if tool.unlocked {
        return false;
    }
    let unlocked_by = [Some(tool.name.as_str()), tool.upgrade_required.as_deref()];
    !unlocked_by
        .into_iter()
        .flatten()
        .any(|name| completed_research.iter().any(|entry| entry == name))
}

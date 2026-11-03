//! Authoritative salvage quotes and checked portfolio recovery.

use super::{investment_cost, GameSession, Planet, TradeRecord};

/// The financial terms and world context disclosed before salvage is confirmed.
#[derive(Debug, Clone, PartialEq)]
pub struct SalvageQuote {
    pub planet: Planet,
    pub purchase_cost: i64,
    pub invested_cost: i64,
    pub recovery_credits: i64,
    pub realized_profit: i64,
}

impl GameSession {
    /// Quotes recovery for the currently selected owned world without mutation.
    pub fn current_salvage_quote(&self) -> Result<SalvageQuote, String> {
        self.require_started()?;
        let planet_id = self
            .current_planet_id
            .as_deref()
            .ok_or_else(|| "No planet selected to salvage.".to_owned())?;
        let planet = self
            .planets
            .iter()
            .find(|planet| planet.id == planet_id)
            .ok_or_else(|| "That planet is no longer in your inventory.".to_owned())?;
        let invested_cost = investment_cost(planet);
        let recovery_credits = salvage_value_for_investment(invested_cost);
        Ok(SalvageQuote {
            planet: planet.clone(),
            purchase_cost: planet.purchase_price,
            invested_cost,
            recovery_credits,
            realized_profit: recovery_credits - invested_cost,
        })
    }

    /// Commits only the exact quote for the still-selected, unchanged world.
    pub fn salvage_quoted_planet(&mut self, quote: &SalvageQuote) -> Result<String, String> {
        self.require_started()?;
        if self.current_planet_id.as_deref() != Some(quote.planet.id.as_str()) {
            return Err("Select the quoted world again before confirming salvage.".to_owned());
        }
        if self.current_salvage_quote()? != *quote {
            return Err("The salvage quote changed. Review it again before confirming.".to_owned());
        }

        let planet_id = quote.planet.id.clone();
        let name = quote.planet.name.clone();
        self.credits += quote.recovery_credits;
        self.stats.planets_salvaged += 1;
        self.stats.total_revenue += quote.recovery_credits;
        self.stats.total_profit += quote.realized_profit;
        self.record_trade(TradeRecord {
            transaction_type: "salvage".to_owned(),
            planet_id: planet_id.clone(),
            planet_name: name.clone(),
            buyer_name: Some("Salvage Broker".to_owned()),
            purchase_cost: quote.purchase_cost,
            invested_cost: quote.invested_cost,
            sale_price: quote.recovery_credits,
            profit: quote.realized_profit,
            compatibility: 0.0,
            knowledge_award: 0,
        });
        self.planets.retain(|planet| planet.id != planet_id);
        self.current_planet_id = None;
        Ok(format!(
            "Salvaged {} for {} CR",
            name, quote.recovery_credits
        ))
    }

    /// Preserves the original immediate-salvage API using the checked quote path.
    pub fn salvage_current_planet(&mut self) -> Result<String, String> {
        let quote = self.current_salvage_quote()?;
        self.salvage_quoted_planet(&quote)
    }
}

/// Applies the existing 25% rounded recovery rule and 100 CR minimum.
pub fn salvage_value_for_investment(invested_cost: i64) -> i64 {
    ((invested_cost.max(0) as f32) * 0.25).round().max(100.0) as i64
}

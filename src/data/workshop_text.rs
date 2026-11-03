//! Required player-facing copy for the Workshop decision and forecast.

use super::ui_text::validate_nonblank;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopText {
    pub tools: WorkshopToolsText,
    pub world: WorkshopWorldText,
    pub salvage: WorkshopSalvageText,
    pub preview: WorkshopPreviewText,
    pub tutorial: WorkshopTutorialText,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopToolsText {
    pub heading: String,
    pub online_suffix: String,
    pub no_tools: String,
    pub low_intensity: String,
    pub standard_intensity: String,
    pub heavy_intensity: String,
    pub locked_intensity: String,
    pub scroll_up: String,
    pub scroll_down: String,
    pub scroll_position: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopWorldText {
    pub heading: String,
    pub investment_suffix: String,
    pub owned_heading: String,
    pub previous_page: String,
    pub next_page: String,
    pub page_position: String,
    pub select_title: String,
    pub select_detail: String,
    pub empty_title: String,
    pub empty_detail: String,
    pub scan_button: String,
    pub salvage_button: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopSalvageText {
    pub heading: String,
    pub detail: String,
    pub investment_label: String,
    pub recovery_label: String,
    pub realized_result_label: String,
    pub permanence_detail: String,
    pub cancel_button: String,
    pub confirm_button: String,
    pub unavailable_feedback: String,
    pub stale_feedback: String,
    pub confirmed_feedback: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopPreviewText {
    pub heading: String,
    pub no_tool_title: String,
    pub no_tool_detail: String,
    pub selected_buyer: String,
    pub suggested_buyer: String,
    pub no_buyer: String,
    pub columns: WorkshopColumnsText,
    pub axes: WorkshopAxesText,
    pub units: WorkshopUnitsText,
    pub unchanged: String,
    pub side_effect_legend: String,
    pub confidence_rough: String,
    pub confidence_improving: String,
    pub confidence_high: String,
    pub confidence_exact: String,
    pub available_credits: String,
    pub intervention_cost: String,
    pub remaining_credits: String,
    pub short_by: String,
    pub credits_unit: String,
    pub apply_button: String,
    pub forecast_error_prefix: String,
    pub unavailable: String,
    pub range_connector: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopColumnsText {
    pub current: String,
    pub after: String,
    pub change: String,
    pub target: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopAxesText {
    pub temperature: String,
    pub atmosphere: String,
    pub water: String,
    pub gravity: String,
    pub radiation: String,
    pub biosphere: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopUnitsText {
    pub temperature: String,
    pub atmosphere: String,
    pub water: String,
    pub water_change: String,
    pub gravity: String,
    /// Radiation and biosphere are dimensionless in the current simulation.
    pub radiation: String,
    pub biosphere: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopTutorialText {
    pub select_planet_title: String,
    pub select_planet_detail: String,
    pub use_tool_title: String,
    pub use_tool_detail: String,
}

impl WorkshopText {
    pub(super) fn validate(&self) -> Result<(), String> {
        self.tools.validate()?;
        self.world.validate()?;
        self.salvage.validate()?;
        self.preview.validate()?;
        self.tutorial.validate()
    }
}

impl WorkshopToolsText {
    fn validate(&self) -> Result<(), String> {
        validate_nonblank(
            "workshop",
            [
                ("tools.heading", self.heading.as_str()),
                ("tools.onlineSuffix", self.online_suffix.as_str()),
                ("tools.noTools", self.no_tools.as_str()),
                ("tools.lowIntensity", self.low_intensity.as_str()),
                ("tools.standardIntensity", self.standard_intensity.as_str()),
                ("tools.heavyIntensity", self.heavy_intensity.as_str()),
                ("tools.lockedIntensity", self.locked_intensity.as_str()),
                ("tools.scrollUp", self.scroll_up.as_str()),
                ("tools.scrollDown", self.scroll_down.as_str()),
                ("tools.scrollPosition", self.scroll_position.as_str()),
            ],
        )
    }
}

impl WorkshopWorldText {
    fn validate(&self) -> Result<(), String> {
        validate_nonblank(
            "workshop",
            [
                ("world.heading", self.heading.as_str()),
                ("world.investmentSuffix", self.investment_suffix.as_str()),
                ("world.ownedHeading", self.owned_heading.as_str()),
                ("world.previousPage", self.previous_page.as_str()),
                ("world.nextPage", self.next_page.as_str()),
                ("world.pagePosition", self.page_position.as_str()),
                ("world.selectTitle", self.select_title.as_str()),
                ("world.selectDetail", self.select_detail.as_str()),
                ("world.emptyTitle", self.empty_title.as_str()),
                ("world.emptyDetail", self.empty_detail.as_str()),
                ("world.scanButton", self.scan_button.as_str()),
                ("world.salvageButton", self.salvage_button.as_str()),
            ],
        )?;
        for placeholder in ["{first}", "{last}", "{total}"] {
            if !self.page_position.contains(placeholder) {
                return Err(format!(
                    "ui_text [configuration].workshop.world.pagePosition: must include {placeholder}"
                ));
            }
        }
        Ok(())
    }
}

impl WorkshopSalvageText {
    fn validate(&self) -> Result<(), String> {
        validate_nonblank(
            "workshop",
            [
                ("salvage.heading", self.heading.as_str()),
                ("salvage.detail", self.detail.as_str()),
                ("salvage.investmentLabel", self.investment_label.as_str()),
                ("salvage.recoveryLabel", self.recovery_label.as_str()),
                (
                    "salvage.realizedResultLabel",
                    self.realized_result_label.as_str(),
                ),
                ("salvage.permanenceDetail", self.permanence_detail.as_str()),
                ("salvage.cancelButton", self.cancel_button.as_str()),
                ("salvage.confirmButton", self.confirm_button.as_str()),
                (
                    "salvage.unavailableFeedback",
                    self.unavailable_feedback.as_str(),
                ),
                ("salvage.staleFeedback", self.stale_feedback.as_str()),
                (
                    "salvage.confirmedFeedback",
                    self.confirmed_feedback.as_str(),
                ),
            ],
        )?;
        for placeholder in ["{world}", "{recovery}", "{result}", "{unit}"] {
            if !self.confirmed_feedback.contains(placeholder) {
                return Err(format!(
                    "ui_text [configuration].workshop.salvage.confirmedFeedback: must include {placeholder}"
                ));
            }
        }
        Ok(())
    }
}

impl WorkshopTutorialText {
    fn validate(&self) -> Result<(), String> {
        validate_nonblank(
            "workshop",
            [
                (
                    "tutorial.selectPlanetTitle",
                    self.select_planet_title.as_str(),
                ),
                (
                    "tutorial.selectPlanetDetail",
                    self.select_planet_detail.as_str(),
                ),
                ("tutorial.useToolTitle", self.use_tool_title.as_str()),
                ("tutorial.useToolDetail", self.use_tool_detail.as_str()),
            ],
        )
    }
}

impl WorkshopPreviewText {
    fn validate(&self) -> Result<(), String> {
        self.validate_copy()?;
        self.validate_axes()?;
        self.validate_units()
    }

    fn validate_copy(&self) -> Result<(), String> {
        validate_nonblank(
            "workshop",
            [
                ("preview.heading", self.heading.as_str()),
                ("preview.noToolTitle", self.no_tool_title.as_str()),
                ("preview.noToolDetail", self.no_tool_detail.as_str()),
                ("preview.selectedBuyer", self.selected_buyer.as_str()),
                ("preview.suggestedBuyer", self.suggested_buyer.as_str()),
                ("preview.noBuyer", self.no_buyer.as_str()),
                ("preview.unchanged", self.unchanged.as_str()),
                ("preview.sideEffectLegend", self.side_effect_legend.as_str()),
                ("preview.confidenceRough", self.confidence_rough.as_str()),
                (
                    "preview.confidenceImproving",
                    self.confidence_improving.as_str(),
                ),
                ("preview.confidenceHigh", self.confidence_high.as_str()),
                ("preview.confidenceExact", self.confidence_exact.as_str()),
                ("preview.availableCredits", self.available_credits.as_str()),
                ("preview.interventionCost", self.intervention_cost.as_str()),
                ("preview.remainingCredits", self.remaining_credits.as_str()),
                ("preview.shortBy", self.short_by.as_str()),
                ("preview.creditsUnit", self.credits_unit.as_str()),
                ("preview.applyButton", self.apply_button.as_str()),
                (
                    "preview.forecastErrorPrefix",
                    self.forecast_error_prefix.as_str(),
                ),
                ("preview.unavailable", self.unavailable.as_str()),
                ("preview.rangeConnector", self.range_connector.as_str()),
            ],
        )?;
        validate_nonblank(
            "workshop",
            [
                ("preview.columns.current", self.columns.current.as_str()),
                ("preview.columns.after", self.columns.after.as_str()),
                ("preview.columns.change", self.columns.change.as_str()),
                ("preview.columns.target", self.columns.target.as_str()),
            ],
        )
    }

    fn validate_axes(&self) -> Result<(), String> {
        validate_nonblank(
            "workshop",
            [
                ("preview.axes.temperature", self.axes.temperature.as_str()),
                ("preview.axes.atmosphere", self.axes.atmosphere.as_str()),
                ("preview.axes.water", self.axes.water.as_str()),
                ("preview.axes.gravity", self.axes.gravity.as_str()),
                ("preview.axes.radiation", self.axes.radiation.as_str()),
                ("preview.axes.biosphere", self.axes.biosphere.as_str()),
            ],
        )
    }

    fn validate_units(&self) -> Result<(), String> {
        validate_nonblank(
            "workshop",
            [
                ("preview.units.temperature", self.units.temperature.as_str()),
                ("preview.units.atmosphere", self.units.atmosphere.as_str()),
                ("preview.units.water", self.units.water.as_str()),
                (
                    "preview.units.waterChange",
                    self.units.water_change.as_str(),
                ),
                ("preview.units.gravity", self.units.gravity.as_str()),
            ],
        )
    }
}

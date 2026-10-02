//! Required player-facing copy for shared shell, Settings, and Workshop.

use super::workshop_text::WorkshopText;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiText {
    pub shell: ShellText,
    pub settings: SettingsText,
    pub workshop: WorkshopText,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellText {
    pub brand: String,
    pub settings_button: String,
    pub home_button: String,
    pub cash_label: String,
    pub cash_unit: String,
    pub tabs: PhaseTabText,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseTabText {
    pub acquire: String,
    pub workshop: String,
    pub market: String,
    pub research: String,
    pub company: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsText {
    pub title: String,
    pub subtitle: String,
    pub close_button: String,
    pub display_heading: String,
    pub interface_text: SettingRowText,
    pub fullscreen: SettingRowText,
    pub reduced_motion: SettingRowText,
    pub performance_readout: SettingRowText,
    pub company_heading: String,
    pub restart_orientation_button: String,
    pub restart_orientation_detail: String,
    pub reset_company_button: String,
    pub reset_company_detail: String,
    pub controls_heading: String,
    pub controls_guidance: String,
    pub values: SettingValues,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettingRowText {
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettingValues {
    pub on: String,
    pub off: String,
    pub compact: String,
    pub standard: String,
    pub large: String,
}

impl UiText {
    pub fn validate(&self) -> Result<(), String> {
        self.shell.validate()?;
        self.settings.validate()?;
        self.workshop.validate()
    }
}

impl ShellText {
    fn validate(&self) -> Result<(), String> {
        validate_nonblank(
            "shell",
            [
                ("brand", self.brand.as_str()),
                ("settingsButton", self.settings_button.as_str()),
                ("homeButton", self.home_button.as_str()),
                ("cashLabel", self.cash_label.as_str()),
                ("cashUnit", self.cash_unit.as_str()),
                ("tabs.acquire", self.tabs.acquire.as_str()),
                ("tabs.workshop", self.tabs.workshop.as_str()),
                ("tabs.market", self.tabs.market.as_str()),
                ("tabs.research", self.tabs.research.as_str()),
                ("tabs.company", self.tabs.company.as_str()),
            ],
        )
    }
}

impl SettingsText {
    fn validate(&self) -> Result<(), String> {
        validate_nonblank(
            "settings",
            [
                ("title", self.title.as_str()),
                ("subtitle", self.subtitle.as_str()),
                ("closeButton", self.close_button.as_str()),
                ("displayHeading", self.display_heading.as_str()),
                ("interfaceText.label", self.interface_text.label.as_str()),
                ("interfaceText.detail", self.interface_text.detail.as_str()),
                ("fullscreen.label", self.fullscreen.label.as_str()),
                ("fullscreen.detail", self.fullscreen.detail.as_str()),
                ("reducedMotion.label", self.reduced_motion.label.as_str()),
                ("reducedMotion.detail", self.reduced_motion.detail.as_str()),
                (
                    "performanceReadout.label",
                    self.performance_readout.label.as_str(),
                ),
                (
                    "performanceReadout.detail",
                    self.performance_readout.detail.as_str(),
                ),
                ("companyHeading", self.company_heading.as_str()),
                (
                    "restartOrientationButton",
                    self.restart_orientation_button.as_str(),
                ),
                (
                    "restartOrientationDetail",
                    self.restart_orientation_detail.as_str(),
                ),
                ("resetCompanyButton", self.reset_company_button.as_str()),
                ("resetCompanyDetail", self.reset_company_detail.as_str()),
                ("controlsHeading", self.controls_heading.as_str()),
                ("controlsGuidance", self.controls_guidance.as_str()),
                ("values.on", self.values.on.as_str()),
                ("values.off", self.values.off.as_str()),
                ("values.compact", self.values.compact.as_str()),
                ("values.standard", self.values.standard.as_str()),
                ("values.large", self.values.large.as_str()),
            ],
        )
    }
}

pub(super) fn validate_nonblank<const N: usize>(
    group: &str,
    fields: [(&str, &str); N],
) -> Result<(), String> {
    for (name, value) in fields {
        if value.trim().is_empty() {
            return Err(format!(
                "ui_text [configuration].{group}.{name}: must not be blank"
            ));
        }
    }
    Ok(())
}

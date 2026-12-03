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
    pub menu_button: String,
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
    pub company_heading: String,
    pub restart_orientation_button: String,
    pub restart_orientation_detail: String,
    pub reset_company_button: String,
    pub reset_company_detail: String,
    pub controls_heading: String,
    pub controls_guidance: String,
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
                ("menuButton", self.menu_button.as_str()),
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

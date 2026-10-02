//! Shared logical type and control dimensions for the shell, Settings, and Workshop.

#[derive(Debug, Clone, Copy)]
pub(super) struct UiMetrics {
    pub(super) brand_font: f32,
    pub(super) body_font: f32,
    pub(super) supporting_font: f32,
    pub(super) minimum_control: f32,
    pub(super) phase_tab_height: f32,
    pub(super) header_action_gap: f32,
    pub(super) setting_row_step: f32,
}

pub(super) const UI_METRICS: UiMetrics = UiMetrics {
    brand_font: 18.0,
    body_font: 14.0,
    supporting_font: 12.0,
    minimum_control: 32.0,
    phase_tab_height: 34.0,
    header_action_gap: 12.0,
    setting_row_step: 72.0,
};

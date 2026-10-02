//! Readability and company settings for the shared display panel.

use super::metrics::UI_METRICS;
use super::*;

const SETTINGS_RECT: Rect = Rect::new(170.0, 48.0, 940.0, 624.0);

pub(super) fn draw_settings(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.01, 0.025, 0.88),
    );
    draw_surface(
        SETTINGS_RECT,
        &SurfaceStyle::new(Color::new(0.035, 0.075, 0.11, 1.0))
            .with_border(2.0, Color::new(0.22, 0.70, 0.90, 1.0))
            .with_top_highlight(3.0, Color::new(0.38, 0.88, 1.0, 0.85)),
    );
    let panel = SettingsRenderer {
        ctx,
        mouse,
        rect: SETTINGS_RECT,
    };
    panel.draw_header(actions);
    panel.draw_display_settings(actions);
    panel.draw_company_settings(actions);
    panel.draw_controls();
}

struct SettingsRenderer<'view, 'state> {
    ctx: &'view UiContext<'state>,
    mouse: Vec2,
    rect: Rect,
}

impl SettingsRenderer<'_, '_> {
    fn draw_header(&self, actions: &mut Vec<UiAction>) {
        let text = &self.ctx.data.ui_text.settings;
        draw_ui_text_ex(
            &text.title,
            self.rect.x + 28.0,
            self.rect.y + 42.0,
            TextStyle::new(UI_METRICS.brand_font, Color::new(0.48, 0.86, 1.0, 1.0)).params(),
        );
        draw_ui_text_ex(
            &text.subtitle,
            self.rect.x + 30.0,
            self.rect.y + 68.0,
            TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
        );
        if button(
            Rect::new(
                self.rect.right() - 104.0,
                self.rect.y + 16.0,
                84.0,
                UI_METRICS.minimum_control,
            ),
            &text.close_button,
            true,
            ButtonTone::Muted,
            self.mouse,
        ) {
            actions.push(UiAction::CloseSettings);
        }
    }

    fn draw_display_settings(&self, actions: &mut Vec<UiAction>) {
        let text = &self.ctx.data.ui_text.settings;
        self.draw_section(
            &text.display_heading,
            self.rect.x + 30.0,
            self.rect.y + 112.0,
        );
        let first_row_y = self.rect.y + 132.0;
        let row_step = UI_METRICS.setting_row_step;
        let rows = [
            SettingRow {
                origin: vec2(self.rect.x + 30.0, first_row_y),
                text: &text.interface_text,
                value: self.text_scale_label(),
                action: UiAction::CycleTextScale,
            },
            SettingRow {
                origin: vec2(self.rect.x + 30.0, first_row_y + row_step),
                text: &text.fullscreen,
                value: self.on_off(self.ctx.settings.fullscreen),
                action: UiAction::ToggleFullscreen,
            },
            SettingRow {
                origin: vec2(self.rect.x + 30.0, first_row_y + row_step * 2.0),
                text: &text.reduced_motion,
                value: self.on_off(self.ctx.settings.reduced_motion),
                action: UiAction::ToggleReducedMotion,
            },
            SettingRow {
                origin: vec2(self.rect.x + 30.0, first_row_y + row_step * 3.0),
                text: &text.performance_readout,
                value: self.on_off(self.ctx.settings.show_fps),
                action: UiAction::ToggleFps,
            },
        ];
        for row in rows {
            self.draw_setting_row(row, actions);
        }
    }

    fn draw_company_settings(&self, actions: &mut Vec<UiAction>) {
        let text = &self.ctx.data.ui_text.settings;
        self.draw_section(
            &text.company_heading,
            self.rect.x + 492.0,
            self.rect.y + 112.0,
        );
        if button(
            Rect::new(self.rect.x + 492.0, self.rect.y + 142.0, 382.0, 46.0),
            &text.restart_orientation_button,
            self.ctx.save_exists,
            ButtonTone::Muted,
            self.mouse,
        ) {
            actions.push(UiAction::RestartTutorial);
        }
        draw_text_block(
            &text.restart_orientation_detail,
            self.rect.x + 496.0,
            self.rect.y + 194.0,
            374.0,
            48.0,
            UI_METRICS.supporting_font,
            2.0,
            dark::TEXT_DIM,
        );
        if button(
            Rect::new(self.rect.x + 492.0, self.rect.y + 254.0, 382.0, 46.0),
            &text.reset_company_button,
            self.ctx.save_exists,
            ButtonTone::Muted,
            self.mouse,
        ) {
            actions.push(UiAction::OpenResetConfirm);
        }
        draw_text_block(
            &text.reset_company_detail,
            self.rect.x + 496.0,
            self.rect.y + 306.0,
            374.0,
            48.0,
            UI_METRICS.supporting_font,
            2.0,
            dark::TEXT_DIM,
        );
    }

    fn draw_controls(&self) {
        let text = &self.ctx.data.ui_text.settings;
        self.draw_section(
            &text.controls_heading,
            self.rect.x + 492.0,
            self.rect.y + 384.0,
        );
        draw_text_block(
            &text.controls_guidance,
            self.rect.x + 496.0,
            self.rect.y + 408.0,
            370.0,
            132.0,
            UI_METRICS.body_font,
            3.0,
            Color::new(0.67, 0.80, 0.84, 1.0),
        );
    }

    fn draw_section(&self, label: &str, x: f32, y: f32) {
        draw_ui_text_ex(
            label,
            x,
            y,
            TextStyle::new(
                UI_METRICS.supporting_font,
                Color::new(0.40, 0.82, 0.94, 1.0),
            )
            .params(),
        );
    }

    fn draw_setting_row(&self, row: SettingRow<'_>, actions: &mut Vec<UiAction>) {
        let rect = Rect::new(row.origin.x, row.origin.y, 420.0, 68.0);
        draw_surface(
            rect,
            &SurfaceStyle::new(Color::new(0.06, 0.12, 0.16, 1.0))
                .with_border(1.0, Color::new(0.20, 0.38, 0.46, 0.8)),
        );
        draw_ui_text_ex(
            &row.text.label,
            rect.x + 12.0,
            rect.y + 22.0,
            TextStyle::new(UI_METRICS.body_font, dark::TEXT_BRIGHT).params(),
        );
        let button_rect = Rect::new(rect.right() - 118.0, rect.y + 14.0, 106.0, 40.0);
        draw_text_block(
            &row.text.detail,
            rect.x + 12.0,
            rect.y + 30.0,
            button_rect.x - rect.x - 24.0,
            36.0,
            UI_METRICS.supporting_font,
            1.5,
            dark::TEXT_DIM,
        );
        if button(button_rect, row.value, true, ButtonTone::Muted, self.mouse) {
            actions.push(row.action);
        }
    }

    fn text_scale_label(&self) -> &str {
        let values = &self.ctx.data.ui_text.settings.values;
        if self.ctx.settings.ui_text_scale < 0.98 {
            &values.compact
        } else if self.ctx.settings.ui_text_scale > 1.05 {
            &values.large
        } else {
            &values.standard
        }
    }

    fn on_off(&self, enabled: bool) -> &str {
        let values = &self.ctx.data.ui_text.settings.values;
        if enabled {
            &values.on
        } else {
            &values.off
        }
    }
}

struct SettingRow<'a> {
    origin: Vec2,
    text: &'a SettingRowText,
    value: &'a str,
    action: UiAction,
}

//! Company options: orientation restart, company reset and controls. Volume
//! and display live on the shared toolkit settings page.

use super::metrics::UI_METRICS;
use super::*;

const SETTINGS_RECT: Rect = Rect::new(330.0, 100.0, 620.0, 500.0);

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

    fn draw_company_settings(&self, actions: &mut Vec<UiAction>) {
        let text = &self.ctx.data.ui_text.settings;
        self.draw_section(
            &text.company_heading,
            self.rect.x + 30.0,
            self.rect.y + 112.0,
        );
        if button(
            Rect::new(self.rect.x + 30.0, self.rect.y + 142.0, 560.0, 46.0),
            &text.restart_orientation_button,
            self.ctx.save_exists,
            ButtonTone::Muted,
            self.mouse,
        ) {
            actions.push(UiAction::RestartTutorial);
        }
        draw_text_block(
            &text.restart_orientation_detail,
            self.rect.x + 34.0,
            self.rect.y + 194.0,
            552.0,
            48.0,
            UI_METRICS.supporting_font,
            2.0,
            dark::TEXT_DIM,
        );
        if button(
            Rect::new(self.rect.x + 30.0, self.rect.y + 254.0, 560.0, 46.0),
            &text.reset_company_button,
            self.ctx.save_exists,
            ButtonTone::Muted,
            self.mouse,
        ) {
            actions.push(UiAction::OpenResetConfirm);
        }
        draw_text_block(
            &text.reset_company_detail,
            self.rect.x + 34.0,
            self.rect.y + 306.0,
            552.0,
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
            self.rect.x + 30.0,
            self.rect.y + 384.0,
        );
        draw_text_block(
            &text.controls_guidance,
            self.rect.x + 34.0,
            self.rect.y + 408.0,
            552.0,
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
}

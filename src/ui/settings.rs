//! Company options shown as a full-window page in the shared Settings flow.

use super::metrics::UI_METRICS;
use super::*;

const PAGE_PADDING: f32 = 48.0;
const COLUMN_GAP: f32 = 48.0;
const HEADER_RULE_Y: f32 = 118.0;
const OPTION_BUTTON_HEIGHT: f32 = 58.0;

pub(super) fn draw_settings(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.008, 0.02, 0.035, 1.0),
    );
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        3.0,
        Color::new(0.22, 0.70, 0.90, 1.0),
    );

    let column_width = (LOGICAL_WIDTH - PAGE_PADDING * 2.0 - COLUMN_GAP) * 0.5;
    let left_x = PAGE_PADDING;
    let right_x = left_x + column_width + COLUMN_GAP;
    let divider_x = LOGICAL_WIDTH * 0.5;

    draw_line(
        PAGE_PADDING,
        HEADER_RULE_Y,
        LOGICAL_WIDTH - PAGE_PADDING,
        HEADER_RULE_Y,
        1.5,
        Color::new(0.20, 0.58, 0.72, 0.75),
    );
    draw_line(
        divider_x,
        154.0,
        divider_x,
        560.0,
        1.0,
        Color::new(0.20, 0.48, 0.60, 0.45),
    );

    let panel = SettingsRenderer {
        ctx,
        mouse,
        left_x,
        right_x,
        column_width,
    };
    panel.draw_header(actions);
    panel.draw_company_settings(actions);
    panel.draw_controls();
}

struct SettingsRenderer<'view, 'state> {
    ctx: &'view UiContext<'state>,
    mouse: Vec2,
    left_x: f32,
    right_x: f32,
    column_width: f32,
}

impl SettingsRenderer<'_, '_> {
    fn draw_header(&self, actions: &mut Vec<UiAction>) {
        let text = &self.ctx.data.ui_text.settings;
        draw_ui_text_ex(
            &text.title,
            self.left_x,
            55.0,
            TextStyle::new(26.0, Color::new(0.48, 0.86, 1.0, 1.0)).params(),
        );
        draw_ui_text_ex(
            &text.subtitle,
            self.left_x + 2.0,
            84.0,
            TextStyle::new(16.0, dark::TEXT_DIM).params(),
        );
        let back_width = 188.0;
        if button(
            Rect::new(
                LOGICAL_WIDTH - PAGE_PADDING - back_width,
                32.0,
                back_width,
                46.0,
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
        self.draw_section(&text.company_heading, self.left_x, 165.0);
        if button(
            Rect::new(self.left_x, 194.0, self.column_width, OPTION_BUTTON_HEIGHT),
            &text.restart_orientation_button,
            self.ctx.save_exists,
            ButtonTone::Muted,
            self.mouse,
        ) {
            actions.push(UiAction::RestartTutorial);
        }
        draw_text_block(
            &text.restart_orientation_detail,
            self.left_x + 4.0,
            264.0,
            self.column_width - 8.0,
            54.0,
            UI_METRICS.supporting_font,
            3.0,
            dark::TEXT_DIM,
        );
        if button(
            Rect::new(self.left_x, 342.0, self.column_width, OPTION_BUTTON_HEIGHT),
            &text.reset_company_button,
            self.ctx.save_exists,
            ButtonTone::Muted,
            self.mouse,
        ) {
            actions.push(UiAction::OpenResetConfirm);
        }
        draw_text_block(
            &text.reset_company_detail,
            self.left_x + 4.0,
            412.0,
            self.column_width - 8.0,
            58.0,
            UI_METRICS.supporting_font,
            3.0,
            dark::TEXT_DIM,
        );
    }

    fn draw_controls(&self) {
        let text = &self.ctx.data.ui_text.settings;
        self.draw_section(&text.controls_heading, self.right_x, 165.0);
        draw_text_block(
            &text.controls_guidance,
            self.right_x + 4.0,
            202.0,
            self.column_width - 8.0,
            300.0,
            18.0,
            5.0,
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

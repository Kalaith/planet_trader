//! Focused disclosure and confirmation for one quoted world recovery.

use super::super::*;
use crate::ui::metrics::UI_METRICS;

const SALVAGE_MODAL: Rect = Rect::new(190.0, 82.0, 900.0, 556.0);

pub(super) fn draw_salvage_confirmation(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let Some(quote) = ctx.salvage_quote else {
        return;
    };
    let text = &ctx.data.ui_text.workshop.salvage;
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.01, 0.02, 0.9),
    );
    draw_surface(
        SALVAGE_MODAL,
        &SurfaceStyle::new(Color::new(0.045, 0.09, 0.13, 1.0))
            .with_border(2.0, Color::new(0.28, 0.72, 0.82, 1.0))
            .with_top_highlight(3.0, Color::new(0.40, 0.86, 1.0, 0.9)),
    );

    draw_salvage_heading(text);
    draw_world_context(quote);
    draw_financial_consequences(quote, text, &ctx.data.ui_text.workshop.preview.credits_unit);
    draw_confirmation_controls(text, mouse, actions);
}

fn draw_salvage_heading(text: &crate::data::WorkshopSalvageText) {
    draw_ui_text_ex(
        &text.heading,
        238.0,
        137.0,
        TextStyle::new(UI_METRICS.brand_font + 4.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &text.detail,
        238.0,
        164.0,
        800.0,
        44.0,
        UI_METRICS.body_font,
        2.0,
        dark::TEXT_DIM,
    );
}

fn draw_world_context(quote: &SalvageQuote) {
    draw_text_block(
        &quote.planet.name,
        238.0,
        226.0,
        390.0,
        56.0,
        UI_METRICS.brand_font + 4.0,
        2.0,
        dark::TEXT_BRIGHT,
    );
    draw_planet_orb(&quote.planet, vec2(432.0, 401.0), 104.0);
}

fn draw_financial_consequences(
    quote: &SalvageQuote,
    text: &crate::data::WorkshopSalvageText,
    credits_unit: &str,
) {
    for (label, value, y, color) in [
        (
            text.investment_label.as_str(),
            format!("{} {}", quote.invested_cost, credits_unit),
            286.0,
            dark::TEXT_BRIGHT,
        ),
        (
            text.recovery_label.as_str(),
            format!("{} {}", quote.recovery_credits, credits_unit),
            366.0,
            Color::new(0.49, 0.91, 0.68, 1.0),
        ),
        (
            text.realized_result_label.as_str(),
            format!("{:+} {}", quote.realized_profit, credits_unit),
            446.0,
            if quote.realized_profit >= 0 {
                Color::new(0.49, 0.91, 0.68, 1.0)
            } else {
                Color::new(1.0, 0.58, 0.50, 1.0)
            },
        ),
    ] {
        draw_ui_text_ex(
            label,
            682.0,
            y,
            TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
        );
        draw_text_right(
            &value,
            1034.0,
            y + 34.0,
            TextStyle::new(UI_METRICS.brand_font + 2.0, color),
        );
    }

    draw_text_block(
        &text.permanence_detail,
        682.0,
        502.0,
        350.0,
        40.0,
        UI_METRICS.supporting_font,
        2.0,
        Color::new(1.0, 0.69, 0.58, 1.0),
    );
}

fn draw_confirmation_controls(
    text: &crate::data::WorkshopSalvageText,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    if button(
        Rect::new(288.0, 566.0, 270.0, 48.0),
        &text.cancel_button,
        true,
        ButtonTone::Muted,
        mouse,
    ) {
        actions.push(UiAction::CancelSalvage);
    }
    if button(
        Rect::new(722.0, 566.0, 270.0, 48.0),
        &text.confirm_button,
        true,
        ButtonTone::Primary,
        mouse,
    ) {
        actions.push(UiAction::ConfirmSalvage);
    }
}

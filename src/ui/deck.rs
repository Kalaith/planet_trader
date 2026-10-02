//! Shared phase navigation and quiet header utilities.

use super::metrics::UI_METRICS;
use super::*;

pub(super) fn draw_deck(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_command_header(ctx, mouse, actions);
    draw_mode_bar(ctx, mouse, actions);

    match ctx.mode {
        GameplayMode::Acquire => acquisition::draw_acquisition(ctx, mouse, actions),
        GameplayMode::Workshop => workshop::draw_workshop(ctx, mouse, actions),
        GameplayMode::Market => market_deck::draw_market(ctx, mouse, actions),
        GameplayMode::Research => research::draw_research_page(ctx, mouse, actions),
        GameplayMode::Company => company::draw_company(ctx, mouse, actions),
    }
}

fn draw_command_header(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let text = &ctx.data.ui_text.shell;
    draw_ui_text_ex(
        &text.brand,
        HEADER.x + 8.0,
        HEADER.y + 32.0,
        TextStyle::new(UI_METRICS.brand_font, dark::TEXT_BRIGHT).params(),
    );
    draw_line(
        HEADER.x + 8.0,
        HEADER.bottom() + 2.0,
        HEADER.right() - 8.0,
        HEADER.bottom() + 2.0,
        1.0,
        Color::new(0.20, 0.40, 0.46, 0.38),
    );
    if matches!(ctx.mode, GameplayMode::Workshop | GameplayMode::Market) {
        draw_header_cash(ctx, text);
    }
    draw_header_buttons(text, mouse, actions);
}

fn draw_header_cash(ctx: &UiContext<'_>, text: &ShellText) {
    let cash = format!(
        "{} {} {}",
        text.cash_label, ctx.session.credits, text.cash_unit
    );
    draw_text_block(
        &cash,
        300.0,
        HEADER.y + 14.0,
        680.0,
        24.0,
        UI_METRICS.body_font,
        1.0,
        Color::new(0.66, 0.88, 0.72, 1.0),
    );
}

fn draw_header_buttons(text: &ShellText, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let home_x = HEADER.right() - 8.0 - 116.0;
    let settings_x = home_x - UI_METRICS.header_action_gap - 108.0;
    if button(
        Rect::new(settings_x, 23.0, 108.0, UI_METRICS.minimum_control),
        &text.settings_button,
        true,
        ButtonTone::Muted,
        mouse,
    ) {
        actions.push(UiAction::OpenSettings);
    }
    if button(
        Rect::new(home_x, 23.0, 116.0, UI_METRICS.minimum_control),
        &text.home_button,
        true,
        ButtonTone::Muted,
        mouse,
    ) {
        actions.push(UiAction::ReturnHome);
    }
}

fn draw_mode_bar(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let tabs = &ctx.data.ui_text.shell.tabs;
    let modes = [
        (GameplayMode::Acquire, tabs.acquire.as_str()),
        (GameplayMode::Workshop, tabs.workshop.as_str()),
        (GameplayMode::Market, tabs.market.as_str()),
        (GameplayMode::Research, tabs.research.as_str()),
        (GameplayMode::Company, tabs.company.as_str()),
    ];
    for (index, (mode, label)) in modes.into_iter().enumerate() {
        let tab = Rect::new(
            26.0 + index as f32 * 170.0,
            MODE_BAR.y + 4.0,
            160.0,
            UI_METRICS.phase_tab_height,
        );
        if button(tab, label, true, ButtonTone::Muted, mouse) {
            actions.push(UiAction::SetMode(mode));
        }
        if ctx.mode == mode {
            draw_rectangle(
                tab.x + 14.0,
                tab.bottom() - 2.0,
                tab.w - 28.0,
                2.0,
                Color::new(0.26, 0.70, 0.82, 1.0),
            );
        }
    }
}

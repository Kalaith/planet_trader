//! Active-world artwork, owned-world selection, and recovery placement.

use super::super::*;
use super::layout::*;
use super::portfolio::portfolio_page;
use crate::ui::metrics::UI_METRICS;

pub(super) fn draw_empty_portfolio(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let text = &ctx.data.ui_text.workshop.world;
    let center = EMPTY_STAGE.center();
    draw_ui_text_ex(
        &text.empty_title,
        center.x - 142.0,
        center.y - 58.0,
        TextStyle::new(UI_METRICS.brand_font, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &text.empty_detail,
        EMPTY_STAGE.x + 310.0,
        center.y - 34.0,
        EMPTY_STAGE.w - 620.0,
        60.0,
        UI_METRICS.body_font,
        2.0,
        dark::TEXT_DIM,
    );
    if button(
        Rect::new(center.x - 128.0, center.y + 52.0, 256.0, 48.0),
        &text.scan_button,
        true,
        ButtonTone::Primary,
        mouse,
    ) {
        actions.push(UiAction::OpenPurchase);
    }
}

pub(super) fn draw_unselected_worlds(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let text = &ctx.data.ui_text.workshop.world;
    draw_ui_text_ex(
        &text.select_title,
        WORLD_PANEL.x + 22.0,
        326.0,
        TextStyle::new(UI_METRICS.brand_font, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &text.select_detail,
        WORLD_PANEL.x + 22.0,
        349.0,
        WORLD_PANEL.w - 44.0,
        44.0,
        UI_METRICS.body_font,
        2.0,
        dark::TEXT_DIM,
    );
    draw_portfolio(ctx, mouse, actions);
}

pub(super) fn draw_active_world(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let text = &ctx.data.ui_text.workshop.world;
    let Some(planet) = ctx.session.current_planet() else {
        return;
    };
    draw_ui_text_ex(
        &text.heading,
        WORLD_PANEL.x + 18.0,
        146.0,
        TextStyle::new(
            UI_METRICS.supporting_font,
            Color::new(0.38, 0.76, 0.86, 1.0),
        )
        .params(),
    );
    if button(
        SALVAGE_BUTTON,
        &text.salvage_button,
        ctx.session.current_planet().is_some(),
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::ScrapPlanet);
    }
    draw_text_block(
        &planet.name,
        WORLD_PANEL.x + 18.0,
        157.0,
        WORLD_PANEL.w - 36.0,
        38.0,
        22.0,
        1.0,
        dark::TEXT_BRIGHT,
    );
    draw_ui_text_ex(
        &format!(
            "{}  /  {} {}",
            planet.planet_type.name, planet.invested_cost, text.investment_suffix
        ),
        WORLD_PANEL.x + 20.0,
        211.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    ctx.ui.with_clip(WORLD_ORB_VIEWPORT, || {
        draw_planet_orb(planet, vec2(WORLD_PANEL.center().x, 376.0), 154.0);
    });
    draw_portfolio(ctx, mouse, actions);
}

pub(super) fn draw_select_world_hint(ctx: &UiContext<'_>) {
    let visible_first = portfolio_row(0);
    draw_rectangle_lines(
        visible_first.x - 3.0,
        visible_first.y - 3.0,
        visible_first.w + 6.0,
        visible_first.h + 6.0,
        3.0,
        Color::new(0.42, 0.92, 1.0, 0.82),
    );
    draw_workshop_hint(
        &ctx.data.ui_text.workshop.tutorial.select_planet_title,
        &ctx.data.ui_text.workshop.tutorial.select_planet_detail,
    );
}

pub(super) fn draw_use_tool_hint(ctx: &UiContext<'_>) {
    draw_rectangle_lines(
        TOOL_LIST_VIEWPORT.x - 3.0,
        TOOL_LIST_VIEWPORT.y - 3.0,
        TOOL_LIST_VIEWPORT.w + 6.0,
        TOOL_LIST_VIEWPORT.h + 6.0,
        3.0,
        Color::new(0.42, 0.92, 1.0, 0.62),
    );
    draw_rectangle_lines(
        APPLY_BUTTON.x - 3.0,
        APPLY_BUTTON.y - 3.0,
        APPLY_BUTTON.w + 6.0,
        APPLY_BUTTON.h + 6.0,
        3.0,
        Color::new(0.42, 0.92, 1.0, 0.82),
    );
    draw_workshop_hint(
        &ctx.data.ui_text.workshop.tutorial.use_tool_title,
        &ctx.data.ui_text.workshop.tutorial.use_tool_detail,
    );
}

fn draw_workshop_hint(title: &str, detail: &str) {
    draw_surface(
        WORLD_HINT,
        &SurfaceStyle::new(Color::new(0.025, 0.09, 0.13, 0.98))
            .with_top_highlight(2.0, Color::new(0.42, 0.90, 1.0, 0.85)),
    );
    draw_ui_text_ex(
        title,
        WORLD_HINT.x + 10.0,
        WORLD_HINT.y + 15.0,
        TextStyle::new(UI_METRICS.supporting_font, Color::new(0.42, 0.88, 1.0, 1.0)).params(),
    );
    draw_ui_text_ex(
        detail,
        WORLD_HINT.x + 10.0,
        WORLD_HINT.y + 31.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_BRIGHT).params(),
    );
}

fn draw_portfolio(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let text = &ctx.data.ui_text.workshop.world;
    let page = portfolio_page(ctx.session.planets.len(), ctx.inventory_scroll);
    if button(
        PORTFOLIO_PREVIOUS_BUTTON,
        &text.previous_page,
        page.can_previous,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::ScrollInventory(-1));
    }
    let position = text
        .page_position
        .replace("{first}", &(page.first_index + 1).to_string())
        .replace("{last}", &page.end_index.to_string())
        .replace("{total}", &page.total.to_string());
    draw_ui_text_ex(
        &text.owned_heading,
        PORTFOLIO_POSITION.x + 4.0,
        PORTFOLIO_POSITION.y + 21.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    draw_ui_text_ex(
        &position,
        PORTFOLIO_POSITION.x + 124.0,
        PORTFOLIO_POSITION.y + 21.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_BRIGHT).params(),
    );
    if button(
        PORTFOLIO_NEXT_BUTTON,
        &text.next_page,
        page.can_next,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::ScrollInventory(1));
    }
    ctx.ui.with_clip(PORTFOLIO_VIEWPORT, || {
        for (world_index, planet) in ctx
            .session
            .planets
            .iter()
            .enumerate()
            .skip(page.first_index)
            .take(page.end_index.saturating_sub(page.first_index))
        {
            let row_index = world_index.saturating_sub(page.first_index);
            let row = portfolio_row(row_index);
            let Some(visible_row) = row.intersect(PORTFOLIO_VIEWPORT) else {
                continue;
            };
            draw_portfolio_row(ctx, planet, row, visible_row, mouse);
            if portfolio_row_contains_pointer(row_index, mouse)
                && is_mouse_button_released(MouseButton::Left)
            {
                actions.push(UiAction::SelectPlanet(planet.id.clone()));
            }
        }
    });
}

fn draw_portfolio_row(
    ctx: &UiContext<'_>,
    planet: &Planet,
    row: Rect,
    visible_row: Rect,
    mouse: Vec2,
) {
    let selected = ctx.session.current_planet_id.as_deref() == Some(planet.id.as_str());
    let hovered = visible_row.contains_point(mouse);
    let fill = match (selected, hovered) {
        (true, _) => Color::new(0.07, 0.22, 0.28, 0.94),
        (false, true) => Color::new(0.06, 0.13, 0.17, 0.88),
        (false, false) => Color::new(0.035, 0.075, 0.09, 0.70),
    };
    draw_rectangle(row.x, row.y, row.w, row.h, fill);
    draw_text_block(
        &planet.name,
        row.x + 10.0,
        row.y + 3.0,
        row.w - 20.0,
        row.h - 5.0,
        UI_METRICS.body_font,
        1.0,
        if selected {
            dark::TEXT_BRIGHT
        } else {
            dark::TEXT
        },
    );
}

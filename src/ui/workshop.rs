//! Workshop composition, forecast display, and contained list input.

use super::*;

mod layout;
mod picker;
mod portfolio;
mod presentation;
mod preview;
mod world;

pub use layout::{
    portfolio_row_contains_pointer, step_tool_scroll, tool_row_contains_pointer,
    tool_scroll_metrics, workshop_wheel_target, ToolScrollMetrics, WorkshopScrollAvailability,
    WorkshopScrollTarget,
};
pub use portfolio::{portfolio_page, portfolio_page_for_world, step_portfolio_page, PortfolioPage};
pub use presentation::{
    present_current_axes, present_preview, WorkshopAxisPresentation, WorkshopCurrentInput,
    WorkshopCurrentPresentation, WorkshopPreviewInput, WorkshopPreviewPresentation, WorkshopTarget,
};

pub(super) fn draw_workshop(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let has_worlds = !ctx.session.planets.is_empty();
    draw_workshop_floor(has_worlds);
    if ctx.session.planets.is_empty() {
        world::draw_empty_portfolio(ctx, mouse, actions);
    } else if ctx.session.current_planet().is_none() {
        world::draw_unselected_worlds(ctx, mouse, actions);
    } else {
        picker::draw_tool_picker(ctx, mouse, actions);
        world::draw_active_world(ctx, mouse, actions);
        preview::draw_active_preview(ctx, mouse, actions);
    }
}

pub(super) fn draw_tutorial_hint(ctx: &UiContext<'_>) {
    match ctx.session.tutorial_step {
        TutorialStep::SelectPlanet => world::draw_select_world_hint(ctx),
        TutorialStep::UseTool => world::draw_use_tool_hint(ctx),
        _ => {}
    }
}

fn draw_workshop_floor(has_worlds: bool) {
    draw_rectangle(
        18.0,
        120.0,
        1244.0,
        586.0,
        Color::new(0.012, 0.035, 0.052, 1.0),
    );
    if !has_worlds {
        return;
    }
    draw_rectangle(
        18.0,
        120.0,
        260.0,
        586.0,
        Color::new(0.022, 0.055, 0.073, 0.96),
    );
    draw_rectangle(
        666.0,
        120.0,
        596.0,
        586.0,
        Color::new(0.025, 0.058, 0.075, 0.96),
    );
    draw_line(
        278.0,
        142.0,
        278.0,
        684.0,
        1.0,
        Color::new(0.20, 0.56, 0.66, 0.22),
    );
    draw_line(
        658.0,
        142.0,
        658.0,
        684.0,
        1.0,
        Color::new(0.20, 0.56, 0.66, 0.22),
    );
}

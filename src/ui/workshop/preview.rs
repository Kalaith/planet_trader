//! Single authoritative preview and the cost-controlled Apply action.

use super::super::*;
use super::layout::*;
use super::presentation::{
    present_current_axes, present_preview, WorkshopAxisPresentation, WorkshopCurrentInput,
    WorkshopPreviewInput, WorkshopTarget,
};
use crate::ui::metrics::UI_METRICS;

pub(super) fn draw_active_preview(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_panel_heading(ctx);
    let Some(planet) = ctx.session.current_planet() else {
        return;
    };
    let target = workshop_target(ctx, planet);
    let Some(tool) = selected_workshop_tool(ctx) else {
        draw_unselected_tool_preview(ctx, planet, target);
        return;
    };
    draw_selected_tool_preview(ctx, planet, tool, target, mouse, actions);
}

fn draw_panel_heading(ctx: &UiContext<'_>) {
    draw_ui_text_ex(
        &ctx.data.ui_text.workshop.preview.heading,
        PREVIEW_PANEL.x + 14.0,
        146.0,
        TextStyle::new(UI_METRICS.body_font, Color::new(0.42, 0.82, 0.94, 1.0)).params(),
    );
}

fn draw_unselected_tool_preview(ctx: &UiContext<'_>, planet: &Planet, target: WorkshopTarget<'_>) {
    let text = &ctx.data.ui_text.workshop.preview;
    draw_ui_text_ex(
        &text.no_tool_title,
        PREVIEW_PANEL.x + 14.0,
        178.0,
        TextStyle::new(UI_METRICS.brand_font, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &text.no_tool_detail,
        PREVIEW_PANEL.x + 14.0,
        190.0,
        PREVIEW_PANEL.w - 28.0,
        44.0,
        UI_METRICS.body_font,
        2.0,
        dark::TEXT_DIM,
    );
    let current = present_current_axes(WorkshopCurrentInput {
        planet,
        current_credits: ctx.session.credits,
        target,
        text,
    });
    draw_target_heading(&current.target_heading, target_buyer_name(target), 248.0);
    draw_current_credits(ctx, current.current_credits);
    draw_current_only_table(ctx, &current.rows, 308.0);
}

fn draw_current_credits(ctx: &UiContext<'_>, amount: i64) {
    let text = &ctx.data.ui_text.workshop.preview;
    draw_ui_text_ex(
        &text.available_credits,
        PREVIEW_PANEL.x + 14.0,
        273.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    draw_ui_text_ex(
        &format!("{} {}", amount, text.credits_unit),
        PREVIEW_PANEL.x + 143.0,
        289.0,
        TextStyle::new(UI_METRICS.body_font, dark::TEXT_BRIGHT).params(),
    );
}

fn draw_selected_tool_preview(
    ctx: &UiContext<'_>,
    planet: &Planet,
    tool: &Tool,
    target: WorkshopTarget<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let forecast =
        ctx.session
            .forecast_intervention(tool, ctx.tool_intensity, &ctx.data.engineering_rules);
    let presentation = present_preview(WorkshopPreviewInput {
        planet,
        forecast: forecast.as_ref().map_err(String::as_str),
        target,
        text: &ctx.data.ui_text.workshop.preview,
    });
    draw_selected_tool_header(tool, &presentation.confidence);
    if let Some(error) = &presentation.forecast_error {
        draw_text_block(
            error,
            PREVIEW_PANEL.x + 14.0,
            229.0,
            378.0,
            40.0,
            UI_METRICS.supporting_font,
            1.0,
            Color::new(1.0, 0.62, 0.42, 1.0),
        );
    }
    draw_target_heading(
        &presentation.target_heading,
        target_buyer_name(target),
        236.0,
    );
    draw_forecast_table(ctx, &presentation.rows, 284.0);
    draw_side_effect_legend(ctx);
    draw_accounting_and_apply(ctx, tool, &presentation, mouse, actions);
}

fn draw_selected_tool_header(tool: &Tool, confidence: &Option<String>) {
    draw_text_block(
        &tool.name,
        PREVIEW_PANEL.x + 14.0,
        157.0,
        PREVIEW_PANEL.w - 28.0,
        27.0,
        UI_METRICS.brand_font,
        1.0,
        dark::TEXT_BRIGHT,
    );
    draw_text_block(
        &tool.description,
        PREVIEW_PANEL.x + 14.0,
        183.0,
        PREVIEW_PANEL.w - 28.0,
        42.0,
        UI_METRICS.body_font,
        2.0,
        dark::TEXT_DIM,
    );
    if let Some(confidence) = confidence {
        draw_text_right(
            confidence,
            PREVIEW_PANEL.right() - 14.0,
            146.0,
            TextStyle::new(UI_METRICS.supporting_font, Color::new(1.0, 0.75, 0.38, 1.0)),
        );
    }
}

fn draw_target_heading(label: &str, buyer: Option<&str>, y: f32) {
    let target_x = PREVIEW_PANEL.x + 414.0;
    draw_ui_text_ex(
        label,
        target_x,
        y,
        TextStyle::new(
            UI_METRICS.supporting_font,
            Color::new(0.42, 0.82, 0.94, 1.0),
        )
        .params(),
    );
    if let Some(name) = buyer {
        draw_text_block(
            name,
            target_x,
            y + 4.0,
            PREVIEW_PANEL.right() - target_x - 12.0,
            34.0,
            UI_METRICS.supporting_font,
            1.0,
            dark::TEXT_BRIGHT,
        );
    }
}

fn draw_current_only_table(ctx: &UiContext<'_>, rows: &[WorkshopAxisPresentation], header_y: f32) {
    let text = &ctx.data.ui_text.workshop.preview;
    draw_ui_text_ex(
        &text.columns.current,
        PREVIEW_PANEL.x + 143.0,
        header_y,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    draw_ui_text_ex(
        &text.columns.target,
        PREVIEW_PANEL.x + 414.0,
        header_y,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    for (index, row) in rows.iter().enumerate() {
        draw_current_only_row(row, index, header_y + 12.0);
    }
}

fn draw_current_only_row(row: &WorkshopAxisPresentation, index: usize, top: f32) {
    let y = top + index as f32 * 48.0;
    draw_ui_text_ex(
        &row.label,
        PREVIEW_PANEL.x + 14.0,
        y + 17.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    draw_ui_text_ex(
        &row.current,
        PREVIEW_PANEL.x + 143.0,
        y + 17.0,
        TextStyle::new(UI_METRICS.body_font, dark::TEXT_BRIGHT).params(),
    );
    draw_ui_text_ex(
        &row.target,
        PREVIEW_PANEL.x + 414.0,
        y + 17.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT).params(),
    );
}

fn draw_forecast_table(ctx: &UiContext<'_>, rows: &[WorkshopAxisPresentation], header_y: f32) {
    let columns = &ctx.data.ui_text.workshop.preview.columns;
    draw_ui_text_ex(
        &columns.current,
        PREVIEW_PANEL.x + 124.0,
        header_y,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    draw_ui_text_ex(
        &columns.after,
        PREVIEW_PANEL.x + 203.0,
        header_y,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    draw_ui_text_ex(
        &columns.change,
        PREVIEW_PANEL.x + 306.0,
        header_y,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    draw_ui_text_ex(
        &columns.target,
        PREVIEW_PANEL.x + 426.0,
        header_y,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    for (index, row) in rows.iter().enumerate() {
        draw_forecast_row(row, index, header_y + 12.0);
    }
}

fn draw_forecast_row(row: &WorkshopAxisPresentation, index: usize, top: f32) {
    let y = top + index as f32 * 38.0;
    let color = if row.is_affected {
        dark::TEXT_BRIGHT
    } else {
        dark::TEXT_DIM
    };
    let label = if row.includes_side_effect {
        format!("{} *", row.label)
    } else {
        row.label.clone()
    };
    draw_text_block(
        &label,
        PREVIEW_PANEL.x + 14.0,
        y + 2.0,
        102.0,
        34.0,
        UI_METRICS.supporting_font,
        1.0,
        color,
    );
    draw_text_block(
        &row.current,
        PREVIEW_PANEL.x + 124.0,
        y + 2.0,
        76.0,
        34.0,
        UI_METRICS.supporting_font,
        1.0,
        color,
    );
    draw_text_block(
        row.after.as_deref().unwrap_or_default(),
        PREVIEW_PANEL.x + 203.0,
        y + 2.0,
        96.0,
        34.0,
        UI_METRICS.supporting_font,
        1.0,
        color,
    );
    draw_text_block(
        row.change.as_deref().unwrap_or_default(),
        PREVIEW_PANEL.x + 306.0,
        y + 2.0,
        114.0,
        34.0,
        UI_METRICS.supporting_font,
        1.0,
        color,
    );
    draw_text_block(
        &row.target,
        PREVIEW_PANEL.x + 426.0,
        y + 2.0,
        PREVIEW_PANEL.right() - (PREVIEW_PANEL.x + 426.0) - 12.0,
        34.0,
        UI_METRICS.supporting_font,
        1.0,
        dark::TEXT,
    );
}

fn draw_side_effect_legend(ctx: &UiContext<'_>) {
    draw_ui_text_ex(
        &ctx.data.ui_text.workshop.preview.side_effect_legend,
        PREVIEW_PANEL.x + 14.0,
        540.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
}

fn draw_accounting_and_apply(
    ctx: &UiContext<'_>,
    tool: &Tool,
    presentation: &super::presentation::WorkshopPreviewPresentation,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_accounting_column(
        PREVIEW_PANEL.x + 14.0,
        &ctx.data.ui_text.workshop.preview.available_credits,
        presentation.current_credits,
        ctx,
    );
    draw_accounting_column(
        PREVIEW_PANEL.x + 186.0,
        &ctx.data.ui_text.workshop.preview.intervention_cost,
        presentation.cost,
        ctx,
    );
    draw_accounting_column(
        PREVIEW_PANEL.x + 345.0,
        &ctx.data.ui_text.workshop.preview.remaining_credits,
        presentation.remaining_credits,
        ctx,
    );
    draw_shortfall(ctx, presentation);
    if button(
        APPLY_BUTTON,
        &ctx.data.ui_text.workshop.preview.apply_button,
        presentation.can_apply,
        ButtonTone::Positive,
        mouse,
    ) {
        actions.push(UiAction::ApplyTool(tool.id.clone()));
    }
}

fn draw_accounting_column(x: f32, label: &str, value: Option<i64>, ctx: &UiContext<'_>) {
    draw_ui_text_ex(
        label,
        x,
        560.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
    let display = value
        .map(|amount| {
            format!(
                "{} {}",
                amount, ctx.data.ui_text.workshop.preview.credits_unit
            )
        })
        .unwrap_or_else(|| ctx.data.ui_text.workshop.preview.unavailable.clone());
    draw_ui_text_ex(
        &display,
        x,
        583.0,
        TextStyle::new(UI_METRICS.body_font, dark::TEXT_BRIGHT).params(),
    );
}

fn draw_shortfall(
    ctx: &UiContext<'_>,
    presentation: &super::presentation::WorkshopPreviewPresentation,
) {
    if let Some(shortfall) = presentation.shortfall {
        draw_ui_text_ex(
            &format!(
                "{} {} {}",
                ctx.data.ui_text.workshop.preview.short_by,
                shortfall,
                ctx.data.ui_text.workshop.preview.credits_unit
            ),
            PREVIEW_PANEL.x + 14.0,
            611.0,
            TextStyle::new(UI_METRICS.body_font, Color::new(1.0, 0.62, 0.42, 1.0)).params(),
        );
    }
}

fn selected_workshop_tool<'a>(ctx: &'a UiContext<'_>) -> Option<&'a Tool> {
    ctx.expanded_tool.and_then(|id| {
        ctx.data
            .terraforming_tools
            .iter()
            .find(|tool| tool.id == id && !tool_is_locked(tool, &ctx.session.completed_research))
    })
}

fn workshop_target<'a>(ctx: &'a UiContext<'_>, planet: &Planet) -> WorkshopTarget<'a> {
    if let Some(buyer) = ctx
        .expanded_buyer
        .and_then(|id| ctx.session.alien_buyers.iter().find(|buyer| buyer.id == id))
    {
        return WorkshopTarget::Selected(buyer);
    }
    best_market_route(planet, &ctx.session.alien_buyers)
        .map(|(buyer, _, _, _)| WorkshopTarget::Suggested(buyer))
        .unwrap_or(WorkshopTarget::None)
}

fn target_buyer_name(target: WorkshopTarget<'_>) -> Option<&str> {
    match target {
        WorkshopTarget::Selected(buyer) | WorkshopTarget::Suggested(buyer) => {
            Some(buyer.name.as_str())
        }
        WorkshopTarget::None => None,
    }
}

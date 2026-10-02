//! Compact tool rows with matching clipped rendering and hit testing.

use super::super::*;
use super::layout::*;
use crate::data::WorkshopToolsText;
use crate::ui::metrics::UI_METRICS;
use macroquad_toolkit::ui::{button_rect_enabled_styled_ex_at, ButtonStyle, ButtonTrigger};

pub(super) fn draw_tool_picker(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let text = &ctx.data.ui_text.workshop.tools;
    let unlocked: Vec<_> = ctx
        .data
        .terraforming_tools
        .iter()
        .filter(|tool| !tool_is_locked(tool, &ctx.session.completed_research))
        .collect();
    draw_picker_heading(text, unlocked.len());
    draw_intensity_controls(ctx, mouse, actions);
    if unlocked.is_empty() {
        draw_text_block(
            &text.no_tools,
            PICKER_PANEL.x + 12.0,
            247.0,
            PICKER_PANEL.w - 24.0,
            48.0,
            UI_METRICS.body_font,
            2.0,
            dark::TEXT_DIM,
        );
    }
    draw_tool_rows(ctx, &unlocked, mouse, actions);
    draw_scroll_strip(ctx, unlocked.len(), mouse, actions);
}

fn draw_picker_heading(text: &WorkshopToolsText, tool_count: usize) {
    draw_ui_text_ex(
        &text.heading,
        PICKER_PANEL.x + 8.0,
        146.0,
        TextStyle::new(UI_METRICS.body_font, Color::new(0.42, 0.82, 0.94, 1.0)).params(),
    );
    draw_ui_text_ex(
        &format!("{} {}", tool_count, text.online_suffix),
        PICKER_PANEL.x + 8.0,
        164.0,
        TextStyle::new(UI_METRICS.supporting_font, dark::TEXT_DIM).params(),
    );
}

fn draw_intensity_controls(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let text = &ctx.data.ui_text.workshop.tools;
    let variable = tool_intensity_is_available(
        ToolIntensity::Low,
        &ctx.session.completed_research,
        &ctx.data.engineering_rules,
    );
    for (index, (intensity, label)) in [
        (ToolIntensity::Low, text.low_intensity.as_str()),
        (ToolIntensity::Standard, text.standard_intensity.as_str()),
        (ToolIntensity::Heavy, text.heavy_intensity.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        let enabled = intensity == ToolIntensity::Standard || variable;
        let tone = if ctx.tool_intensity == intensity {
            ButtonTone::Primary
        } else {
            ButtonTone::Muted
        };
        if compact_button(INTENSITY_BUTTONS[index], label, enabled, tone, mouse) {
            actions.push(UiAction::SetToolIntensity(intensity));
        }
    }
    if !variable {
        draw_ui_text_ex(
            &text.locked_intensity,
            PICKER_PANEL.x + 8.0,
            222.0,
            TextStyle::new(
                UI_METRICS.supporting_font,
                Color::new(0.76, 0.61, 0.32, 1.0),
            )
            .params(),
        );
    }
}

fn draw_tool_rows(
    ctx: &UiContext<'_>,
    unlocked: &[&Tool],
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let metrics = tool_scroll_metrics(unlocked.len());
    let scroll = normalize_tool_scroll(ctx.tool_scroll, metrics);
    ctx.ui.with_clip(TOOL_LIST_VIEWPORT, || {
        for (index, tool) in unlocked.iter().enumerate() {
            let row = tool_row(index, scroll);
            let Some(visible_row) = row.intersect(TOOL_LIST_VIEWPORT) else {
                continue;
            };
            draw_tool_row(ctx, tool, row, visible_row, mouse);
            if tool_row_contains_pointer(index, scroll, mouse)
                && is_mouse_button_released(MouseButton::Left)
            {
                actions.push(UiAction::ToggleTool(tool.id.clone()));
            }
        }
    });
}

fn draw_tool_row(ctx: &UiContext<'_>, tool: &Tool, row: Rect, visible_row: Rect, mouse: Vec2) {
    let selected = ctx.expanded_tool == Some(tool.id.as_str());
    let hovered = visible_row.contains_point(mouse);
    if selected || hovered {
        draw_rectangle(
            row.x,
            row.y,
            row.w,
            row.h,
            if selected {
                Color::new(0.07, 0.22, 0.28, 0.94)
            } else {
                Color::new(0.06, 0.13, 0.17, 0.80)
            },
        );
    }
    draw_rectangle(
        row.x,
        row.y + 5.0,
        4.0,
        row.h - 10.0,
        if selected {
            Color::new(0.36, 0.91, 1.0, 1.0)
        } else {
            Color::new(0.20, 0.55, 0.64, 0.48)
        },
    );
    draw_text_block(
        &tool.name,
        row.x + 12.0,
        row.y + 5.0,
        row.w - 82.0,
        row.h - 8.0,
        UI_METRICS.body_font,
        1.0,
        if selected {
            dark::TEXT_BRIGHT
        } else {
            dark::TEXT
        },
    );
    draw_text_right(
        &format!(
            "{} {}",
            tool_cost(tool, ctx.tool_intensity, &ctx.data.engineering_rules),
            ctx.data.ui_text.workshop.preview.credits_unit
        ),
        row.right() - 8.0,
        row.y + row.h / 2.0 + 4.0,
        TextStyle::new(
            UI_METRICS.supporting_font,
            Color::new(0.64, 0.82, 0.86, 1.0),
        ),
    );
    draw_line(
        row.x + 8.0,
        row.bottom(),
        row.right() - 4.0,
        row.bottom(),
        1.0,
        Color::new(0.15, 0.34, 0.40, 0.34),
    );
}

fn draw_scroll_strip(
    ctx: &UiContext<'_>,
    tool_count: usize,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let metrics = tool_scroll_metrics(tool_count);
    let scroll = normalize_tool_scroll(ctx.tool_scroll, metrics);
    if compact_button(
        TOOL_SCROLL_UP,
        &ctx.data.ui_text.workshop.tools.scroll_up,
        scroll > 0.0,
        ButtonTone::Muted,
        mouse,
    ) {
        actions.push(UiAction::ScrollTools(-1));
    }
    if compact_button(
        TOOL_SCROLL_DOWN,
        &ctx.data.ui_text.workshop.tools.scroll_down,
        scroll < metrics.maximum_offset(),
        ButtonTone::Muted,
        mouse,
    ) {
        actions.push(UiAction::ScrollTools(1));
    }
    let first_row = (scroll / metrics.step).floor() as usize + 1;
    let last_row = ((scroll + metrics.viewport_height) / metrics.step).ceil() as usize;
    draw_text_centered_in_box(
        &format!(
            "{} {}-{} / {}",
            ctx.data.ui_text.workshop.tools.scroll_position,
            first_row.min(tool_count),
            last_row.min(tool_count),
            tool_count
        ),
        TOOL_SCROLL_POSITION.x,
        TOOL_SCROLL_POSITION.y,
        TOOL_SCROLL_POSITION.w,
        TOOL_SCROLL_POSITION.h,
        UI_METRICS.supporting_font,
        dark::TEXT_DIM,
    );
}

fn compact_button(rect: Rect, label: &str, enabled: bool, tone: ButtonTone, mouse: Vec2) -> bool {
    let style = ButtonStyle::from_tone(tone);
    button_rect_enabled_styled_ex_at(
        rect,
        label,
        enabled,
        &style,
        TextStyle::new(UI_METRICS.body_font, style.text_color),
        ButtonTrigger::Release,
        mouse,
    )
}

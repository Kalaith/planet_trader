//! Shared Workshop rectangles and bounded tool-scroll policy.

use super::super::GameplayMode;
use crate::ui::metrics::UI_METRICS;
use macroquad::prelude::{Rect, Vec2};
use macroquad_toolkit::ui::RectExt;

pub(super) const PICKER_PANEL: Rect = Rect::new(18.0, 120.0, 260.0, 586.0);
pub(super) const WORLD_PANEL: Rect = Rect::new(286.0, 120.0, 372.0, 586.0);
pub(super) const PREVIEW_PANEL: Rect = Rect::new(666.0, 120.0, 596.0, 586.0);

pub(super) const INTENSITY_BUTTONS: [Rect; 3] = [
    Rect::new(26.0, 170.0, 72.0, UI_METRICS.minimum_control + 4.0),
    Rect::new(104.0, 170.0, 86.0, UI_METRICS.minimum_control + 4.0),
    Rect::new(196.0, 170.0, 72.0, UI_METRICS.minimum_control + 4.0),
];
pub(super) const TOOL_LIST_VIEWPORT: Rect = Rect::new(26.0, 232.0, 244.0, 414.0);
pub(super) const TOOL_SCROLL_UP: Rect =
    Rect::new(26.0, 656.0, 68.0, UI_METRICS.minimum_control + 4.0);
pub(super) const TOOL_SCROLL_POSITION: Rect =
    Rect::new(98.0, 656.0, 96.0, UI_METRICS.minimum_control + 4.0);
pub(super) const TOOL_SCROLL_DOWN: Rect =
    Rect::new(198.0, 656.0, 72.0, UI_METRICS.minimum_control + 4.0);

pub(super) const PORTFOLIO_PREVIOUS_BUTTON: Rect = Rect::new(300.0, 574.0, 86.0, 32.0);
pub(super) const PORTFOLIO_POSITION: Rect = Rect::new(390.0, 574.0, 190.0, 32.0);
pub(super) const PORTFOLIO_NEXT_BUTTON: Rect = Rect::new(584.0, 574.0, 60.0, 32.0);
pub(super) const PORTFOLIO_VIEWPORT: Rect = Rect::new(300.0, 610.0, 344.0, 96.0);
pub(super) const WORLD_HINT: Rect = Rect::new(300.0, 532.0, 344.0, 40.0);
pub(super) const EMPTY_STAGE: Rect = Rect::new(18.0, 120.0, 1244.0, 586.0);
pub(super) const WORLD_ORB_VIEWPORT: Rect = Rect::new(286.0, 222.0, 372.0, 310.0);
pub(super) const SALVAGE_BUTTON: Rect =
    Rect::new(534.0, 130.0, 108.0, UI_METRICS.minimum_control + 4.0);
pub(super) const APPLY_BUTTON: Rect = Rect::new(1038.0, 650.0, 206.0, 44.0);

const TOOL_ROW_HEIGHT: f32 = 45.0;
const TOOL_ROW_GAP: f32 = 4.0;
const TOOL_SCROLL_STEP: f32 = TOOL_ROW_HEIGHT + TOOL_ROW_GAP;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolScrollMetrics {
    pub content_height: f32,
    pub viewport_height: f32,
    pub step: f32,
}

impl ToolScrollMetrics {
    pub fn maximum_offset(self) -> f32 {
        (self.content_height - self.viewport_height).max(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkshopScrollTarget {
    Tools,
    Portfolio,
}

#[derive(Debug, Clone, Copy)]
pub struct WorkshopScrollAvailability {
    pub has_active_world: bool,
    pub has_owned_worlds: bool,
}

pub fn tool_scroll_metrics(unlocked_tool_count: usize) -> ToolScrollMetrics {
    let row_count = unlocked_tool_count as f32;
    let content_height = if unlocked_tool_count == 0 {
        0.0
    } else {
        row_count * TOOL_ROW_HEIGHT + (row_count - 1.0) * TOOL_ROW_GAP
    };
    ToolScrollMetrics {
        content_height,
        viewport_height: TOOL_LIST_VIEWPORT.h,
        step: TOOL_SCROLL_STEP,
    }
}

pub fn normalize_tool_scroll(scroll: f32, metrics: ToolScrollMetrics) -> f32 {
    scroll.clamp(0.0, metrics.maximum_offset())
}

pub fn step_tool_scroll(scroll: f32, delta: i32, metrics: ToolScrollMetrics) -> f32 {
    let normalized = normalize_tool_scroll(scroll, metrics);
    (normalized + delta as f32 * metrics.step).clamp(0.0, metrics.maximum_offset())
}

pub fn workshop_wheel_target(
    mode: GameplayMode,
    mouse: Vec2,
    availability: WorkshopScrollAvailability,
) -> Option<WorkshopScrollTarget> {
    if mode != GameplayMode::Workshop {
        return None;
    }
    if availability.has_active_world && TOOL_LIST_VIEWPORT.contains_point(mouse) {
        return Some(WorkshopScrollTarget::Tools);
    }
    if availability.has_owned_worlds && PORTFOLIO_VIEWPORT.contains_point(mouse) {
        return Some(WorkshopScrollTarget::Portfolio);
    }
    None
}

pub fn tool_row_contains_pointer(index: usize, scroll: f32, mouse: Vec2) -> bool {
    tool_row(index, scroll)
        .intersect(TOOL_LIST_VIEWPORT)
        .is_some_and(|visible| visible.contains_point(mouse))
}

pub fn portfolio_row_contains_pointer(index: usize, mouse: Vec2) -> bool {
    portfolio_row(index)
        .intersect(PORTFOLIO_VIEWPORT)
        .is_some_and(|visible| {
            mouse.x >= visible.x
                && mouse.x < visible.x + visible.w
                && mouse.y >= visible.y
                && mouse.y < visible.y + visible.h
        })
}

pub(super) fn tool_row(index: usize, scroll: f32) -> Rect {
    Rect::new(
        TOOL_LIST_VIEWPORT.x,
        TOOL_LIST_VIEWPORT.y + index as f32 * TOOL_SCROLL_STEP - scroll,
        TOOL_LIST_VIEWPORT.w,
        TOOL_ROW_HEIGHT,
    )
}

pub(super) fn portfolio_row(index: usize) -> Rect {
    Rect::new(
        PORTFOLIO_VIEWPORT.x,
        PORTFOLIO_VIEWPORT.y + index as f32 * 32.0,
        PORTFOLIO_VIEWPORT.w,
        32.0,
    )
}

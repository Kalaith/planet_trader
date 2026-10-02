//! UI input policy regressions.

use macroquad::prelude::Vec2;
use planet_trader::ui::wheel_scroll_delta;
use planet_trader::ui::{
    portfolio_row_contains_pointer, step_tool_scroll, tool_row_contains_pointer,
    tool_scroll_metrics, workshop_wheel_target, GameplayMode, WorkshopScrollAvailability,
    WorkshopScrollTarget,
};

#[test]
fn wheel_scroll_direction_matches_panel_buttons() {
    assert_eq!(wheel_scroll_delta(1.0), Some(-1));
    assert_eq!(wheel_scroll_delta(-1.0), Some(1));
    assert_eq!(wheel_scroll_delta(0.0), None);
}

#[test]
fn workshop_wheel_input_is_limited_to_visible_active_lists() {
    let availability = WorkshopScrollAvailability {
        has_active_world: true,
        has_owned_worlds: true,
    };
    assert_eq!(
        workshop_wheel_target(
            GameplayMode::Workshop,
            Vec2::new(120.0, 300.0),
            availability
        ),
        Some(WorkshopScrollTarget::Tools)
    );
    assert_eq!(
        workshop_wheel_target(
            GameplayMode::Workshop,
            Vec2::new(420.0, 620.0),
            availability
        ),
        Some(WorkshopScrollTarget::Portfolio)
    );
    for outside in [Vec2::new(120.0, 220.0), Vec2::new(120.0, 660.0)] {
        assert_eq!(
            workshop_wheel_target(GameplayMode::Workshop, outside, availability),
            None
        );
    }
    assert_eq!(
        workshop_wheel_target(GameplayMode::Market, Vec2::new(120.0, 300.0), availability),
        None
    );
    let unselected = WorkshopScrollAvailability {
        has_active_world: false,
        has_owned_worlds: true,
    };
    assert_eq!(
        workshop_wheel_target(GameplayMode::Workshop, Vec2::new(120.0, 300.0), unselected),
        None
    );
    let empty = WorkshopScrollAvailability {
        has_active_world: false,
        has_owned_worlds: false,
    };
    assert_eq!(
        workshop_wheel_target(GameplayMode::Workshop, Vec2::new(120.0, 300.0), empty),
        None
    );
    assert_eq!(
        workshop_wheel_target(GameplayMode::Workshop, Vec2::new(420.0, 620.0), empty),
        None
    );
}

#[test]
fn tool_rows_only_receive_input_inside_the_clipped_visible_fragment() {
    assert!(tool_row_contains_pointer(0, 0.0, Vec2::new(100.0, 250.0)));
    assert!(!tool_row_contains_pointer(0, 0.0, Vec2::new(100.0, 220.0)));
    assert!(!tool_row_contains_pointer(0, 0.0, Vec2::new(100.0, 660.0)));
    assert!(!tool_row_contains_pointer(0, 49.0, Vec2::new(100.0, 235.0)));
    assert!(tool_row_contains_pointer(1, 49.0, Vec2::new(100.0, 235.0)));
    assert!(!tool_row_contains_pointer(0, 20.0, Vec2::new(100.0, 220.0)));
    assert!(tool_row_contains_pointer(0, 20.0, Vec2::new(100.0, 244.0)));
}

#[test]
fn tool_scroll_steps_normalize_stale_offsets_and_stop_at_both_ends() {
    let metrics = tool_scroll_metrics(16);
    let maximum = metrics.maximum_offset();
    assert_eq!(step_tool_scroll(0.0, -1, metrics), 0.0);
    assert_eq!(step_tool_scroll(0.0, 1, metrics), metrics.step);
    assert_eq!(
        step_tool_scroll(10_000.0, -1, metrics),
        maximum - metrics.step
    );
    assert_eq!(step_tool_scroll(-500.0, 1, metrics), metrics.step);
    assert_eq!(step_tool_scroll(maximum, 1, metrics), maximum);
    assert_eq!(tool_scroll_metrics(0).maximum_offset(), 0.0);
}

#[test]
fn portfolio_rows_accept_only_points_inside_the_visible_viewport() {
    assert!(portfolio_row_contains_pointer(0, Vec2::new(320.0, 612.0)));
    assert!(portfolio_row_contains_pointer(2, Vec2::new(640.0, 704.0)));
    assert!(!portfolio_row_contains_pointer(0, Vec2::new(320.0, 642.0)));
    assert!(portfolio_row_contains_pointer(1, Vec2::new(320.0, 642.0)));
    assert!(!portfolio_row_contains_pointer(1, Vec2::new(320.0, 674.0)));
    assert!(portfolio_row_contains_pointer(2, Vec2::new(320.0, 674.0)));
    assert!(!portfolio_row_contains_pointer(0, Vec2::new(299.0, 620.0)));
    assert!(!portfolio_row_contains_pointer(0, Vec2::new(320.0, 609.0)));
    assert!(!portfolio_row_contains_pointer(2, Vec2::new(320.0, 706.0)));
    assert!(!portfolio_row_contains_pointer(3, Vec2::new(320.0, 705.0)));
    assert!(!portfolio_row_contains_pointer(0, Vec2::new(320.0, 590.0)));
}

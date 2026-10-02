//! Shared owned-world page policy regressions.

use planet_trader::ui::{
    portfolio_page, portfolio_page_for_world, step_portfolio_page, PortfolioPage,
};

#[test]
fn empty_single_exact_and_partial_pages_report_real_ranges() {
    assert_eq!(
        portfolio_page(0, usize::MAX),
        PortfolioPage {
            first_index: 0,
            end_index: 0,
            total: 0,
            can_previous: false,
            can_next: false,
        }
    );
    assert_eq!(
        portfolio_page(1, usize::MAX),
        PortfolioPage {
            first_index: 0,
            end_index: 1,
            total: 1,
            can_previous: false,
            can_next: false,
        }
    );
    assert_eq!(portfolio_page(6, 4).end_index, 6);
    assert!(!portfolio_page(6, 4).can_next);
    assert_eq!(portfolio_page(5, 4).first_index, 3);
    assert_eq!(portfolio_page(5, 4).end_index, 5);
    assert!(portfolio_page(5, 4).can_previous);
    assert!(!portfolio_page(5, 4).can_next);
}

#[test]
fn both_navigation_directions_step_one_page_and_stop_at_the_ends() {
    let first = portfolio_page(5, 0);
    assert_eq!(first, step_portfolio_page(5, 0, -1));
    assert_eq!(step_portfolio_page(5, 0, 1).first_index, 3);
    let last = step_portfolio_page(5, 3, 1);
    assert_eq!(last.first_index, 3);
    assert!(last.can_previous);
    assert!(!last.can_next);
    assert_eq!(step_portfolio_page(5, 3, -1).first_index, 0);
    assert_eq!(step_portfolio_page(5, 3, i32::MAX).first_index, 3);
    assert_eq!(step_portfolio_page(5, 3, i32::MIN).first_index, 0);
}

#[test]
fn stale_and_non_aligned_offsets_normalize_before_stepping() {
    assert_eq!(portfolio_page(8, 5).first_index, 3);
    assert_eq!(step_portfolio_page(8, 5, 1).first_index, 6);
    assert_eq!(step_portfolio_page(8, 5, -1).first_index, 0);
    assert_eq!(portfolio_page(5, usize::MAX).first_index, 3);
    assert_eq!(step_portfolio_page(5, usize::MAX, -1).first_index, 0);
    assert_eq!(step_portfolio_page(5, usize::MAX, 1).first_index, 3);
    assert_eq!(step_portfolio_page(0, usize::MAX, 1).first_index, 0);
}

#[test]
fn selection_reconciliation_reveals_a_world_without_restricting_manual_browsing() {
    assert_eq!(portfolio_page_for_world(5, Some(4)).first_index, 3);
    assert_eq!(portfolio_page_for_world(5, Some(1)).first_index, 0);
    assert_eq!(portfolio_page_for_world(5, None).first_index, 0);
    assert_eq!(portfolio_page_for_world(5, Some(usize::MAX)).first_index, 0);
    let manually_browsed = step_portfolio_page(5, 0, 1);
    assert_eq!(manually_browsed.first_index, 3);
    assert_ne!(
        manually_browsed.first_index,
        portfolio_page_for_world(5, Some(0)).first_index
    );
}

#[test]
fn removal_reconciliation_clamps_an_empty_last_page_to_the_previous_page() {
    assert_eq!(portfolio_page(4, 3).first_index, 3);
    assert_eq!(portfolio_page(3, 3).first_index, 0);
    assert_eq!(portfolio_page(5, 3).first_index, 3);
    assert_eq!(portfolio_page(4, 3).end_index, 4);
}

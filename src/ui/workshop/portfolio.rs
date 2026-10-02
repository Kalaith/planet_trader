//! Fixed-size owned-world paging shared by the Workshop view and transitions.

use std::cmp::Ordering;

pub const PORTFOLIO_PAGE_SIZE: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortfolioPage {
    pub first_index: usize,
    pub end_index: usize,
    pub total: usize,
    pub can_previous: bool,
    pub can_next: bool,
}

pub fn portfolio_page(total: usize, requested_first: usize) -> PortfolioPage {
    let last_page_first = total
        .saturating_sub(1)
        .checked_div(PORTFOLIO_PAGE_SIZE)
        .unwrap_or(0)
        .saturating_mul(PORTFOLIO_PAGE_SIZE);
    let first_index = if total == 0 {
        0
    } else {
        (requested_first / PORTFOLIO_PAGE_SIZE)
            .saturating_mul(PORTFOLIO_PAGE_SIZE)
            .min(last_page_first)
    };
    let end_index = first_index.saturating_add(PORTFOLIO_PAGE_SIZE).min(total);
    PortfolioPage {
        first_index,
        end_index,
        total,
        can_previous: first_index > 0,
        can_next: end_index < total,
    }
}

pub fn step_portfolio_page(total: usize, requested_first: usize, delta: i32) -> PortfolioPage {
    let current = portfolio_page(total, requested_first);
    let next_first = match delta.cmp(&0) {
        Ordering::Less => current.first_index.saturating_sub(PORTFOLIO_PAGE_SIZE),
        Ordering::Equal => current.first_index,
        Ordering::Greater => current.first_index.saturating_add(PORTFOLIO_PAGE_SIZE),
    };
    portfolio_page(total, next_first)
}

pub fn portfolio_page_for_world(total: usize, world_index: Option<usize>) -> PortfolioPage {
    match world_index.filter(|index| *index < total) {
        Some(index) => portfolio_page(total, index),
        None => portfolio_page(total, 0),
    }
}

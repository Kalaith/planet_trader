//! Stable scene presets for deterministic capture and integration tests.

use crate::state::TutorialStep;
use crate::ui::AppScreen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Minimal deterministic initial state for one named capture scene.
pub struct CaptureSceneSeed {
    pub reset_session: bool,
    pub game_started: bool,
    pub research_points: i64,
    pub first_research_complete: bool,
    pub research_open: bool,
    pub planet_demo: bool,
    pub reset_open: bool,
    pub screen: AppScreen,
    pub settings_open: bool,
    pub tutorial_step: TutorialStep,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaptureSceneRequest<'a> {
    pub scene: &'a str,
    pub seed: CaptureSceneSeed,
    pub text_scale: f32,
}

impl<'a> CaptureSceneRequest<'a> {
    pub fn for_scene(scene: &'a str) -> Self {
        let large_scene = scene.strip_suffix("_large");
        let text_scale = if large_scene.is_some() { 1.15 } else { 1.0 };
        let base_scene = large_scene.unwrap_or(scene);
        Self {
            scene: base_scene,
            seed: CaptureSceneSeed::for_scene(base_scene),
            text_scale,
        }
    }
}

impl CaptureSceneSeed {
    /// Returns the existing capture preset for a scene name, including aliases.
    pub fn for_scene(scene: &str) -> Self {
        if uses_planet_demo(scene) {
            return Self::planet_demo();
        }
        match scene {
            "research" => Self::new(
                true,
                115,
                true,
                false,
                AppScreen::Gameplay,
                TutorialStep::Complete,
            ),
            "home" | "title" => Self::new(
                false,
                0,
                false,
                false,
                AppScreen::Home,
                TutorialStep::Complete,
            ),
            "tutorial" => Self::new(
                true,
                0,
                false,
                false,
                AppScreen::Gameplay,
                TutorialStep::Welcome,
            ),
            "tutorial_buy" => Self::new(
                true,
                0,
                false,
                false,
                AppScreen::Gameplay,
                TutorialStep::BuyPlanet,
            ),
            "tutorial_market" => Self::new(
                true,
                0,
                false,
                true,
                AppScreen::Gameplay,
                TutorialStep::InspectBuyer,
            ),
            "settings" => {
                let mut seed = Self::new(
                    false,
                    0,
                    false,
                    false,
                    AppScreen::Home,
                    TutorialStep::Complete,
                );
                seed.settings_open = true;
                seed
            }
            "tutorial_workshop" => Self::new(
                true,
                0,
                false,
                true,
                AppScreen::Gameplay,
                TutorialStep::UseTool,
            ),
            "reset" => {
                let mut seed = Self::new(
                    true,
                    0,
                    false,
                    false,
                    AppScreen::Gameplay,
                    TutorialStep::Complete,
                );
                seed.reset_open = true;
                seed
            }
            _ => Self::new(
                true,
                0,
                false,
                false,
                AppScreen::Gameplay,
                TutorialStep::Complete,
            ),
        }
    }

    fn planet_demo() -> Self {
        Self::new(
            true,
            0,
            false,
            true,
            AppScreen::Gameplay,
            TutorialStep::Complete,
        )
    }

    fn new(
        game_started: bool,
        research_points: i64,
        first_research_complete: bool,
        planet_demo: bool,
        screen: AppScreen,
        tutorial_step: TutorialStep,
    ) -> Self {
        Self {
            reset_session: true,
            game_started,
            research_points,
            first_research_complete,
            research_open: false,
            planet_demo,
            reset_open: false,
            screen,
            settings_open: false,
            tutorial_step,
        }
    }
}

fn uses_planet_demo(scene: &str) -> bool {
    matches!(
        scene,
        "biosphere"
            | "market"
            | "advanced"
            | "workshop_multi"
            | "workshop_poor"
            | "workshop_bounds"
            | "workshop_unselected"
            | "workshop_no_tool"
            | "salvage_confirm"
            | "salvage_poor"
            | "salvage_after"
            | "portfolio_first"
            | "portfolio_last"
            | "portfolio_unselected"
            | "portfolio_after_removal"
    )
}

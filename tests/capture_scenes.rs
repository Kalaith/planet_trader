//! Deterministic capture preset regressions.

use planet_trader::data::GameData;
use planet_trader::game::{gallery_planets, CaptureSceneRequest, CaptureSceneSeed};
use planet_trader::state::TutorialStep;
use planet_trader::ui::AppScreen;

fn home_capture_is_a_clean_front_door() {
    let seed = CaptureSceneSeed::for_scene("home");
    assert!(seed.reset_session);
    assert_eq!(seed.screen, AppScreen::Home);
    assert!(!seed.game_started);
    assert!(!seed.settings_open);
    assert_eq!(seed.tutorial_step, TutorialStep::Complete);
    assert_eq!(CaptureSceneSeed::for_scene("title"), seed);
}
fn settings_capture_opens_over_the_home_screen() {
    let seed = CaptureSceneSeed::for_scene("settings");
    assert_eq!(seed.screen, AppScreen::Home);
    assert!(seed.settings_open);
    assert!(!seed.game_started);
}
fn reset_capture_scene_opens_confirmation() {
    let seed = CaptureSceneSeed::for_scene("reset");
    assert!(seed.reset_open);
    assert_eq!(seed.screen, AppScreen::Gameplay);
    assert_eq!(seed.tutorial_step, TutorialStep::Complete);
}
fn ordinary_capture_scene_is_seeded_gameplay() {
    let seed = CaptureSceneSeed::for_scene("gameplay");
    assert!(seed.reset_session);
    assert!(seed.game_started);
    assert_eq!(seed.screen, AppScreen::Gameplay);
    assert_eq!(seed.tutorial_step, TutorialStep::Complete);
    assert_eq!(CaptureSceneSeed::for_scene("unknown"), seed);
}

#[test]
fn tutorial_capture_opens_the_guided_orientation() {
    let seed = CaptureSceneSeed::for_scene("tutorial");
    assert_eq!(seed.screen, AppScreen::Gameplay);
    assert!(seed.game_started);
    assert_eq!(seed.tutorial_step, TutorialStep::Welcome);
    assert_eq!(
        CaptureSceneSeed::for_scene("tutorial_buy").tutorial_step,
        TutorialStep::BuyPlanet
    );
    let market = CaptureSceneSeed::for_scene("tutorial_market");
    assert_eq!(market.tutorial_step, TutorialStep::InspectBuyer);
    assert!(market.planet_demo);
}
#[test]
fn research_seed_shows_mixed_progression_states() {
    let seed = CaptureSceneSeed::for_scene("research");
    assert_eq!(seed.screen, AppScreen::Gameplay);
    assert!(seed.game_started);
    assert_eq!(seed.research_points, 115);
    assert!(seed.first_research_complete);
    assert!(!seed.research_open);
    assert_eq!(seed.tutorial_step, TutorialStep::Complete);
}
#[test]
fn biosphere_capture_scene_seeds_an_active_planet() {
    let seed = CaptureSceneSeed::for_scene("biosphere");
    assert!(seed.planet_demo);
    assert_eq!(seed.screen, AppScreen::Gameplay);
    assert_eq!(seed.tutorial_step, TutorialStep::Complete);
}
#[test]
fn planet_gallery_capture_has_a_complete_visual_spectrum() {
    let seed = CaptureSceneSeed::for_scene("planet_gallery");
    assert_eq!(seed.screen, AppScreen::Gameplay);
    assert!(seed.game_started);
    assert_eq!(seed.tutorial_step, TutorialStep::Complete);

    let data = GameData::load().expect("embedded game data should load");
    let planets = gallery_planets(&data);
    assert_eq!(planets.len(), 6);
    assert_eq!(planets[0].name, "Cinder Bloom");
    assert_eq!(planets[3].name, "Verdant Relay");
    assert_eq!(planets[5].name, "Twilight Mosaic");
}

#[test]
fn entry_and_overlay_capture_presets_remain_stable() {
    home_capture_is_a_clean_front_door();
    settings_capture_opens_over_the_home_screen();
    reset_capture_scene_opens_confirmation();
    ordinary_capture_scene_is_seeded_gameplay();
}

#[test]
fn standard_and_large_names_share_scene_presets() {
    for scene in [
        "acquisition",
        "biosphere",
        "market",
        "research",
        "company",
        "gameplay",
        "settings",
    ] {
        let standard = CaptureSceneRequest::for_scene(scene);
        let large_name = format!("{scene}_large");
        let large = CaptureSceneRequest::for_scene(&large_name);
        assert_eq!(standard.scene, scene);
        assert_eq!(large.scene, scene);
        assert_eq!(standard.seed, large.seed);
        assert_eq!(standard.text_scale, 1.0);
        assert_eq!(large.text_scale, 1.15);
    }
}

#[test]
fn workshop_capture_presets_cover_preview_states_at_both_sizes() {
    for scene in [
        "salvage_confirm",
        "salvage_poor",
        "salvage_after",
        "workshop_multi",
        "workshop_poor",
        "workshop_bounds",
        "workshop_unselected",
        "workshop_no_tool",
        "tutorial_workshop",
        "portfolio_first",
        "portfolio_last",
        "portfolio_unselected",
        "portfolio_after_removal",
    ] {
        let standard = CaptureSceneRequest::for_scene(scene);
        let large_name = format!("{scene}_large");
        let large = CaptureSceneRequest::for_scene(&large_name);
        assert_eq!(standard.scene, scene);
        assert_eq!(large.scene, scene);
        assert_eq!(standard.seed, large.seed);
        assert!(standard.seed.planet_demo);
        assert_eq!(standard.text_scale, 1.0);
        assert_eq!(large.text_scale, 1.15);
    }
    assert_eq!(
        CaptureSceneSeed::for_scene("tutorial_workshop").tutorial_step,
        TutorialStep::UseTool
    );
    for scene in ["salvage_confirm", "salvage_poor", "salvage_after"] {
        assert!(CaptureSceneRequest::for_scene(scene).seed.planet_demo);
    }
}

#[test]
fn aliases_and_unknown_capture_names_keep_fallbacks_at_both_sizes() {
    for (name, base) in [("title", "title"), ("unexpected", "unexpected")] {
        let standard = CaptureSceneRequest::for_scene(name);
        let large_name = format!("{name}_large");
        let large = CaptureSceneRequest::for_scene(&large_name);
        assert_eq!(standard.scene, base);
        assert_eq!(large.scene, base);
        assert_eq!(standard.seed, CaptureSceneSeed::for_scene(base));
        assert_eq!(large.seed, standard.seed);
        assert_eq!(standard.text_scale, 1.0);
        assert_eq!(large.text_scale, 1.15);
    }
}

//! Planet Trader: a touch-friendly Rust port of the legacy Terraforming Co. game.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, PauseAction};
use macroquad_toolkit::settings::SettingsFeatures;

use planet_trader::game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("PLANET_TRADER", "Planet Trader", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    menu::install(
        "planet_trader",
        SettingsFeatures {
            fullscreen: true,
            text_scale: true,
            effects: true,
            show_fps: true,
            ..Default::default()
        },
    );
    if capture::capture_requested("PLANET_TRADER") {
        set_fullscreen(false);
    }
    menu::set_menu_actions(&[PauseAction {
        id: "options",
        label: "Company Options",
    }]);
    menu::set_pause_actions(&[PauseAction {
        id: "save",
        label: "Save Company",
    }]);
    let mut game = Game::new().await;

    // Screenshot harness: when PLANET_TRADER_CAPTURE_PATH is set, render
    // deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("PLANET_TRADER") {
        for config in configs {
            game = Game::new().await;
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| frame(&mut game, dt)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game, get_frame_time().min(0.1));
        analytics.update(game.analytics_playing() && !menu::is_open());
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game, dt: f32) {
    menu::set_in_game(game.in_gameplay());
    if menu::begin_frame() {
        game.update(dt);
        game.draw();
        menu::end_frame();
    }
    while let Some(event) = menu::take_event() {
        game.handle_menu(event);
    }
}

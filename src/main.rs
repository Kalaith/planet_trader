//! Planet Trader: a touch-friendly Rust port of the legacy Terraforming Co. game.

use macroquad::prelude::*;
use macroquad_toolkit::capture;

use planet_trader::{game::Game, ui};

fn window_conf() -> Conf {
    capture::capture_window_conf(
        "PLANET_TRADER",
        "Planet Trader",
        ui::LOGICAL_WIDTH as i32,
        ui::LOGICAL_HEIGHT as i32,
    )
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    // Screenshot harness: when PLANET_TRADER_CAPTURE_PATH is set, render
    // deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("PLANET_TRADER") {
        for config in configs {
            game = Game::new().await;
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                game.update(dt);
                game.draw();
            })
            .await;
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
        let dt = get_frame_time().min(0.1);
        game.update(dt);
        game.draw();
        analytics.update(game.analytics_playing());
        next_frame().await;
    }
}

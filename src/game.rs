//! High-level game loop, persistence, and intent handling.

use crate::artwork::Artwork;
use crate::data::GameData;
use crate::state::{migrate_save_value, GameSession, SaveData, ToolIntensity, TutorialStep};
use crate::ui::{self, AppScreen, GameplayMode, UiAction, UiContext};
use macroquad::prelude::*;
use macroquad_toolkit::events::EventBus;
use macroquad_toolkit::notifications::{
    NotificationAnchor, NotificationManager, NotificationRenderConfig,
};
use macroquad_toolkit::persistence::{
    delete_slot, load_from_slot_with_migration, save_to_slot_with_version, slot_exists,
};
use macroquad_toolkit::prelude::{begin_virtual_ui_frame, dark, end_virtual_ui_frame};
use macroquad_toolkit::settings::GameSettings;
use macroquad_toolkit::ui::set_ui_text_scale;

mod actions;
mod capture;
#[path = "game/capture_scene.rs"]
mod capture_scene;
mod salvage;
pub use capture::gallery_planets;
pub use capture_scene::{CaptureSceneRequest, CaptureSceneSeed};
pub use salvage::SalvageConfirmation;

/// Reports when an active, tutorial-complete market reaches its refresh interval.
pub fn market_refresh_due(
    game_started: bool,
    tutorial_complete: bool,
    elapsed: f32,
    refresh_seconds: f32,
) -> bool {
    game_started && tutorial_complete && refresh_seconds > 0.0 && elapsed >= refresh_seconds
}

pub struct Game {
    artwork: Artwork,
    data: GameData,
    session: GameSession,
    notifications: NotificationManager,
    events: EventBus<UiAction>,
    save_exists: bool,
    tool_scroll: f32,
    inventory_scroll: usize,
    selected_offer: Option<String>,
    expanded_tool: Option<String>,
    tool_intensity: ToolIntensity,
    expanded_buyer: Option<u64>,
    history_open: bool,
    research_open: bool,
    research_branch: String,
    reset_open: bool,
    salvage_confirmation: SalvageConfirmation,
    market_elapsed: f32,
    screen: AppScreen,
    settings_open: bool,
    new_game_confirm: bool,
    settings: GameSettings,
    mode: GameplayMode,
    planet_gallery: bool,
}

impl Game {
    pub fn analytics_playing(&self) -> bool {
        self.screen == AppScreen::Gameplay && !self.settings_open
    }

    pub async fn new() -> Self {
        let data = GameData::load().unwrap_or_else(|error| {
            panic!("Planet Trader embedded data failed to load: {}", error);
        });

        let mut settings = GameSettings::load(&data.config.game_name);
        settings.sanitize();
        set_ui_text_scale(settings.ui_text_scale);
        ui::prepare_default_ui_font_atlas(settings.ui_text_scale).unwrap_or_else(|error| {
            panic!("Planet Trader UI font preparation failed: {error}");
        });
        if settings.fullscreen && !macroquad_toolkit::capture::capture_requested("PLANET_TRADER") {
            set_fullscreen(true);
        }
        let mut game = Self {
            artwork: Artwork::load(),
            session: GameSession::new(&data),
            data,
            notifications: NotificationManager::new(),
            events: EventBus::new(),
            save_exists: false,
            tool_scroll: 0.0,
            inventory_scroll: 0,
            selected_offer: None,
            expanded_tool: None,
            tool_intensity: ToolIntensity::Standard,
            expanded_buyer: None,
            history_open: false,
            research_open: false,
            research_branch: "frontier".to_owned(),
            reset_open: false,
            salvage_confirmation: SalvageConfirmation::default(),
            market_elapsed: 0.0,
            screen: AppScreen::Home,
            settings_open: false,
            new_game_confirm: false,
            settings,
            mode: GameplayMode::Acquire,
            planet_gallery: false,
        };
        game.refresh_save_state();
        game.load_existing_save();
        game
    }

    pub fn update(&mut self, dt: f32) {
        self.notifications.update(dt);
        let mut actions: Vec<UiAction> = self.events.drain().collect();
        let salvage_modal_or_opening = self.salvage_confirmation.is_open()
            || actions
                .iter()
                .any(|action| matches!(action, UiAction::ScrapPlanet));

        if !salvage_modal_or_opening {
            if self.screen == AppScreen::Gameplay
                && self.session.game_started
                && self.session.tutorial_step.is_complete()
            {
                self.market_elapsed += dt.max(0.0);
                if market_refresh_due(
                    self.session.game_started,
                    self.session.tutorial_step.is_complete(),
                    self.market_elapsed,
                    self.data.config.buyer_refresh_seconds,
                ) {
                    self.market_elapsed = 0.0;
                    self.session.refresh_buyers(&self.data);
                    self.expanded_buyer = None;
                    self.autosave();
                    self.notifications.info("The alien market has refreshed");
                }
            } else {
                self.market_elapsed = 0.0;
            }
        }

        if !salvage_modal_or_opening && self.screen == AppScreen::Gameplay {
            if is_key_pressed(KeyCode::S) {
                actions.push(UiAction::Save);
            }
            if is_key_pressed(KeyCode::L) {
                actions.push(UiAction::Load);
            }
        }

        actions = self.salvage_confirmation.filter_action_batch(actions);
        for action in actions {
            self.apply_action(action);
        }
    }

    pub fn draw(&mut self) {
        clear_background(dark::BACKGROUND);
        let virtual_ui = begin_virtual_ui_frame(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
        let ctx = UiContext {
            artwork: &self.artwork,
            data: &self.data,
            session: &self.session,
            save_exists: self.save_exists,
            tool_scroll: self.tool_scroll,
            inventory_scroll: self.inventory_scroll,
            selected_offer: self.selected_offer.as_deref(),
            expanded_tool: self.expanded_tool.as_deref(),
            tool_intensity: self.tool_intensity,
            expanded_buyer: self.expanded_buyer,
            history_open: self.history_open,
            research_open: self.research_open,
            research_branch: &self.research_branch,
            reset_open: self.reset_open,
            salvage_quote: self.salvage_confirmation.quote(),
            screen: self.screen,
            settings_open: self.settings_open,
            new_game_confirm: self.new_game_confirm,
            settings: &self.settings,
            mode: self.mode,
            planet_gallery: self.planet_gallery,
            ui: &virtual_ui,
        };

        let actions = ui::draw_game_ui(ctx);
        end_virtual_ui_frame();
        for action in actions {
            self.events.push(action);
        }

        self.notifications.draw_with_config_and_offset(
            &NotificationRenderConfig {
                anchor: NotificationAnchor::TopRight,
                ..Default::default()
            },
            vec2(-490.0, 0.0),
        );
        if self.settings.show_fps {
            let fps_label = format!("{} FPS", get_fps());
            let fps_width = measure_text(&fps_label, None, 18, 1.0).width;
            draw_text(
                &fps_label,
                (screen_width() - fps_width) * 0.5,
                screen_height() - 16.0,
                18.0,
                Color::new(0.55, 0.88, 0.96, 0.9),
            );
        }
    }

    fn save_game(&mut self) {
        match self.write_save() {
            Ok(()) => {
                self.notifications.success("Progress saved");
                self.refresh_save_state();
            }
            Err(error) => self.notifications.danger(format!("Save failed: {}", error)),
        }
    }

    fn autosave(&mut self) {
        if let Err(error) = self.write_save() {
            self.notifications
                .warning(format!("Autosave unavailable: {}", error));
        }
        self.refresh_save_state();
    }

    fn write_save(&self) -> Result<(), String> {
        let save = self.session.to_save(&self.data.config.version);
        save_to_slot_with_version(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &save,
            &self.data.config.version,
        )
    }

    fn load_game(&mut self) {
        match self.read_save() {
            Ok(save) => {
                self.session = GameSession::from_save(save, &self.data);
                self.reset_view();
                self.notifications.success("Loaded saved progress");
                self.refresh_save_state();
            }
            Err(error) => self
                .notifications
                .warning(format!("Load failed: {}", error)),
        }
    }

    fn load_existing_save(&mut self) {
        if let Ok(save) = self.read_save() {
            self.session = GameSession::from_save(save, &self.data);
            self.reveal_active_portfolio_world();
        }
    }

    fn read_save(&self) -> Result<SaveData, String> {
        let config = self.data.config.clone();
        load_from_slot_with_migration(
            &config.game_name,
            &config.save_slot,
            &config.version,
            |version, value| migrate_save_value(version, value, &config),
        )
    }

    fn delete_save(&mut self) {
        match delete_slot(&self.data.config.game_name, &self.data.config.save_slot) {
            Ok(()) => {
                self.session = GameSession::new(&self.data);
                self.reset_view();
                self.screen = AppScreen::Home;
                self.notifications.info("Saved progress deleted");
                self.refresh_save_state();
            }
            Err(error) => self
                .notifications
                .danger(format!("Delete failed: {}", error)),
        }
    }

    fn refresh_save_state(&mut self) {
        self.save_exists = slot_exists(&self.data.config.game_name, &self.data.config.save_slot);
    }

    fn reset_view(&mut self) {
        self.tool_scroll = 0.0;
        self.inventory_scroll = 0;
        self.selected_offer = None;
        self.expanded_tool = None;
        self.tool_intensity = ToolIntensity::Standard;
        self.expanded_buyer = None;
        self.history_open = false;
        self.research_open = false;
        self.research_branch = "frontier".to_owned();
        self.reset_open = false;
        self.salvage_confirmation.clear();
        self.settings_open = false;
        self.new_game_confirm = false;
        self.market_elapsed = 0.0;
        self.reveal_active_portfolio_world();
    }

    fn active_portfolio_world_index(&self) -> Option<usize> {
        self.session.current_planet_id.as_ref().and_then(|id| {
            self.session
                .planets
                .iter()
                .position(|planet| planet.id == *id)
        })
    }

    fn reveal_portfolio_world(&mut self, world_index: Option<usize>) {
        self.inventory_scroll =
            ui::portfolio_page_for_world(self.session.planets.len(), world_index).first_index;
    }

    fn reveal_active_portfolio_world(&mut self) {
        self.reveal_portfolio_world(self.active_portfolio_world_index());
    }

    fn normalize_portfolio_view(&mut self) {
        self.inventory_scroll =
            ui::portfolio_page(self.session.planets.len(), self.inventory_scroll).first_index;
    }

    fn start_new_company(&mut self) {
        self.session = GameSession::new(&self.data);
        self.session.game_started = true;
        self.screen = AppScreen::Gameplay;
        self.mode = GameplayMode::Acquire;
        self.reset_view();
        self.notifications.info("Company charter approved");
        self.autosave();
    }

    fn persist_settings(&mut self) {
        self.settings.sanitize();
        set_ui_text_scale(self.settings.ui_text_scale);
        if let Err(error) = self.settings.save(&self.data.config.game_name) {
            self.notifications
                .warning(format!("Settings unavailable: {}", error));
        }
    }

    fn complete_orientation_if_ready(&mut self) {
        if self.session.tutorial_step == TutorialStep::OpenResearch {
            self.session.tutorial_step = TutorialStep::Complete;
            self.notifications
                .success("Orientation complete. Your company is ready.");
            self.autosave();
        }
    }
}

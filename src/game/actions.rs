//! Dispatches player intents and coordinates their ordered state effects.

use super::*;
use crate::state::{tool_intensity_is_available, tool_is_locked};

impl Game {
    pub(super) fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::NewGame => self.handle_new_game(),
            UiAction::ConfirmNewGame => self.start_new_company(),
            UiAction::CancelNewGame => self.new_game_confirm = false,
            UiAction::ContinueGame => self.handle_continue_game(),
            UiAction::ReturnHome => self.handle_return_home(),
            UiAction::BeginTutorial => self.begin_tutorial(),
            UiAction::CloseSettings => {
                self.settings_open = false;
                macroquad_toolkit::menu::return_to_settings();
            }
            UiAction::OpenSharedSettings => macroquad_toolkit::menu::open_settings(),
            UiAction::OpenMenu => macroquad_toolkit::menu::open(),
            UiAction::ExitGame => macroquad_toolkit::menu::quit_game(),
            UiAction::RestartTutorial => self.restart_tutorial(),
            UiAction::SetMode(mode) => self.set_mode(mode),
            UiAction::OpenPurchase => self.open_purchase(),
            UiAction::ClosePurchase => self.close_purchase(),
            UiAction::SelectOffer(id) => self.selected_offer = Some(id),
            UiAction::PurchasePlanet(id) => self.purchase_planet(id),
            UiAction::SelectPlanet(id) => self.select_planet(id),
            UiAction::ToggleTool(id) => {
                self.expanded_tool = if self.expanded_tool.as_deref() == Some(id.as_str()) {
                    None
                } else {
                    Some(id)
                };
            }
            UiAction::ApplyTool(id) => self.apply_tool(id),
            UiAction::SetToolIntensity(intensity) => self.set_tool_intensity(intensity),
            UiAction::ToggleBuyer(id) => {
                self.expanded_buyer = if self.expanded_buyer == Some(id) {
                    None
                } else {
                    Some(id)
                };
            }
            UiAction::SellPlanet(id) => self.sell_planet(id),
            UiAction::ScrapPlanet => self.open_salvage_confirmation(),
            UiAction::ConfirmSalvage => self.confirm_salvage(),
            UiAction::CancelSalvage => self.cancel_salvage(),
            UiAction::ToggleHistory => self.history_open = !self.history_open,
            UiAction::CloseResearch => self.research_open = false,
            UiAction::OpenResetConfirm => self.open_reset_confirmation(),
            UiAction::CancelReset => self.reset_open = false,
            UiAction::CompleteResearch(name) => self.complete_research(name),
            UiAction::SetResearchBranch(branch) => self.research_branch = branch,
            UiAction::ScrollTools(delta) => {
                let unlocked_count = self
                    .data
                    .terraforming_tools
                    .iter()
                    .filter(|tool| !tool_is_locked(tool, &self.session.completed_research))
                    .count();
                self.tool_scroll = crate::ui::step_tool_scroll(
                    self.tool_scroll,
                    delta,
                    crate::ui::tool_scroll_metrics(unlocked_count),
                );
            }
            UiAction::ScrollInventory(delta) => {
                self.inventory_scroll = crate::ui::step_portfolio_page(
                    self.session.planets.len(),
                    self.inventory_scroll,
                    delta,
                )
                .first_index;
            }
            UiAction::Save => self.save_game(),
            UiAction::Load => self.load_game(),
            UiAction::DeleteSave => self.delete_save(),
        }
    }

    fn handle_new_game(&mut self) {
        if self.save_exists {
            self.new_game_confirm = true;
        } else {
            self.start_new_company();
        }
    }

    fn handle_continue_game(&mut self) {
        if self.save_exists {
            self.screen = AppScreen::Gameplay;
            self.reset_view();
        }
    }

    fn handle_return_home(&mut self) {
        self.screen = AppScreen::Home;
        self.reset_view();
    }

    fn begin_tutorial(&mut self) {
        self.session.tutorial_step = TutorialStep::BuyPlanet;
        self.autosave();
    }

    /// The dialog Escape closes, if one is open; otherwise Escape is left
    /// to open the shared menu.
    pub(super) fn escape_action(&self) -> Option<UiAction> {
        if self.settings_open {
            Some(UiAction::CloseSettings)
        } else if self.new_game_confirm {
            Some(UiAction::CancelNewGame)
        } else if self.reset_open {
            Some(UiAction::CancelReset)
        } else if self.salvage_confirmation.is_open() {
            Some(UiAction::CancelSalvage)
        } else if self.research_open {
            Some(UiAction::CloseResearch)
        } else if self.history_open {
            Some(UiAction::ToggleHistory)
        } else if self.session.planet_modal_open {
            Some(UiAction::ClosePurchase)
        } else {
            None
        }
    }

    /// React to the shared Escape menu.
    pub fn handle_menu(&mut self, event: macroquad_toolkit::menu::MenuEvent) {
        use macroquad_toolkit::menu::MenuEvent;
        match event {
            MenuEvent::SettingsApplied(settings) => {
                ui::prepare_default_ui_font_atlas(settings.ui_text_scale).unwrap_or_else(|error| {
                    panic!("Planet Trader UI font preparation failed: {error}");
                });
                self.settings = settings;
            }
            MenuEvent::ExitToMenu => {
                if self.session.game_started {
                    self.autosave();
                }
                self.handle_return_home();
            }
            MenuEvent::Action("options") => self.settings_open = true,
            MenuEvent::Action("save") => self.save_game(),
            MenuEvent::Action(_) => {}
        }
    }

    fn restart_tutorial(&mut self) {
        macroquad_toolkit::menu::close();
        self.session.tutorial_step = TutorialStep::Welcome;
        self.screen = AppScreen::Gameplay;
        self.mode = GameplayMode::Acquire;
        self.settings_open = false;
        self.reset_view();
        self.autosave();
    }

    fn set_mode(&mut self, mode: GameplayMode) {
        let entering_workshop = mode == GameplayMode::Workshop && self.mode != mode;
        if mode == GameplayMode::Workshop
            && self.session.tutorial_step == TutorialStep::InspectBuyer
            && self.expanded_buyer.is_some()
        {
            self.session.tutorial_step = TutorialStep::UseTool;
            self.autosave();
        }
        self.mode = mode;
        if entering_workshop {
            self.reveal_active_portfolio_world();
        }
        self.expanded_tool = None;
        if mode != GameplayMode::Workshop {
            self.expanded_buyer = None;
        }
        if mode == GameplayMode::Research {
            self.complete_orientation_if_ready();
        }
    }

    fn open_purchase(&mut self) {
        match self.session.open_purchase_modal(&self.data) {
            Ok(()) => {
                self.selected_offer = self
                    .session
                    .planet_options
                    .first()
                    .map(|planet| planet.id.clone());
                if self.session.tutorial_step == TutorialStep::BuyPlanet {
                    self.session.tutorial_step = TutorialStep::ChooseOffer;
                    self.autosave();
                }
            }
            Err(message) => self.notifications.danger(message),
        }
    }

    fn close_purchase(&mut self) {
        self.session.close_purchase_modal();
        self.selected_offer = None;
    }

    fn purchase_planet(&mut self, id: String) {
        match self.session.purchase_planet(&id) {
            Ok(message) => {
                if self.session.tutorial_step == TutorialStep::ChooseOffer {
                    self.session.tutorial_step = TutorialStep::SelectPlanet;
                }
                self.mode = GameplayMode::Workshop;
                let reveal_index = self
                    .active_portfolio_world_index()
                    .or_else(|| self.session.planets.len().checked_sub(1));
                self.reveal_portfolio_world(reveal_index);
                self.notifications.success(message);
                self.autosave();
            }
            Err(message) => self.notifications.warning(message),
        }
    }

    fn select_planet(&mut self, id: String) {
        match self.session.select_planet(&id) {
            Ok(message) => {
                let selected_index = self
                    .session
                    .planets
                    .iter()
                    .position(|planet| planet.id == id);
                self.reveal_portfolio_world(selected_index);
                if self.session.tutorial_step == TutorialStep::SelectPlanet {
                    self.session.tutorial_step = TutorialStep::InspectBuyer;
                    self.mode = GameplayMode::Market;
                }
                self.notifications.info(message);
                self.autosave();
            }
            Err(message) => self.notifications.warning(message),
        }
    }

    fn apply_tool(&mut self, id: String) {
        let tool = self
            .data
            .terraforming_tools
            .iter()
            .find(|tool| tool.id == id)
            .cloned();
        if let Some(tool) = tool {
            match self.session.apply_tool_with_intensity(
                &tool,
                self.tool_intensity,
                &self.data.engineering_rules,
            ) {
                Ok(message) => {
                    if self.session.tutorial_step == TutorialStep::UseTool {
                        self.session.tutorial_step = TutorialStep::SellOrSalvage;
                        self.mode = GameplayMode::Market;
                    }
                    self.notifications.success(message);
                    self.autosave();
                }
                Err(message) => self.notifications.warning(message),
            }
        }
    }

    fn set_tool_intensity(&mut self, intensity: ToolIntensity) {
        if tool_intensity_is_available(
            intensity,
            &self.session.completed_research,
            &self.data.engineering_rules,
        ) {
            self.tool_intensity = intensity;
        } else {
            self.notifications
                .warning(self.data.engineering_rules.locked_intensity_message.clone());
        }
    }

    fn sell_planet(&mut self, id: u64) {
        match self.session.sell_planet(id) {
            Ok(message) => {
                if self.session.tutorial_step == TutorialStep::SellOrSalvage {
                    self.session.tutorial_step = TutorialStep::OpenResearch;
                    self.mode = GameplayMode::Research;
                }
                self.notifications.success(message);
                self.normalize_portfolio_view();
                self.expanded_buyer = None;
                self.autosave();
            }
            Err(message) => self.notifications.warning(message),
        }
    }

    fn open_reset_confirmation(&mut self) {
        macroquad_toolkit::menu::close();
        self.settings_open = false;
        self.reset_open = true;
    }

    fn complete_research(&mut self, name: String) {
        let research = self
            .data
            .research
            .iter()
            .find(|research| research.name == name)
            .cloned();
        if let Some(research) = research {
            match self.session.complete_research(&research) {
                Ok(message) => {
                    self.notifications.success(message);
                    self.autosave();
                }
                Err(message) => self.notifications.warning(message),
            }
        }
    }
}

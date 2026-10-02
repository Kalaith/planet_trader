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
            UiAction::OpenSettings => self.settings_open = true,
            UiAction::CloseSettings => self.settings_open = false,
            UiAction::CycleTextScale => self.cycle_text_scale(),
            UiAction::ToggleFullscreen => self.toggle_fullscreen(),
            UiAction::ToggleReducedMotion => self.toggle_reduced_motion(),
            UiAction::ToggleFps => self.toggle_fps(),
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
            UiAction::ScrapPlanet => self.scrap_planet(),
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

    fn cycle_text_scale(&mut self) {
        self.settings.ui_text_scale = if self.settings.ui_text_scale < 0.98 {
            1.0
        } else if self.settings.ui_text_scale < 1.05 {
            1.15
        } else {
            0.9
        };
        self.persist_settings();
    }

    fn toggle_fullscreen(&mut self) {
        self.settings.toggle_fullscreen();
        self.persist_settings();
    }

    fn toggle_reduced_motion(&mut self) {
        self.settings.reduced_motion = !self.settings.reduced_motion;
        self.persist_settings();
    }

    fn toggle_fps(&mut self) {
        self.settings.show_fps = !self.settings.show_fps;
        self.persist_settings();
    }

    fn restart_tutorial(&mut self) {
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

    fn scrap_planet(&mut self) {
        match self.session.salvage_current_planet() {
            Ok(message) => {
                if self.session.tutorial_step == TutorialStep::SellOrSalvage {
                    self.session.tutorial_step = TutorialStep::OpenResearch;
                    self.mode = GameplayMode::Research;
                }
                self.notifications.info(message);
                self.normalize_portfolio_view();
                self.expanded_buyer = None;
                self.autosave();
            }
            Err(message) => self.notifications.warning(message),
        }
    }

    fn open_reset_confirmation(&mut self) {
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

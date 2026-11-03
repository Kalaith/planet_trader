//! Transient salvage confirmation lifecycle and isolated modal actions.

use crate::state::{GameSession, SalvageQuote};
use crate::ui::UiAction;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct SalvageConfirmation {
    pending_quote: Option<SalvageQuote>,
}

impl SalvageConfirmation {
    pub fn is_open(&self) -> bool {
        self.pending_quote.is_some()
    }

    pub fn quote(&self) -> Option<&SalvageQuote> {
        self.pending_quote.as_ref()
    }

    pub fn open(&mut self, session: &GameSession) -> Result<(), String> {
        if self.is_open() {
            return Err("A salvage decision is already open.".to_owned());
        }
        self.pending_quote = Some(session.current_salvage_quote()?);
        Ok(())
    }

    pub fn cancel(&mut self) {
        self.pending_quote = None;
    }

    pub fn clear(&mut self) {
        self.pending_quote = None;
    }

    /// Consumes the quote even when validation rejects the confirmation.
    pub fn confirm(&mut self, session: &mut GameSession) -> Result<String, String> {
        let quote = self
            .pending_quote
            .take()
            .ok_or_else(|| "There is no salvage decision to confirm.".to_owned())?;
        session.salvage_quoted_planet(&quote)
    }

    /// Keeps modal input exclusive through the complete queued action batch.
    pub fn filter_action_batch(&self, actions: Vec<UiAction>) -> Vec<UiAction> {
        if self.is_open() {
            return actions
                .into_iter()
                .find(|action| matches!(action, UiAction::ConfirmSalvage | UiAction::CancelSalvage))
                .into_iter()
                .collect();
        }

        if actions
            .iter()
            .any(|action| matches!(action, UiAction::ScrapPlanet))
        {
            return vec![UiAction::ScrapPlanet];
        }

        actions
    }
}

impl super::Game {
    pub(super) fn open_salvage_confirmation(&mut self) {
        if self.salvage_confirmation.open(&self.session).is_err() {
            self.notifications.warning(
                self.data
                    .ui_text
                    .workshop
                    .salvage
                    .unavailable_feedback
                    .clone(),
            );
        }
    }

    pub(super) fn cancel_salvage(&mut self) {
        self.salvage_confirmation.cancel();
    }

    pub(super) fn confirm_salvage(&mut self) {
        let disclosed_quote = self.salvage_confirmation.quote().cloned();
        match self.salvage_confirmation.confirm(&mut self.session) {
            Ok(_) => {
                if self.session.tutorial_step == crate::state::TutorialStep::SellOrSalvage {
                    self.session.tutorial_step = crate::state::TutorialStep::OpenResearch;
                    self.mode = crate::ui::GameplayMode::Research;
                }
                let message = self.salvage_success_message(
                    disclosed_quote
                        .as_ref()
                        .expect("pending quote is consumed above"),
                );
                self.notifications.info(message);
                self.normalize_portfolio_view();
                self.expanded_buyer = None;
                self.autosave();
            }
            Err(_) => self
                .notifications
                .warning(self.data.ui_text.workshop.salvage.stale_feedback.clone()),
        }
    }

    fn salvage_success_message(&self, quote: &SalvageQuote) -> String {
        self.data
            .ui_text
            .workshop
            .salvage
            .confirmed_feedback
            .replace("{world}", &quote.planet.name)
            .replace("{recovery}", &quote.recovery_credits.to_string())
            .replace("{result}", &format!("{:+}", quote.realized_profit))
            .replace("{unit}", &self.data.ui_text.workshop.preview.credits_unit)
    }
}

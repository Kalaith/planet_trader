//! Capture scene setup and deterministic gallery planet data.

use super::{CaptureSceneRequest, CaptureSceneSeed, Game};
use crate::data::{GameData, PlanetType};
use crate::state::{sale_price, GameSession, Planet, ToolIntensity, TradeRecord};
use crate::ui::{portfolio_page, portfolio_page_for_world, GameplayMode};
use macroquad_toolkit::ui::set_ui_text_scale;

impl Game {
    pub fn begin_capture_scene(&mut self, scene: &str) {
        let request = CaptureSceneRequest::for_scene(scene);
        macroquad_toolkit::menu::close();
        if request.scene == "shared_settings" {
            macroquad_toolkit::menu::open_settings();
        }
        self.planet_gallery = request.scene == "planet_gallery";
        self.prepare_capture_ui(request.text_scale);
        if !request.seed.reset_session {
            return;
        }

        self.initialize_capture_session(&request.seed);
        self.seed_capture_planet(&request.seed);
        self.seed_planet_gallery();
        self.seed_company_capture(request.scene);
        self.seed_contracts_capture(request.scene);
        self.seed_advanced_capture(request.scene);
        self.configure_capture_view(request.scene, &request.seed);
        self.seed_workshop_capture(request.scene);
        self.select_capture_buyer(request.scene);
        self.select_capture_tool(request.scene);
    }

    fn prepare_capture_ui(&mut self, text_scale: f32) {
        self.research_open = false;
        self.reset_open = false;
        self.settings_open = false;
        self.new_game_confirm = false;
        self.salvage_confirmation.clear();
        self.settings.ui_text_scale = text_scale;
        self.settings.reduced_motion = true;
        set_ui_text_scale(text_scale);
        self.market_elapsed = 0.0;
    }

    fn initialize_capture_session(&mut self, seed: &CaptureSceneSeed) {
        self.session = GameSession::new(&self.data);
        self.session.game_started = seed.game_started;
        self.session.research_points = seed.research_points;
        self.session.tutorial_step = seed.tutorial_step;
        if seed.first_research_complete {
            if let Some(research) = self.data.research.first() {
                self.session.completed_research.push(research.name.clone());
            }
        }
    }

    fn seed_capture_planet(&mut self, seed: &CaptureSceneSeed) {
        if seed.planet_demo {
            if let Some(planet_type) = self.data.planet_types.first().cloned() {
                let planet = Planet {
                    id: "capture-planet".to_owned(),
                    planet_type,
                    name: "Verdant Relay".to_owned(),
                    temperature: 22.0,
                    atmosphere: 1.1,
                    water: 0.64,
                    gravity: 1.0,
                    radiation: 0.18,
                    biosphere: 1.0,
                    purchase_price: 1_800,
                    invested_cost: 2_200,
                    color: "#50A95A".to_owned(),
                };
                self.session.current_planet_id = Some(planet.id.clone());
                self.session.planets.push(planet);
            }
        }
    }

    fn seed_planet_gallery(&mut self) {
        if self.planet_gallery {
            self.session.planets = gallery_planets(&self.data);
            self.session.current_planet_id = None;
        }
    }

    fn seed_company_capture(&mut self, scene: &str) {
        if scene == "company" {
            self.session.credits = 18_450;
            self.session.reputation = 44;
            self.session.research_points = 38;
            self.session.stats.planets_purchased = 4;
            self.session.stats.planets_sold = 3;
            self.session.stats.total_profit = 8_450;
            self.session.stats.best_profit = 4_100;
            self.session.trade_history = vec![
                TradeRecord {
                    transaction_type: "sale".to_owned(),
                    planet_id: "ledger-1".to_owned(),
                    planet_name: "Cinder Accord".to_owned(),
                    buyer_name: Some("Pyrothane Lizards".to_owned()),
                    purchase_cost: 1_900,
                    invested_cost: 2_600,
                    sale_price: 6_700,
                    profit: 4_100,
                    compatibility: 0.83,
                    knowledge_award: 2,
                },
                TradeRecord {
                    transaction_type: "sale".to_owned(),
                    planet_id: "ledger-2".to_owned(),
                    planet_name: "Pelagic Promise".to_owned(),
                    buyer_name: Some("Aquatic Molluscoids".to_owned()),
                    purchase_cost: 2_100,
                    invested_cost: 3_050,
                    sale_price: 7_400,
                    profit: 4_350,
                    compatibility: 1.0,
                    knowledge_award: 3,
                },
            ];
            self.session
                .species_knowledge
                .insert("hydrology".to_owned(), 4);
            self.session
                .species_knowledge
                .insert("volcanology".to_owned(), 2);
            self.session
                .species_knowledge
                .insert("harsh-world".to_owned(), 1);
        }
    }

    fn seed_contracts_capture(&mut self, scene: &str) {
        if scene == "contracts" {
            self.session.reputation = 60;
            let _ = self.session.open_purchase_modal(&self.data);
        }
    }

    fn seed_advanced_capture(&mut self, scene: &str) {
        if matches!(scene, "advanced" | "workshop_multi" | "workshop_bounds") {
            self.session.credits = 50_000;
            self.session.completed_research = self
                .data
                .research
                .iter()
                .map(|node| node.name.clone())
                .collect();
            for field in [
                "hydrology",
                "volcanology",
                "atmospherics",
                "harsh-world",
                "ecology",
            ] {
                self.session.species_knowledge.insert(field.to_owned(), 5);
            }
        }
    }

    fn seed_workshop_capture(&mut self, scene: &str) {
        match scene {
            "salvage_confirm" => self.seed_salvage_confirmation(false),
            "salvage_poor" => self.seed_salvage_confirmation(true),
            "salvage_after" => self.seed_salvage_after_confirmation(),
            "portfolio_first"
            | "portfolio_last"
            | "portfolio_unselected"
            | "portfolio_after_removal" => self.seed_portfolio_capture(scene),
            "workshop_multi" | "workshop_no_tool" => self.session.credits = 123_456_789,
            "workshop_poor" => self.session.credits = 50,
            "workshop_bounds" => {
                if let Some(planet) = self.session.planets.first_mut() {
                    planet.temperature = 199.0;
                    planet.atmosphere = 2.99;
                    planet.water = 0.01;
                }
            }
            "workshop_unselected" => {
                if let Some(planet) = self.session.planets.first_mut() {
                    planet.name =
                        "A Long Waystation Name for the Outer-Frontier Portfolio".to_owned();
                }
                self.session.current_planet_id = None;
            }
            _ => {}
        }
    }

    fn seed_salvage_confirmation(&mut self, poor_recovery: bool) {
        self.seed_salvage_portfolio(poor_recovery, 5);
        self.salvage_confirmation
            .open(&self.session)
            .unwrap_or_else(|error| panic!("salvage capture quote failed: {error}"));
    }

    fn seed_salvage_after_confirmation(&mut self) {
        self.seed_salvage_portfolio(false, 4);
        self.salvage_confirmation
            .open(&self.session)
            .unwrap_or_else(|error| panic!("salvage capture quote failed: {error}"));
        self.salvage_confirmation
            .confirm(&mut self.session)
            .unwrap_or_else(|error| panic!("salvage capture confirmation failed: {error}"));
        self.normalize_portfolio_view();
    }

    fn seed_salvage_portfolio(&mut self, poor_recovery: bool, world_count: usize) {
        let mut planets = gallery_planets(&self.data);
        planets.truncate(world_count);
        if let Some(selected) = planets.last_mut() {
            selected.name = "A Long Waystation Name for the Outer-Frontier Portfolio".to_owned();
            selected.invested_cost = 123_456_789;
        }
        self.session.planets = planets;
        let selected_index = world_count - 1;
        self.session.current_planet_id = Some(format!("gallery-{}", world_count));
        self.inventory_scroll =
            portfolio_page_for_world(self.session.planets.len(), Some(selected_index)).first_index;

        if poor_recovery {
            self.session.credits = 0;
            for buyer in &mut self.session.alien_buyers {
                buyer.temp_range = [1_000.0, 1_001.0];
                buyer.atmo_range = [1_000.0, 1_001.0];
                buyer.water_range = [1_000.0, 1_001.0];
                buyer.grav_range = [1_000.0, 1_001.0];
                buyer.rad_range = [1_000.0, 1_001.0];
                buyer.bio_range = [1_000.0, 1_001.0];
            }
        }
    }

    fn seed_portfolio_capture(&mut self, scene: &str) {
        let mut planets = gallery_planets(&self.data);
        if scene == "portfolio_after_removal" {
            planets.truncate(4);
            self.session.planets = planets;
            self.session.current_planet_id = Some("gallery-4".to_owned());
            self.inventory_scroll =
                portfolio_page_for_world(self.session.planets.len(), Some(3)).first_index;
            self.session.planets.pop();
            self.session.current_planet_id = None;
            self.normalize_portfolio_view();
            return;
        }

        planets.truncate(5);
        if let Some(first) = planets.first_mut() {
            first.name = "A Long Waystation Name for the Outer-Frontier Portfolio".to_owned();
        }
        self.session.planets = planets;
        self.session.current_planet_id = match scene {
            "portfolio_first" => Some("gallery-1".to_owned()),
            "portfolio_last" => Some("gallery-5".to_owned()),
            _ => None,
        };
        let selected_index = self
            .session
            .current_planet_id
            .as_deref()
            .and_then(|selected| {
                self.session
                    .planets
                    .iter()
                    .position(|planet| planet.id == selected)
            });
        self.inventory_scroll = match scene {
            "portfolio_unselected" => portfolio_page(5, 3).first_index,
            _ => portfolio_page_for_world(self.session.planets.len(), selected_index).first_index,
        };
    }

    fn configure_capture_view(&mut self, scene: &str, seed: &CaptureSceneSeed) {
        self.save_exists = false;
        self.reset_view();
        self.research_open = seed.research_open;
        self.reset_open = seed.reset_open;
        self.screen = seed.screen;
        self.settings_open = seed.settings_open;
        self.mode = match scene {
            "research" => GameplayMode::Research,
            "tutorial_market" | "market" => GameplayMode::Market,
            "biosphere" => GameplayMode::Workshop,
            "tutorial_buy" | "tutorial" | "acquisition" | "contracts" => GameplayMode::Acquire,
            "company" => GameplayMode::Company,
            _ => GameplayMode::Workshop,
        };
    }

    fn select_capture_buyer(&mut self, scene: &str) {
        if scene == "market" || scene == "tutorial_market" || scene == "workshop_multi" {
            self.expanded_buyer = self.session.current_planet().and_then(|planet| {
                self.session
                    .alien_buyers
                    .iter()
                    .max_by_key(|buyer| sale_price(planet, buyer))
                    .map(|buyer| buyer.id)
            });
        }
    }

    fn select_capture_tool(&mut self, scene: &str) {
        match scene {
            "biosphere" => self.select_tool_by_name(None, ToolIntensity::Standard),
            "advanced" => {
                self.tool_intensity = ToolIntensity::Low;
                self.tool_scroll = 10_000.0;
                self.select_tool_by_name(Some("Precision Climate Grid"), ToolIntensity::Low);
            }
            "workshop_multi" => {
                self.select_tool_by_name(Some("Ice Comet Bombardment"), ToolIntensity::Heavy);
            }
            "workshop_poor" | "workshop_bounds" | "tutorial_workshop" => {
                self.select_tool_by_name(Some("Heat Generator"), ToolIntensity::Standard);
                if scene == "workshop_bounds" {
                    self.tool_intensity = ToolIntensity::Heavy;
                }
            }
            "portfolio_first" | "portfolio_last" => {
                self.select_tool_by_name(Some("Heat Generator"), ToolIntensity::Standard);
            }
            _ => {}
        }
    }

    fn select_tool_by_name(&mut self, name: Option<&str>, intensity: ToolIntensity) {
        self.tool_intensity = intensity;
        self.expanded_tool = self
            .data
            .terraforming_tools
            .iter()
            .find(|tool| name.map_or(tool.unlocked, |expected| tool.name == expected))
            .map(|tool| tool.id.clone());
    }
}

/// Builds the six fixed planet profiles shown by the gallery capture scene.
pub fn gallery_planets(data: &GameData) -> Vec<Planet> {
    let specs = [
        (
            "Cinder Bloom",
            "Magma",
            112.0,
            0.65,
            0.06,
            0.9,
            1.4,
            0.0,
            "#B83B27",
        ),
        (
            "Pelagic Crown",
            "Water World",
            18.0,
            1.6,
            0.93,
            1.0,
            0.08,
            0.1,
            "#1D7CA6",
        ),
        (
            "Dust Reliquary",
            "Barren",
            -4.0,
            0.15,
            0.05,
            0.7,
            0.9,
            0.0,
            "#90714D",
        ),
        (
            "Verdant Relay",
            "Forested",
            22.0,
            1.1,
            0.64,
            1.0,
            0.18,
            1.0,
            "#50A95A",
        ),
        (
            "Frost Meridian",
            "Ice",
            -56.0,
            0.6,
            0.48,
            1.0,
            0.12,
            0.1,
            "#8FC9E8",
        ),
        (
            "Twilight Mosaic",
            "Mixed",
            38.0,
            0.85,
            0.38,
            1.2,
            0.42,
            0.38,
            "#7D8DD6",
        ),
    ];

    specs
        .into_iter()
        .enumerate()
        .map(
            |(
                index,
                (name, kind, temperature, atmosphere, water, gravity, radiation, biosphere, color),
            )| {
                Planet {
                    id: format!("gallery-{}", index + 1),
                    planet_type: gallery_type(data, kind, color),
                    name: name.to_owned(),
                    temperature,
                    atmosphere,
                    water,
                    gravity,
                    radiation,
                    biosphere,
                    purchase_price: 1_800 + index as i64 * 240,
                    invested_cost: 1_800 + index as i64 * 240,
                    color: color.to_owned(),
                }
            },
        )
        .collect()
}

fn gallery_type(data: &GameData, kind: &str, color: &str) -> PlanetType {
    let mut planet_type = data
        .planet_types
        .first()
        .cloned()
        .unwrap_or_else(|| PlanetType {
            name: kind.to_owned(),
            base_temp: 20.0,
            base_atmo: 1.0,
            base_water: 0.5,
            base_grav: 1.0,
            base_rad: 0.2,
            color: color.to_owned(),
        });
    planet_type.name = kind.to_owned();
    planet_type.color = color.to_owned();
    planet_type
}

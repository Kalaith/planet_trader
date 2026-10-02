//! Shared minimal game data for state integration regressions.

use planet_trader::data::{
    GameConfig, GameData, PlanetType, ResearchDef, Species, SpeciesTemplate,
};

pub fn test_data() -> GameData {
    let embedded_data = GameData::load().expect("embedded shared data should load");
    let engineering_rules = embedded_data.engineering_rules;
    let ui_text = embedded_data.ui_text;
    GameData {
        config: GameConfig {
            game_name: "planet_trader_test".to_owned(),
            display_name: "Planet Trader".to_owned(),
            save_slot: "test".to_owned(),
            version: "1.0.0".to_owned(),
            starting_credits: 10_000,
            buyer_refresh_seconds: 30.0,
        },
        planet_types: vec![PlanetType {
            name: "Test World".to_owned(),
            base_temp: 20.0,
            base_atmo: 1.0,
            base_water: 0.5,
            base_grav: 1.0,
            base_rad: 0.1,
            color: "#336699".to_owned(),
        }],
        terraforming_tools: Vec::new(),
        alien_species: vec![Species {
            name: "Test Species".to_owned(),
            description: "An authored test species".to_owned(),
            temp_range: [0.0, 100.0],
            atmo_range: [0.0, 3.0],
            water_range: [0.0, 1.0],
            grav_range: [0.0, 5.0],
            rad_range: [0.0, 2.0],
            bio_range: [0.0, 3.0],
            base_price: 6_000,
            color: "#FFFFFF".to_owned(),
            expertise: "hydrology".to_owned(),
        }],
        alien_species_types: vec![SpeciesTemplate {
            prefixes: vec!["Test".to_owned()],
            suffixes: vec!["Buyer".to_owned()],
            desc: "A test buyer".to_owned(),
            temp: [0.0, 100.0],
            atmo: [0.0, 3.0],
            water: [0.0, 1.0],
            grav: [0.0, 5.0],
            rad: [0.0, 2.0],
            bio: [0.0, 3.0],
            colors: vec!["#FFFFFF".to_owned()],
            expertise: "hydrology".to_owned(),
        }],
        planet_names: vec!["Testia".to_owned()],
        research: vec![ResearchDef {
            name: "Cryo Engineering".to_owned(),
            category: "Hydrology".to_owned(),
            rp_cost: 20,
            unlocks_tool: true,
            description: "Unlocks cryogenic tools".to_owned(),
            branch: "frontier".to_owned(),
            credit_cost: 0,
            knowledge_required: 0,
            prerequisite: None,
            reveals: None,
            tier: 1,
            hint: String::new(),
        }],
        engineering_rules,
        ui_text,
    }
}

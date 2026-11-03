//! Embedded data validation acceptance and rejection cases.

use macroquad_toolkit::data_loader::load_embedded_json_labeled;
use planet_trader::data::{
    EngineeringRules, GameData, ResearchDef, Species, UiText, KNOWLEDGE_FIELDS,
};

type Mutation = Box<dyn Fn(&mut GameData)>;

fn valid_data() -> GameData {
    GameData::load().expect("embedded game data should validate")
}

fn assert_invalid_cases(cases: Vec<(&str, Mutation)>) {
    for (expected_error, mutate) in cases {
        let mut data = valid_data();
        mutate(&mut data);
        let error = data
            .validate()
            .expect_err("mutated data should be rejected");
        assert!(
            error.contains(expected_error),
            "expected error containing {expected_error:?}, got {error:?}"
        );
    }
}

#[test]
fn embedded_data_defaults_and_supported_boundaries_validate() {
    let mut data = valid_data();
    assert_eq!(data.planet_types.len(), 15);
    assert_eq!(data.terraforming_tools.len(), 16);
    assert_eq!(data.research.len(), 13);
    assert_eq!(data.terraforming_tools[5].id, "ice-comet-bombardment");
    assert_eq!(
        data.planet_types
            .iter()
            .find(|planet| planet.name == "Clouded Giant")
            .unwrap()
            .base_atmo,
        3.5
    );
    assert_eq!(KNOWLEDGE_FIELDS[0].0, "frontier");
    assert_authored_engineering_rules(&data);
    assert_authored_ui_text(&data);

    validate_supported_data_boundaries(&mut data);
    assert_optional_type_defaults();
    let mut template_only = valid_data();
    template_only.alien_species.clear();
    template_only
        .validate()
        .expect("species templates remain a valid buyer source");
}

fn assert_authored_engineering_rules(data: &GameData) {
    assert_eq!(
        data.engineering_rules.analysis_research,
        vec![
            "Atmospheric Chemistry".to_owned(),
            "Planetary Systems Modeling".to_owned(),
            "Precision Climate Grid".to_owned(),
        ]
    );
    assert_eq!(data.engineering_rules.intensity_multipliers.low, 0.5);
    assert_eq!(data.engineering_rules.intensity_multipliers.standard, 1.0);
    assert_eq!(data.engineering_rules.intensity_multipliers.heavy, 1.5);
    assert_eq!(
        data.engineering_rules.uncertainty_by_analysis_level,
        [0.25, 0.12, 0.05, 0.0]
    );
    assert_eq!(data.engineering_rules.intensity_unlock_level, 2);
    assert_eq!(
        data.engineering_rules.intervention_clamps.temperature.lower,
        -100.0
    );
    assert_eq!(
        data.engineering_rules.intervention_clamps.biosphere.upper,
        3.0
    );
    assert!(!data
        .engineering_rules
        .locked_intensity_message
        .trim()
        .is_empty());
    assert!(!data
        .engineering_rules
        .accounting_overflow_message
        .trim()
        .is_empty());
    let incomplete_rules: Result<EngineeringRules, String> =
        load_embedded_json_labeled("incomplete engineering rules", "{}");
    assert!(incomplete_rules.is_err());
}

fn assert_authored_ui_text(data: &GameData) {
    assert_eq!(data.ui_text.shell.brand, "PLANET TRADER");
    assert_eq!(data.ui_text.shell.settings_button, "SETTINGS");
    assert_eq!(data.ui_text.shell.cash_label, "AVAILABLE CREDITS");
    assert_eq!(data.ui_text.shell.cash_unit, "CR");
    assert_eq!(data.ui_text.shell.tabs.company, "COMPANY");
    assert_eq!(data.ui_text.settings.values.on, "ON");
    assert_eq!(data.ui_text.settings.values.compact, "COMPACT");
    assert_eq!(data.ui_text.settings.values.large, "LARGE");
    assert_eq!(data.ui_text.workshop.preview.credits_unit, "CR");
    assert_eq!(
        data.ui_text.workshop.salvage.confirm_button,
        "CONFIRM SALVAGE"
    );
    assert_ne!(
        data.ui_text.workshop.world.empty_detail,
        data.ui_text.workshop.world.select_detail
    );
    let incomplete: Result<UiText, String> = load_embedded_json_labeled("incomplete ui text", "{}");
    assert!(incomplete.is_err());
}

fn validate_supported_data_boundaries(data: &mut GameData) {
    data.planet_types[0].base_atmo = 3.5;
    data.planet_types[0].base_water = 0.0;
    data.planet_types[0].base_grav = 0.0001;
    data.planet_types[0].base_rad = 2.5;
    data.planet_types[0].color = "#abc".to_owned();
    data.alien_species[0].temp_range = [-200.0, -200.0];
    data.alien_species[0].atmo_range = [3.5, 3.5];
    data.alien_species[0].water_range = [1.0, 1.0];
    data.alien_species[0].grav_range = [6.0, 6.0];
    data.alien_species[0].rad_range = [2.5, 2.5];
    data.alien_species[0].bio_range = [3.0, 3.0];
    data.alien_species[0].color = "a1B2c3".to_owned();
    data.alien_species_types[0].temp = [0.0, 0.0];
    data.config.starting_credits = 0;
    data.terraforming_tools[0].cost = 0;
    data.research[0].rp_cost = 0;
    data.research[0].credit_cost = 0;
    data.research[0].category.clear();
    data.research[0].reveals = Some(String::new());
    data.validate()
        .expect("valid equal endpoints and authored ranges must remain accepted");
}

fn assert_optional_type_defaults() {
    let parsed_default: ResearchDef = load_embedded_json_labeled(
        "test research default",
        r#"{"name":"Default Branch","category":"Analysis","rpCost":0,"unlocksTool":false,"description":"Test"}"#,
    )
    .expect("research without a branch should deserialize through the toolkit");
    assert_eq!(parsed_default.branch, "frontier");

    let parsed_species: Species = load_embedded_json_labeled(
        "test species defaults",
        r#"{"name":"Default Species","description":"Test","tempRange":[0,0],"atmoRange":[0,0],"waterRange":[0,0],"gravRange":[1,1],"radRange":[0,0],"basePrice":1,"color":"abc"}"#,
    )
    .expect("species without optional metadata should deserialize");
    assert_eq!(parsed_species.bio_range, [0.0, 3.0]);
    assert_eq!(parsed_species.expertise, "frontier");
}

fn invalid_catalogue_and_template_list_cases() -> Vec<(&'static str, Mutation)> {
    vec![
        (
            "planet_types [catalogue].entries",
            Box::new(|data| data.planet_types.clear()),
        ),
        (
            "terraforming_tools [catalogue].entries",
            Box::new(|data| data.terraforming_tools.clear()),
        ),
        (
            "planet_names [catalogue].entries",
            Box::new(|data| data.planet_names.clear()),
        ),
        (
            "tool_research [catalogue].entries",
            Box::new(|data| data.research.clear()),
        ),
        (
            "alien_species/alien_species_types [catalogue].entries",
            Box::new(|data| {
                data.alien_species.clear();
                data.alien_species_types.clear();
            }),
        ),
        (
            "alien_species_types [index 0].prefixes",
            Box::new(|data| data.alien_species_types[0].prefixes.clear()),
        ),
        (
            "alien_species_types [index 0].prefixes[0]",
            Box::new(|data| data.alien_species_types[0].prefixes[0].clear()),
        ),
        (
            "alien_species_types [index 0].suffixes",
            Box::new(|data| data.alien_species_types[0].suffixes.clear()),
        ),
        (
            "alien_species_types [index 0].suffixes[0]",
            Box::new(|data| data.alien_species_types[0].suffixes[0] = " ".to_owned()),
        ),
        (
            "alien_species_types [index 0].colors",
            Box::new(|data| data.alien_species_types[0].colors.clear()),
        ),
    ]
}

#[test]
fn invalid_catalogues_names_and_config_are_rejected() {
    let mut cases = invalid_catalogue_and_template_list_cases();
    let identity_cases: Vec<(&'static str, Mutation)> = vec![
        (
            "game_config [config].game_name",
            Box::new(|data| data.config.game_name = "  ".to_owned()),
        ),
        (
            "game_config [config].version",
            Box::new(|data| data.config.version = "  ".to_owned()),
        ),
        (
            "game_config [config].starting_credits",
            Box::new(|data| data.config.starting_credits = -1),
        ),
        (
            "buyer_refresh_seconds",
            Box::new(|data| data.config.buyer_refresh_seconds = f32::INFINITY),
        ),
        (
            "planet_types [rocky (index 1)].name",
            Box::new(|data| data.planet_types[1].name = "rocky".to_owned()),
        ),
        (
            "terraforming_tools [ Heat Generator (index 0)].name: must be trimmed",
            Box::new(|data| data.terraforming_tools[0].name = " Heat Generator".to_owned()),
        ),
        (
            "tool_research [atmospheric chemistry (index 1)].name",
            Box::new(|data| data.research[1].name = "atmospheric chemistry".to_owned()),
        ),
        (
            "alien_species [index 0].name",
            Box::new(|data| data.alien_species[0].name = " ".to_owned()),
        ),
        (
            "alien_species [pyrothane lizards (index 1)].name",
            Box::new(|data| data.alien_species[1].name = "pyrothane lizards".to_owned()),
        ),
        (
            "planet_names [KEPLER-442B (index 1)].name: duplicates",
            Box::new(|data| {
                data.planet_names[1] = data.planet_names[0].to_uppercase();
            }),
        ),
        (
            "terraforming_tools [Heat Generator (index 0)].id",
            Box::new(|data| data.terraforming_tools[0].id = "Heat Generator".to_owned()),
        ),
        (
            "terraforming_tools [Heat Generator (index 0)].id: must not be blank",
            Box::new(|data| data.terraforming_tools[0].id.clear()),
        ),
        (
            "terraforming_tools [Cooling System (index 1)].id: duplicates",
            Box::new(|data| {
                data.terraforming_tools[1].id = data.terraforming_tools[0].id.clone();
            }),
        ),
    ];
    cases.extend(identity_cases);
    cases.extend(invalid_ui_text_cases());
    assert_invalid_cases(cases);
}

fn invalid_ui_text_cases() -> Vec<(&'static str, Mutation)> {
    vec![
        (
            "ui_text [configuration].shell.brand",
            Box::new(|data| data.ui_text.shell.brand = "  ".to_owned()),
        ),
        (
            "ui_text [configuration].shell.tabs.research",
            Box::new(|data| data.ui_text.shell.tabs.research.clear()),
        ),
        (
            "ui_text [configuration].shell.cashLabel",
            Box::new(|data| data.ui_text.shell.cash_label = " ".to_owned()),
        ),
        (
            "ui_text [configuration].shell.cashUnit",
            Box::new(|data| data.ui_text.shell.cash_unit.clear()),
        ),
        (
            "ui_text [configuration].settings.interfaceText.detail",
            Box::new(|data| data.ui_text.settings.interface_text.detail = " ".to_owned()),
        ),
        (
            "ui_text [configuration].settings.values.off",
            Box::new(|data| data.ui_text.settings.values.off.clear()),
        ),
        (
            "ui_text [configuration].workshop.tools.lockedIntensity",
            Box::new(|data| data.ui_text.workshop.tools.locked_intensity.clear()),
        ),
        (
            "ui_text [configuration].workshop.world.emptyDetail",
            Box::new(|data| data.ui_text.workshop.world.empty_detail = " ".to_owned()),
        ),
        (
            "ui_text [configuration].workshop.world.previousPage",
            Box::new(|data| data.ui_text.workshop.world.previous_page.clear()),
        ),
        (
            "ui_text [configuration].workshop.world.nextPage",
            Box::new(|data| data.ui_text.workshop.world.next_page = " ".to_owned()),
        ),
        (
            "ui_text [configuration].workshop.world.pagePosition",
            Box::new(|data| data.ui_text.workshop.world.page_position.clear()),
        ),
        (
            "ui_text [configuration].workshop.world.pagePosition",
            Box::new(|data| {
                data.ui_text.workshop.world.page_position = "{first}-{last}".to_owned()
            }),
        ),
        (
            "ui_text [configuration].workshop.salvage.confirmButton",
            Box::new(|data| data.ui_text.workshop.salvage.confirm_button.clear()),
        ),
        (
            "ui_text [configuration].workshop.salvage.confirmedFeedback",
            Box::new(|data| {
                data.ui_text.workshop.salvage.confirmed_feedback =
                    "Recovered from {world} using {recovery} {unit}.".to_owned()
            }),
        ),
        (
            "ui_text [configuration].workshop.preview.sideEffectLegend",
            Box::new(|data| data.ui_text.workshop.preview.side_effect_legend.clear()),
        ),
        (
            "ui_text [configuration].workshop.tutorial.useToolDetail",
            Box::new(|data| data.ui_text.workshop.tutorial.use_tool_detail.clear()),
        ),
    ]
}

#[test]
fn invalid_environmental_values_and_ranges_are_rejected() {
    let cases: Vec<(&str, Mutation)> = vec![
        (
            "planet_types [Rocky (index 0)].baseTemp",
            Box::new(|data| data.planet_types[0].base_temp = f32::NAN),
        ),
        (
            "planet_types [Rocky (index 0)].baseAtmo",
            Box::new(|data| data.planet_types[0].base_atmo = -0.1),
        ),
        (
            "planet_types [Rocky (index 0)].baseWater",
            Box::new(|data| data.planet_types[0].base_water = 1.01),
        ),
        (
            "planet_types [Rocky (index 0)].baseGrav",
            Box::new(|data| data.planet_types[0].base_grav = 0.0),
        ),
        (
            "planet_types [Rocky (index 0)].baseRad",
            Box::new(|data| data.planet_types[0].base_rad = -1.0),
        ),
        (
            "alien_species [Pyrothane Lizards (index 0)].tempRange",
            Box::new(|data| data.alien_species[0].temp_range = [5.0, 4.0]),
        ),
        (
            "alien_species [Pyrothane Lizards (index 0)].atmoRange",
            Box::new(|data| data.alien_species[0].atmo_range = [0.0, f32::INFINITY]),
        ),
        (
            "alien_species [Pyrothane Lizards (index 0)].waterRange",
            Box::new(|data| data.alien_species[0].water_range = [-0.1, 0.5]),
        ),
        (
            "alien_species [Pyrothane Lizards (index 0)].gravRange",
            Box::new(|data| data.alien_species[0].grav_range = [0.0, 1.0]),
        ),
        (
            "alien_species [Pyrothane Lizards (index 0)].radRange",
            Box::new(|data| data.alien_species[0].rad_range = [-1.0, 0.0]),
        ),
        (
            "alien_species [Pyrothane Lizards (index 0)].bioRange",
            Box::new(|data| data.alien_species[0].bio_range = [0.0, 3.1]),
        ),
        (
            "alien_species_types [index 0].water",
            Box::new(|data| data.alien_species_types[0].water = [0.0, 1.1]),
        ),
    ];
    assert_invalid_cases(cases);
    assert_invalid_cases(invalid_engineering_cases());
}

fn invalid_engineering_cases() -> Vec<(&'static str, Mutation)> {
    let mut cases = invalid_engineering_progression_cases();
    cases.extend(invalid_engineering_reference_cases());
    cases.extend(invalid_engineering_clamp_cases());
    cases
}

fn invalid_engineering_progression_cases() -> Vec<(&'static str, Mutation)> {
    vec![
        (
            "engineering_rules [configuration].intensityMultipliers.low",
            Box::new(|data| data.engineering_rules.intensity_multipliers.low = f32::NAN),
        ),
        (
            "engineering_rules [configuration].intensityMultipliers.low",
            Box::new(|data| data.engineering_rules.intensity_multipliers.low = 0.0),
        ),
        (
            "engineering_rules [configuration].intensityMultipliers",
            Box::new(|data| data.engineering_rules.intensity_multipliers.heavy = 0.75),
        ),
        (
            "engineering_rules [configuration].uncertaintyByAnalysisLevel[2]",
            Box::new(|data| {
                data.engineering_rules.uncertainty_by_analysis_level = [0.25, 0.12, 0.3, 0.0]
            }),
        ),
        (
            "engineering_rules [configuration].uncertaintyByAnalysisLevel[1]",
            Box::new(|data| data.engineering_rules.uncertainty_by_analysis_level[1] = -0.01),
        ),
        (
            "engineering_rules [configuration].uncertaintyByAnalysisLevel[3]",
            Box::new(|data| data.engineering_rules.uncertainty_by_analysis_level[3] = 0.01),
        ),
        (
            "engineering_rules [configuration].intensityUnlockLevel",
            Box::new(|data| data.engineering_rules.intensity_unlock_level = 4),
        ),
        (
            "engineering_rules [configuration].intensityUnlockLevel",
            Box::new(|data| data.engineering_rules.intensity_unlock_level = 1),
        ),
    ]
}

fn invalid_engineering_reference_cases() -> Vec<(&'static str, Mutation)> {
    vec![
        (
            "engineering_rules [configuration].analysisResearch[1]",
            Box::new(|data| data.engineering_rules.analysis_research[1] = " ".to_owned()),
        ),
        (
            "engineering_rules [configuration].analysisResearch[1]",
            Box::new(|data| {
                data.engineering_rules.analysis_research[1] =
                    data.engineering_rules.analysis_research[0].clone()
            }),
        ),
        (
            "engineering_rules [configuration].analysisResearch[2]",
            Box::new(|data| {
                data.engineering_rules.analysis_research[2] = "Missing Research".to_owned()
            }),
        ),
        (
            "engineering_rules [configuration].analysisResearch",
            Box::new(|data| {
                data.engineering_rules.analysis_research.pop();
            }),
        ),
        (
            "engineering_rules [configuration].lockedIntensityMessage",
            Box::new(|data| data.engineering_rules.locked_intensity_message.clear()),
        ),
        (
            "engineering_rules [configuration].accountingOverflowMessage",
            Box::new(|data| data.engineering_rules.accounting_overflow_message = " ".to_owned()),
        ),
        (
            "engineering_rules [configuration].scaledEffects.temperature",
            Box::new(|data| {
                data.terraforming_tools[0]
                    .effect
                    .insert("temperature".to_owned(), f32::MAX);
            }),
        ),
    ]
}

fn invalid_engineering_clamp_cases() -> Vec<(&'static str, Mutation)> {
    vec![
        (
            "engineering_rules [configuration].interventionClamps.temperature",
            Box::new(|data| {
                data.engineering_rules.intervention_clamps.temperature.upper = f32::INFINITY
            }),
        ),
        (
            "engineering_rules [configuration].interventionClamps.temperature",
            Box::new(|data| {
                data.engineering_rules.intervention_clamps.temperature =
                    planet_trader::data::ValueRange {
                        lower: 10.0,
                        upper: -10.0,
                    }
            }),
        ),
        (
            "engineering_rules [configuration].interventionClamps.atmosphere",
            Box::new(|data| data.engineering_rules.intervention_clamps.atmosphere.lower = -0.1),
        ),
        (
            "engineering_rules [configuration].interventionClamps.water",
            Box::new(|data| data.engineering_rules.intervention_clamps.water.upper = 1.1),
        ),
        (
            "engineering_rules [configuration].interventionClamps.gravity",
            Box::new(|data| data.engineering_rules.intervention_clamps.gravity.lower = 0.0),
        ),
        (
            "engineering_rules [configuration].interventionClamps.radiation",
            Box::new(|data| data.engineering_rules.intervention_clamps.radiation.lower = -0.1),
        ),
        (
            "engineering_rules [configuration].interventionClamps.biosphere",
            Box::new(|data| data.engineering_rules.intervention_clamps.biosphere.upper = 3.1),
        ),
    ]
}

#[test]
fn invalid_costs_effects_categories_and_colors_are_rejected() {
    let cases: Vec<(&str, Mutation)> = vec![
        (
            "terraforming_tools [Heat Generator (index 0)].cost",
            Box::new(|data| data.terraforming_tools[0].cost = -1),
        ),
        (
            "terraforming_tools [Heat Generator (index 0)].category",
            Box::new(|data| data.terraforming_tools[0].category = "climate".to_owned()),
        ),
        (
            "terraforming_tools [Heat Generator (index 0)].effect",
            Box::new(|data| data.terraforming_tools[0].effect.clear()),
        ),
        (
            "terraforming_tools [Heat Generator (index 0)].sideEffects",
            Box::new(|data| {
                data.terraforming_tools[0]
                    .side_effects
                    .insert("altitude".to_owned(), 1.0);
            }),
        ),
        (
            "temperature: must be finite",
            Box::new(|data| {
                data.terraforming_tools[0]
                    .effect
                    .insert("temperature".to_owned(), f32::NAN);
            }),
        ),
        (
            "effect: unsupported effect key 'alpha'",
            Box::new(|data| {
                data.terraforming_tools[0]
                    .effect
                    .insert("zeta".to_owned(), 1.0);
                data.terraforming_tools[0]
                    .effect
                    .insert("alpha".to_owned(), 1.0);
            }),
        ),
        (
            "tool_research [Atmospheric Chemistry (index 0)].rpCost",
            Box::new(|data| data.research[0].rp_cost = -1),
        ),
        (
            "tool_research [Atmospheric Chemistry (index 0)].creditCost",
            Box::new(|data| data.research[0].credit_cost = -1),
        ),
        (
            "alien_species [Pyrothane Lizards (index 0)].basePrice",
            Box::new(|data| data.alien_species[0].base_price = 0),
        ),
        (
            "planet_types [Rocky (index 0)].color",
            Box::new(|data| data.planet_types[0].color = "##abc".to_owned()),
        ),
        (
            "alien_species_types [index 0].colors[0]",
            Box::new(|data| data.alien_species_types[0].colors[0] = "orange".to_owned()),
        ),
    ];
    assert_invalid_cases(cases);
}

#[test]
fn invalid_knowledge_and_research_relationships_are_rejected() {
    let cases: Vec<(&str, Mutation)> = vec![
        (
            "alien_species [Pyrothane Lizards (index 0)].expertise",
            Box::new(|data| data.alien_species[0].expertise = "Volcanology".to_owned()),
        ),
        (
            "tool_research [Atmospheric Chemistry (index 0)].branch",
            Box::new(|data| data.research[0].branch = "Frontier Science".to_owned()),
        ),
        (
            "alien_species_types [index 0].expertise",
            Box::new(|data| data.alien_species_types[0].expertise = "harsh world".to_owned()),
        ),
        (
            "engineering_rules [configuration].analysisResearch[0]",
            Box::new(|data| data.research[0].name = "Atmospheric Chemistry 2".to_owned()),
        ),
        (
            "terraforming_tools [Ice Comet Bombardment (index 5)].upgradeRequired",
            Box::new(|data| {
                data.terraforming_tools[5].upgrade_required = Some("unknown".to_owned());
            }),
        ),
        (
            "terraforming_tools [Ice Comet Bombardment (index 5)].upgradeRequired",
            Box::new(|data| {
                data.terraforming_tools[5].upgrade_required = Some("  ".to_owned());
            }),
        ),
        (
            "tool_research [Planetary Systems Modeling (index 1)].prerequisite",
            Box::new(|data| data.research[1].prerequisite = Some("".to_owned())),
        ),
        (
            "does not resolve to research 'Missing Prerequisite'",
            Box::new(|data| {
                data.research[1].prerequisite = Some("Missing Prerequisite".to_owned());
            }),
        ),
        (
            "contains a cycle",
            Box::new(|data| {
                data.research[0].prerequisite = Some("Planetary Systems Modeling".to_owned());
            }),
        ),
        (
            "contains a cycle",
            Box::new(|data| {
                data.research[0].prerequisite = Some("Atmospheric Chemistry".to_owned());
            }),
        ),
        (
            "terraforming_tools [Renamed Ice Tool (index 5)].unlocks",
            Box::new(|data| {
                data.terraforming_tools[5].name = "Renamed Ice Tool".to_owned();
                data.terraforming_tools[5].upgrade_required = None;
            }),
        ),
        (
            "tool_research [Ice Comet Bombardment (index 3)].unlocksTool",
            Box::new(|data| {
                data.terraforming_tools[5].name = "Renamed Ice Tool".to_owned();
                data.terraforming_tools[5].upgrade_required = None;
                data.terraforming_tools[5].unlocked = true;
            }),
        ),
    ];
    assert_invalid_cases(cases);
}

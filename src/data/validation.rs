//! Semantic checks for embedded Planet Trader data.

use super::{GameData, ANALYSIS_RESEARCH_NAMES, KNOWLEDGE_FIELDS};
use std::collections::{HashMap, HashSet};

const EFFECT_FIELDS: [&str; 6] = [
    "temperature",
    "atmosphere",
    "water",
    "gravity",
    "radiation",
    "biosphere",
];

const TOOL_CATEGORIES: [&str; 6] = [
    "temperature",
    "atmosphere",
    "water",
    "gravity",
    "radiation",
    "biological",
];

#[derive(Clone, Copy)]
struct Bounds {
    minimum: Option<f32>,
    maximum: Option<f32>,
    exclusive_minimum: bool,
}

const SIGNED: Bounds = Bounds {
    minimum: None,
    maximum: None,
    exclusive_minimum: false,
};
const NONNEGATIVE: Bounds = Bounds {
    minimum: Some(0.0),
    maximum: None,
    exclusive_minimum: false,
};
const POSITIVE: Bounds = Bounds {
    minimum: Some(0.0),
    maximum: None,
    exclusive_minimum: true,
};
const WATER: Bounds = Bounds {
    minimum: Some(0.0),
    maximum: Some(1.0),
    exclusive_minimum: false,
};
const BIOSPHERE: Bounds = Bounds {
    minimum: Some(0.0),
    maximum: Some(3.0),
    exclusive_minimum: false,
};

#[derive(Clone, Copy)]
struct RangeRule {
    field: &'static str,
    values: [f32; 2],
    bounds: Bounds,
}

#[derive(Clone, Copy)]
struct NumberRule {
    field: &'static str,
    value: f32,
    bounds: Bounds,
}

pub(super) fn validate(data: &GameData) -> Result<(), String> {
    validate_catalogues(data)?;
    validate_config(data)?;
    validate_names(data)?;
    validate_planet_types(data)?;
    validate_species(data)?;
    validate_species_templates(data)?;
    validate_tools(data)?;
    validate_research(data)?;
    validate_analysis_research(data)?;
    validate_references(data)?;
    validate_prerequisite_cycles(data)?;
    validate_unlock_relationships(data)
}

fn validate_catalogues(data: &GameData) -> Result<(), String> {
    require_entries("planet_types", !data.planet_types.is_empty())?;
    require_entries("terraforming_tools", !data.terraforming_tools.is_empty())?;
    require_entries("planet_names", !data.planet_names.is_empty())?;
    require_entries("tool_research", !data.research.is_empty())?;
    if data.alien_species.is_empty() && data.alien_species_types.is_empty() {
        return Err(invalid(
            "alien_species/alien_species_types",
            "catalogue",
            "entries",
            "at least one buyer source is required",
        ));
    }
    Ok(())
}

fn require_entries(source: &str, has_entries: bool) -> Result<(), String> {
    if has_entries {
        Ok(())
    } else {
        Err(invalid(source, "catalogue", "entries", "must not be empty"))
    }
}

fn validate_config(data: &GameData) -> Result<(), String> {
    for (field, value) in [
        ("game_name", data.config.game_name.as_str()),
        ("display_name", data.config.display_name.as_str()),
        ("save_slot", data.config.save_slot.as_str()),
        ("version", data.config.version.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(invalid("game_config", "config", field, "must not be blank"));
        }
    }
    if data.config.starting_credits < 0 {
        return Err(invalid(
            "game_config",
            "config",
            "starting_credits",
            "must be nonnegative",
        ));
    }
    if !data.config.buyer_refresh_seconds.is_finite() || data.config.buyer_refresh_seconds <= 0.0 {
        return Err(invalid(
            "game_config",
            "config",
            "buyer_refresh_seconds",
            "must be finite and positive",
        ));
    }
    Ok(())
}

fn validate_names(data: &GameData) -> Result<(), String> {
    validate_unique_names(
        "planet_types",
        data.planet_types
            .iter()
            .map(|entry| entry.name.clone())
            .collect(),
    )?;
    validate_unique_names(
        "terraforming_tools",
        data.terraforming_tools
            .iter()
            .map(|entry| entry.name.clone())
            .collect(),
    )?;
    validate_unique_names(
        "tool_research",
        data.research
            .iter()
            .map(|entry| entry.name.clone())
            .collect(),
    )?;
    validate_unique_names(
        "alien_species",
        data.alien_species
            .iter()
            .map(|entry| entry.name.clone())
            .collect(),
    )?;
    validate_unique_names("planet_names", data.planet_names.clone())?;

    let mut tool_ids = HashSet::new();
    for (index, tool) in data.terraforming_tools.iter().enumerate() {
        let entity = entity_label(&tool.name, index);
        if tool.id.trim().is_empty() {
            return Err(invalid(
                "terraforming_tools",
                &entity,
                "id",
                "must not be blank",
            ));
        }
        let canonical_id = super::slugify(&tool.id);
        if tool.id != canonical_id {
            return Err(invalid(
                "terraforming_tools",
                &entity,
                "id",
                &format!("must be canonical; expected '{canonical_id}'"),
            ));
        }
        if !tool_ids.insert(tool.id.as_str()) {
            return Err(invalid(
                "terraforming_tools",
                &entity,
                "id",
                "duplicates another tool ID",
            ));
        }
    }
    Ok(())
}

fn validate_unique_names(source: &str, names: Vec<String>) -> Result<(), String> {
    let mut seen = HashMap::new();
    for (index, name) in names.iter().enumerate() {
        let entity = entity_label(name, index);
        if name.trim().is_empty() {
            return Err(invalid(source, &entity, "name", "must not be blank"));
        }
        if name.trim() != name {
            return Err(invalid(source, &entity, "name", "must be trimmed"));
        }
        let normalized = name.to_lowercase();
        if let Some(previous) = seen.insert(normalized, name.as_str()) {
            return Err(invalid(
                source,
                &entity,
                "name",
                &format!("duplicates '{previous}' after lowercase normalization"),
            ));
        }
    }
    Ok(())
}

fn validate_planet_types(data: &GameData) -> Result<(), String> {
    for (index, planet) in data.planet_types.iter().enumerate() {
        let entity = entity_label(&planet.name, index);
        validate_number(
            "planet_types",
            &entity,
            number_rule("baseTemp", planet.base_temp, SIGNED),
        )?;
        validate_number(
            "planet_types",
            &entity,
            number_rule("baseAtmo", planet.base_atmo, NONNEGATIVE),
        )?;
        validate_number(
            "planet_types",
            &entity,
            number_rule("baseWater", planet.base_water, WATER),
        )?;
        validate_number(
            "planet_types",
            &entity,
            number_rule("baseGrav", planet.base_grav, POSITIVE),
        )?;
        validate_number(
            "planet_types",
            &entity,
            number_rule("baseRad", planet.base_rad, NONNEGATIVE),
        )?;
        validate_color("planet_types", &entity, "color", &planet.color)?;
    }
    Ok(())
}

fn validate_species(data: &GameData) -> Result<(), String> {
    for (index, species) in data.alien_species.iter().enumerate() {
        let entity = entity_label(&species.name, index);
        validate_ranges(
            "alien_species",
            &entity,
            [
                range_rule("tempRange", species.temp_range, SIGNED),
                range_rule("atmoRange", species.atmo_range, NONNEGATIVE),
                range_rule("waterRange", species.water_range, WATER),
                range_rule("gravRange", species.grav_range, POSITIVE),
                range_rule("radRange", species.rad_range, NONNEGATIVE),
                range_rule("bioRange", species.bio_range, BIOSPHERE),
            ],
        )?;
        if species.base_price <= 0 {
            return Err(invalid(
                "alien_species",
                &entity,
                "basePrice",
                "must be positive",
            ));
        }
        validate_knowledge_key("alien_species", &entity, "expertise", &species.expertise)?;
        validate_color("alien_species", &entity, "color", &species.color)?;
    }
    Ok(())
}

fn validate_ranges(source: &str, entity: &str, ranges: [RangeRule; 6]) -> Result<(), String> {
    for range in ranges {
        validate_range(source, entity, range)?;
    }
    Ok(())
}

fn validate_species_templates(data: &GameData) -> Result<(), String> {
    for (index, template) in data.alien_species_types.iter().enumerate() {
        let entity = format!("index {index}");
        validate_ranges(
            "alien_species_types",
            &entity,
            [
                range_rule("temp", template.temp, SIGNED),
                range_rule("atmo", template.atmo, NONNEGATIVE),
                range_rule("water", template.water, WATER),
                range_rule("grav", template.grav, POSITIVE),
                range_rule("rad", template.rad, NONNEGATIVE),
                range_rule("bio", template.bio, BIOSPHERE),
            ],
        )?;
        validate_knowledge_key(
            "alien_species_types",
            &entity,
            "expertise",
            &template.expertise,
        )?;
        validate_template_words("prefixes", &template.prefixes, index)?;
        validate_template_words("suffixes", &template.suffixes, index)?;
        if template.colors.is_empty() {
            return Err(invalid(
                "alien_species_types",
                &entity,
                "colors",
                "must contain at least one color",
            ));
        }
        for (color_index, color) in template.colors.iter().enumerate() {
            validate_color(
                "alien_species_types",
                &entity,
                &format!("colors[{color_index}]"),
                color,
            )?;
        }
    }
    Ok(())
}

fn validate_template_words(
    field: &str,
    values: &[String],
    template_index: usize,
) -> Result<(), String> {
    let entity = format!("index {template_index}");
    if values.is_empty() {
        return Err(invalid(
            "alien_species_types",
            &entity,
            field,
            "must contain at least one entry",
        ));
    }
    for (index, value) in values.iter().enumerate() {
        if value.trim().is_empty() {
            return Err(invalid(
                "alien_species_types",
                &entity,
                &format!("{field}[{index}]"),
                "must not be blank",
            ));
        }
    }
    Ok(())
}

fn validate_tools(data: &GameData) -> Result<(), String> {
    for (index, tool) in data.terraforming_tools.iter().enumerate() {
        let entity = entity_label(&tool.name, index);
        if tool.cost < 0 {
            return Err(invalid(
                "terraforming_tools",
                &entity,
                "cost",
                "must be nonnegative",
            ));
        }
        if !TOOL_CATEGORIES.contains(&tool.category.as_str()) {
            return Err(invalid(
                "terraforming_tools",
                &entity,
                "category",
                "must be temperature, atmosphere, water, gravity, radiation, or biological",
            ));
        }
        if tool.effect.is_empty() {
            return Err(invalid(
                "terraforming_tools",
                &entity,
                "effect",
                "must contain at least one supported effect",
            ));
        }
        validate_effect_map("effect", &entity, &tool.effect)?;
        validate_effect_map("sideEffects", &entity, &tool.side_effects)?;
    }
    Ok(())
}

fn validate_effect_map(
    field: &str,
    entity: &str,
    effects: &HashMap<String, f32>,
) -> Result<(), String> {
    let mut entries: Vec<_> = effects.iter().collect();
    entries.sort_by(|left, right| left.0.cmp(right.0));
    for (axis, delta) in entries {
        if !EFFECT_FIELDS.contains(&axis.as_str()) {
            return Err(invalid(
                "terraforming_tools",
                entity,
                field,
                &format!("unsupported effect key '{axis}'"),
            ));
        }
        if !delta.is_finite() {
            return Err(invalid(
                "terraforming_tools",
                entity,
                &format!("{field}.{axis}"),
                "must be finite",
            ));
        }
    }
    Ok(())
}

fn validate_research(data: &GameData) -> Result<(), String> {
    for (index, research) in data.research.iter().enumerate() {
        let entity = entity_label(&research.name, index);
        if research.rp_cost < 0 {
            return Err(invalid(
                "tool_research",
                &entity,
                "rpCost",
                "must be nonnegative",
            ));
        }
        if research.credit_cost < 0 {
            return Err(invalid(
                "tool_research",
                &entity,
                "creditCost",
                "must be nonnegative",
            ));
        }
        validate_knowledge_key("tool_research", &entity, "branch", &research.branch)?;
    }
    Ok(())
}

fn validate_analysis_research(data: &GameData) -> Result<(), String> {
    for name in ANALYSIS_RESEARCH_NAMES {
        if !data.research.iter().any(|research| research.name == name) {
            return Err(invalid(
                "tool_research",
                "analysis research",
                "name",
                &format!("required research '{name}' is missing"),
            ));
        }
    }
    Ok(())
}

fn validate_references(data: &GameData) -> Result<(), String> {
    let research_names: HashSet<&str> = data
        .research
        .iter()
        .map(|research| research.name.as_str())
        .collect();
    for (index, tool) in data.terraforming_tools.iter().enumerate() {
        let Some(required) = tool.upgrade_required.as_deref() else {
            continue;
        };
        let entity = entity_label(&tool.name, index);
        validate_reference(
            "terraforming_tools",
            &entity,
            "upgradeRequired",
            required,
            &research_names,
        )?;
    }
    for (index, research) in data.research.iter().enumerate() {
        let Some(prerequisite) = research.prerequisite.as_deref() else {
            continue;
        };
        let entity = entity_label(&research.name, index);
        validate_reference(
            "tool_research",
            &entity,
            "prerequisite",
            prerequisite,
            &research_names,
        )?;
    }
    Ok(())
}

fn validate_reference(
    source: &str,
    entity: &str,
    field: &str,
    reference: &str,
    research_names: &HashSet<&str>,
) -> Result<(), String> {
    if reference.trim().is_empty() {
        return Err(invalid(source, entity, field, "must not be blank"));
    }
    if !research_names.contains(reference) {
        return Err(invalid(
            source,
            entity,
            field,
            &format!("does not resolve to research '{reference}'"),
        ));
    }
    Ok(())
}

fn validate_prerequisite_cycles(data: &GameData) -> Result<(), String> {
    let prerequisite_by_name: HashMap<&str, Option<&str>> = data
        .research
        .iter()
        .map(|research| (research.name.as_str(), research.prerequisite.as_deref()))
        .collect();
    for (index, research) in data.research.iter().enumerate() {
        let mut path = Vec::new();
        let mut current = Some(research.name.as_str());
        while let Some(name) = current {
            if let Some(start) = path.iter().position(|entry| *entry == name) {
                return Err(invalid(
                    "tool_research",
                    &entity_label(&research.name, index),
                    "prerequisite",
                    &format!("contains a cycle: {}", path[start..].join(" -> ")),
                ));
            }
            path.push(name);
            current = prerequisite_by_name.get(name).copied().flatten();
        }
    }
    Ok(())
}

fn validate_unlock_relationships(data: &GameData) -> Result<(), String> {
    for (index, tool) in data.terraforming_tools.iter().enumerate() {
        let has_name_unlock = data
            .research
            .iter()
            .any(|research| research.name == tool.name);
        let has_upgrade_unlock = tool.upgrade_required.as_ref().is_some_and(|required| {
            data.research
                .iter()
                .any(|research| &research.name == required)
        });
        if !tool.unlocked && !has_name_unlock && !has_upgrade_unlock {
            return Err(invalid(
                "terraforming_tools",
                &entity_label(&tool.name, index),
                "unlocks",
                "locked tool has no matching research name or upgradeRequired path",
            ));
        }
    }
    for (index, research) in data.research.iter().enumerate() {
        if !research.unlocks_tool {
            continue;
        }
        let has_tool = data.terraforming_tools.iter().any(|tool| {
            tool.name == research.name
                || tool.upgrade_required.as_deref() == Some(research.name.as_str())
        });
        if !has_tool {
            return Err(invalid(
                "tool_research",
                &entity_label(&research.name, index),
                "unlocksTool",
                "has no matching tool name or upgradeRequired path",
            ));
        }
    }
    Ok(())
}

fn validate_knowledge_key(
    source: &str,
    entity: &str,
    field: &str,
    value: &str,
) -> Result<(), String> {
    if KNOWLEDGE_FIELDS.iter().any(|(key, _)| *key == value) {
        Ok(())
    } else {
        Err(invalid(
            source,
            entity,
            field,
            &format!("must reference one of the shared knowledge keys; got '{value}'"),
        ))
    }
}

fn validate_color(source: &str, entity: &str, field: &str, value: &str) -> Result<(), String> {
    let trimmed = value.trim();
    let digits = trimmed.strip_prefix('#').unwrap_or(trimmed);
    let valid_length = digits.len() == 3 || digits.len() == 6;
    if valid_length
        && digits
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        Ok(())
    } else {
        Err(invalid(
            source,
            entity,
            field,
            "must be 3 or 6 hexadecimal digits with an optional leading '#'",
        ))
    }
}

fn validate_number(source: &str, entity: &str, rule: NumberRule) -> Result<(), String> {
    if !rule.value.is_finite() {
        return Err(invalid(source, entity, rule.field, "must be finite"));
    }
    if let Some(minimum) = rule.bounds.minimum {
        let below = if rule.bounds.exclusive_minimum {
            rule.value <= minimum
        } else {
            rule.value < minimum
        };
        if below {
            let condition = if rule.bounds.exclusive_minimum {
                "greater than"
            } else {
                "at least"
            };
            return Err(invalid(
                source,
                entity,
                rule.field,
                &format!("must be {condition} {minimum}"),
            ));
        }
    }
    if let Some(maximum) = rule.bounds.maximum {
        if rule.value > maximum {
            return Err(invalid(
                source,
                entity,
                rule.field,
                &format!("must be at most {maximum}"),
            ));
        }
    }
    Ok(())
}

fn validate_range(source: &str, entity: &str, rule: RangeRule) -> Result<(), String> {
    if !rule.values[0].is_finite() || !rule.values[1].is_finite() {
        return Err(invalid(
            source,
            entity,
            rule.field,
            "range endpoints must be finite",
        ));
    }
    if rule.values[0] > rule.values[1] {
        return Err(invalid(source, entity, rule.field, "range must be ordered"));
    }
    validate_number(
        source,
        entity,
        number_rule(rule.field, rule.values[0], rule.bounds),
    )?;
    validate_number(
        source,
        entity,
        number_rule(rule.field, rule.values[1], rule.bounds),
    )
}

fn range_rule(field: &'static str, values: [f32; 2], bounds: Bounds) -> RangeRule {
    RangeRule {
        field,
        values,
        bounds,
    }
}

fn number_rule(field: &'static str, value: f32, bounds: Bounds) -> NumberRule {
    NumberRule {
        field,
        value,
        bounds,
    }
}

fn entity_label(name: &str, index: usize) -> String {
    if name.trim().is_empty() {
        format!("index {index}")
    } else {
        format!("{name} (index {index})")
    }
}

fn invalid(source: &str, entity: &str, field: &str, defect: &str) -> String {
    format!("{source} [{entity}].{field}: {defect}")
}

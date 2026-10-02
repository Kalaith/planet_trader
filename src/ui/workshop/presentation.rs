//! Pure presentation of the authoritative intervention forecast.

use crate::data::{EnvironmentalAxis, ValueRange, WorkshopPreviewText};
use crate::state::{AlienBuyer, AxisOutcome, InterventionForecast, Planet};

#[derive(Clone, Copy)]
pub enum WorkshopTarget<'a> {
    Selected(&'a AlienBuyer),
    Suggested(&'a AlienBuyer),
    None,
}

pub struct WorkshopPreviewInput<'a> {
    pub planet: &'a Planet,
    pub forecast: Result<&'a InterventionForecast, &'a str>,
    pub target: WorkshopTarget<'a>,
    pub text: &'a WorkshopPreviewText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkshopPreviewPresentation {
    pub confidence: Option<String>,
    pub current_credits: Option<i64>,
    pub cost: Option<i64>,
    pub remaining_credits: Option<i64>,
    pub shortfall: Option<u64>,
    pub can_apply: bool,
    pub forecast_error: Option<String>,
    pub target_heading: String,
    pub rows: Vec<WorkshopAxisPresentation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkshopCurrentPresentation {
    pub current_credits: i64,
    pub target_heading: String,
    pub rows: Vec<WorkshopAxisPresentation>,
}

pub struct WorkshopCurrentInput<'a> {
    pub planet: &'a Planet,
    pub current_credits: i64,
    pub target: WorkshopTarget<'a>,
    pub text: &'a WorkshopPreviewText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkshopAxisPresentation {
    pub axis: EnvironmentalAxis,
    pub label: String,
    pub current: String,
    pub after: Option<String>,
    pub change: Option<String>,
    pub target: String,
    pub is_affected: bool,
    pub includes_side_effect: bool,
}

struct ForecastAccounting {
    confidence: Option<String>,
    current_credits: Option<i64>,
    cost: Option<i64>,
    remaining_credits: Option<i64>,
    shortfall: Option<u64>,
    can_apply: bool,
}

enum AxisForecast<'a> {
    CurrentOnly,
    Unavailable,
    Available(&'a InterventionForecast),
}

struct ForecastView<'a> {
    accounting: Option<&'a InterventionForecast>,
    axes: AxisForecast<'a>,
    error: Option<String>,
}

struct AxisResultText {
    after: Option<String>,
    change: Option<String>,
}

#[derive(Clone, Copy)]
struct AxisDisplayFormat<'a> {
    unit: &'a str,
    precision: usize,
}

#[derive(Clone, Copy)]
struct DisplayRange {
    lower: f64,
    upper: f64,
}

pub fn present_preview(input: WorkshopPreviewInput<'_>) -> WorkshopPreviewPresentation {
    let view = forecast_view(input.forecast, input.text);
    let target_heading = target_heading(&input.target, input.text);
    let rows = EnvironmentalAxis::ORDERED
        .into_iter()
        .map(|axis| present_axis(axis, input.planet, &view.axes, &input.target, input.text))
        .collect();
    let accounting = forecast_accounting(view.accounting, input.text);

    WorkshopPreviewPresentation {
        confidence: accounting.confidence,
        current_credits: accounting.current_credits,
        cost: accounting.cost,
        remaining_credits: accounting.remaining_credits,
        shortfall: accounting.shortfall,
        can_apply: accounting.can_apply,
        forecast_error: view.error,
        target_heading,
        rows,
    }
}

fn forecast_view<'a>(
    forecast: Result<&'a InterventionForecast, &'a str>,
    text: &WorkshopPreviewText,
) -> ForecastView<'a> {
    match forecast {
        Ok(forecast) => ForecastView {
            accounting: Some(forecast),
            axes: AxisForecast::Available(forecast),
            error: None,
        },
        Err(error) => ForecastView {
            accounting: None,
            axes: AxisForecast::Unavailable,
            error: Some(format!("{} {}", text.forecast_error_prefix, error)),
        },
    }
}

pub fn present_current_axes(input: WorkshopCurrentInput<'_>) -> WorkshopCurrentPresentation {
    WorkshopCurrentPresentation {
        current_credits: input.current_credits,
        target_heading: target_heading(&input.target, input.text),
        rows: EnvironmentalAxis::ORDERED
            .into_iter()
            .map(|axis| {
                present_axis(
                    axis,
                    input.planet,
                    &AxisForecast::CurrentOnly,
                    &input.target,
                    input.text,
                )
            })
            .collect(),
    }
}

fn forecast_accounting(
    forecast: Option<&InterventionForecast>,
    text: &WorkshopPreviewText,
) -> ForecastAccounting {
    let Some(forecast) = forecast else {
        return ForecastAccounting {
            confidence: None,
            current_credits: None,
            cost: None,
            remaining_credits: None,
            shortfall: None,
            can_apply: false,
        };
    };
    let remaining = forecast.remaining_credits;
    ForecastAccounting {
        confidence: Some(confidence_label(forecast.analysis_level, text)),
        current_credits: Some(forecast.current_credits),
        cost: Some(forecast.cost),
        remaining_credits: Some(remaining),
        shortfall: (remaining < 0).then(|| remaining.unsigned_abs()),
        can_apply: remaining >= 0,
    }
}

fn target_heading(target: &WorkshopTarget<'_>, text: &WorkshopPreviewText) -> String {
    match target {
        WorkshopTarget::Selected(_) => text.selected_buyer.clone(),
        WorkshopTarget::Suggested(_) => text.suggested_buyer.clone(),
        WorkshopTarget::None => text.no_buyer.clone(),
    }
}

fn present_axis(
    axis: EnvironmentalAxis,
    planet: &Planet,
    forecast: &AxisForecast<'_>,
    target: &WorkshopTarget<'_>,
    text: &WorkshopPreviewText,
) -> WorkshopAxisPresentation {
    let outcome = match forecast {
        AxisForecast::Available(forecast) => forecast
            .outcomes
            .iter()
            .find(|outcome| outcome.axis == axis),
        AxisForecast::CurrentOnly | AxisForecast::Unavailable => None,
    };
    let exact =
        matches!(forecast, AxisForecast::Available(forecast) if forecast.analysis_level >= 3);
    let current_value = axis_value(axis, planet);
    let result = axis_result_text(forecast, outcome, axis, exact, text);
    let target_value = match target {
        WorkshopTarget::Selected(buyer) | WorkshopTarget::Suggested(buyer) => {
            format_target_range(buyer_range(axis, buyer), axis, text)
        }
        WorkshopTarget::None => String::new(),
    };

    WorkshopAxisPresentation {
        axis,
        label: axis_label(axis, text).to_owned(),
        current: format_axis_value(current_value, axis, text),
        after: result.after,
        change: result.change,
        target: target_value,
        is_affected: outcome.is_some(),
        includes_side_effect: outcome.is_some_and(|outcome| outcome.includes_side_effect),
    }
}

fn axis_result_text(
    forecast: &AxisForecast<'_>,
    outcome: Option<&AxisOutcome>,
    axis: EnvironmentalAxis,
    exact: bool,
    text: &WorkshopPreviewText,
) -> AxisResultText {
    match forecast {
        AxisForecast::CurrentOnly => AxisResultText {
            after: None,
            change: None,
        },
        AxisForecast::Unavailable => AxisResultText {
            after: Some(text.unavailable.clone()),
            change: None,
        },
        AxisForecast::Available(_) => match outcome {
            Some(outcome) => AxisResultText {
                after: Some(format_after(outcome, axis, exact, text)),
                change: Some(format_change(outcome, axis, exact, text)),
            },
            None => AxisResultText {
                after: Some(text.unchanged.clone()),
                change: None,
            },
        },
    }
}

fn format_after(
    outcome: &AxisOutcome,
    axis: EnvironmentalAxis,
    exact: bool,
    text: &WorkshopPreviewText,
) -> String {
    if exact || outcome.after_range.lower == outcome.after_range.upper {
        return format_axis_value(outcome.after_range.lower, axis, text);
    }
    format_display_range(outcome.after_range, axis, text, false)
}

fn format_change(
    outcome: &AxisOutcome,
    axis: EnvironmentalAxis,
    exact: bool,
    text: &WorkshopPreviewText,
) -> String {
    let format = change_format(axis, text);
    let multiplier = display_multiplier(axis);
    let lower = f64::from(outcome.change_range.lower) * multiplier;
    let upper = f64::from(outcome.change_range.upper) * multiplier;
    if exact || lower == upper {
        return with_unit(format_number(lower, format.precision, true), format.unit);
    }
    format_outward_range(
        DisplayRange { lower, upper },
        format.precision,
        &text.range_connector,
        format.unit,
        true,
    )
}

fn format_display_range(
    range: ValueRange,
    axis: EnvironmentalAxis,
    text: &WorkshopPreviewText,
    signed: bool,
) -> String {
    let multiplier = display_multiplier(axis);
    let format = axis_format(axis, text);
    format_outward_range(
        DisplayRange {
            lower: f64::from(range.lower) * multiplier,
            upper: f64::from(range.upper) * multiplier,
        },
        format.precision,
        &text.range_connector,
        format.unit,
        signed,
    )
}

fn format_target_range(
    range: [f32; 2],
    axis: EnvironmentalAxis,
    text: &WorkshopPreviewText,
) -> String {
    let multiplier = display_multiplier(axis);
    let format = axis_format(axis, text);
    let lower = format_number(f64::from(range[0]) * multiplier, format.precision, false);
    let upper = format_number(f64::from(range[1]) * multiplier, format.precision, false);
    with_unit(
        format!("{} {} {}", lower, text.range_connector, upper),
        format.unit,
    )
}

fn format_axis_value(value: f32, axis: EnvironmentalAxis, text: &WorkshopPreviewText) -> String {
    let format = axis_format(axis, text);
    with_unit(
        format_number(
            f64::from(value) * display_multiplier(axis),
            format.precision,
            false,
        ),
        format.unit,
    )
}

fn format_outward_range(
    range: DisplayRange,
    precision: usize,
    connector: &str,
    unit: &str,
    signed: bool,
) -> String {
    let factor = 10_f64.powi(precision as i32);
    let lower = (range.lower * factor).floor() / factor;
    let upper = (range.upper * factor).ceil() / factor;
    with_unit(
        format!(
            "{} {} {}",
            format_number(lower, precision, signed),
            connector,
            format_number(upper, precision, signed)
        ),
        unit,
    )
}

fn format_number(value: f64, precision: usize, signed: bool) -> String {
    if signed {
        format!("{:+.*}", precision, value)
    } else {
        format!("{:.*}", precision, value)
    }
}

fn with_unit(value: String, unit: &str) -> String {
    if unit.trim().is_empty() {
        value
    } else {
        format!("{value} {unit}")
    }
}

fn confidence_label(analysis_level: u32, text: &WorkshopPreviewText) -> String {
    match analysis_level.min(3) {
        0 => text.confidence_rough.clone(),
        1 => text.confidence_improving.clone(),
        2 => text.confidence_high.clone(),
        _ => text.confidence_exact.clone(),
    }
}

fn axis_label(axis: EnvironmentalAxis, text: &WorkshopPreviewText) -> &str {
    match axis {
        EnvironmentalAxis::Temperature => &text.axes.temperature,
        EnvironmentalAxis::Atmosphere => &text.axes.atmosphere,
        EnvironmentalAxis::Water => &text.axes.water,
        EnvironmentalAxis::Gravity => &text.axes.gravity,
        EnvironmentalAxis::Radiation => &text.axes.radiation,
        EnvironmentalAxis::Biosphere => &text.axes.biosphere,
    }
}

fn axis_format(axis: EnvironmentalAxis, text: &WorkshopPreviewText) -> AxisDisplayFormat<'_> {
    match axis {
        EnvironmentalAxis::Temperature => AxisDisplayFormat {
            unit: &text.units.temperature,
            precision: 1,
        },
        EnvironmentalAxis::Atmosphere => AxisDisplayFormat {
            unit: &text.units.atmosphere,
            precision: 2,
        },
        EnvironmentalAxis::Water => AxisDisplayFormat {
            unit: &text.units.water,
            precision: 0,
        },
        EnvironmentalAxis::Gravity => AxisDisplayFormat {
            unit: &text.units.gravity,
            precision: 2,
        },
        EnvironmentalAxis::Radiation => AxisDisplayFormat {
            unit: &text.units.radiation,
            precision: 2,
        },
        EnvironmentalAxis::Biosphere => AxisDisplayFormat {
            unit: &text.units.biosphere,
            precision: 1,
        },
    }
}

fn change_format(axis: EnvironmentalAxis, text: &WorkshopPreviewText) -> AxisDisplayFormat<'_> {
    match axis {
        EnvironmentalAxis::Water => AxisDisplayFormat {
            unit: &text.units.water_change,
            precision: 1,
        },
        _ => axis_format(axis, text),
    }
}

fn display_multiplier(axis: EnvironmentalAxis) -> f64 {
    if axis == EnvironmentalAxis::Water {
        100.0
    } else {
        1.0
    }
}

fn axis_value(axis: EnvironmentalAxis, planet: &Planet) -> f32 {
    match axis {
        EnvironmentalAxis::Temperature => planet.temperature,
        EnvironmentalAxis::Atmosphere => planet.atmosphere,
        EnvironmentalAxis::Water => planet.water,
        EnvironmentalAxis::Gravity => planet.gravity,
        EnvironmentalAxis::Radiation => planet.radiation,
        EnvironmentalAxis::Biosphere => planet.biosphere,
    }
}

fn buyer_range(axis: EnvironmentalAxis, buyer: &AlienBuyer) -> [f32; 2] {
    match axis {
        EnvironmentalAxis::Temperature => buyer.temp_range,
        EnvironmentalAxis::Atmosphere => buyer.atmo_range,
        EnvironmentalAxis::Water => buyer.water_range,
        EnvironmentalAxis::Gravity => buyer.grav_range,
        EnvironmentalAxis::Radiation => buyer.rad_range,
        EnvironmentalAxis::Biosphere => buyer.bio_range,
    }
}

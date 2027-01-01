//! Reusable recognizers for common legacy combat source method patterns.

use regex::Regex;

pub(crate) fn source_max_health_attack_parameters(body: &str) -> Option<(u32, f32)> {
    let call = crate::parsing::regex_cache::cached_regex(r"\bdealMaxHealth\s*\(").ok()?;
    let divisor_literal = crate::parsing::regex_cache::cached_regex(r"(?is)^\(?\s*(\d+)\s*\)?[lL]?$").ok()?;
    let multiplier_literal = crate::parsing::regex_cache::cached_regex(r"(?is)^\(?\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)\s*[fF]?\s*\)?$").ok()?;
    for matched in call.find_iter(body) {
        let open = matched.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        // The third argument is the max-health divisor in all supported overloads.
        let Some(divisor_expression) = arguments.get(2).map(|value| value.trim()) else { continue; };
        let Some(divisor) = divisor_literal.captures(divisor_expression)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0) else { continue; };
        // A fourth float argument scales the divided max health. A fourth
        // collection argument is the optional damage-classification overload.
        let multiplier = arguments.get(3)
            .and_then(|expression| multiplier_literal.captures(expression.trim()))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0)
            .unwrap_or(1.0);
        return Some((divisor, multiplier));
    }
    None
}

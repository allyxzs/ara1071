//! Minimal JSON helpers (no external crates): parse route objects, escape strings.
use crate::nucleo::{Params, Route};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"fuel_price":6.0,"consumption_km_l":12.0,"routes":[{...}, ...]}.
/// Params are optional (defaults apply); a bare array of routes also works.
pub fn parse_input(input: &str) -> Result<(Vec<Route>, Params), String> {
    let mut params = Params::default();
    if let Some(v) = field_num(input, "fuel_price") {
        params.fuel_price = v;
    }
    if let Some(v) = field_num(input, "consumption_km_l") {
        params.consumption_km_l = v;
    }
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "route") {
                            let stops = field_num(obj, "stops").ok_or("missing stops")?;
                            if stops < 0.0 || stops.fract() != 0.0 {
                                return Err("stops must be a whole number >= 0".into());
                            }
                            out.push(Route {
                                name,
                                distance_km: field_num(obj, "distance_km").ok_or("missing distance_km")?,
                                toll: field_num(obj, "toll").ok_or("missing toll")?,
                                pavement: field_num(obj, "pavement").ok_or("missing pavement")?,
                                stops: stops as u32,
                                minutes: field_num(obj, "minutes").ok_or("missing minutes")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no routes found".into());
    }
    Ok((out, params))
}

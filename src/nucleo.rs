//! Core of ARA 1071 Road Guide: explainable comparison of user-provided routes.
//!
//! Score (0-100, higher is better), relative to the routes being compared:
//! total cost 40 + travel time 30 + pavement quality 20 + fewest stops 10.
//! Total cost = tolls + fuel (distance / consumption * fuel price).

#[derive(Debug, Clone, PartialEq)]
pub struct Params {
    pub fuel_price: f64,       // currency units per litre
    pub consumption_km_l: f64, // kilometres per litre
}

impl Default for Params {
    fn default() -> Self {
        Params { fuel_price: 6.0, consumption_km_l: 12.0 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub distance_km: f64,
    pub toll: f64,
    pub pavement: f64, // 0 (very rough) .. 10 (excellent)
    pub stops: u32,    // planned stops
    pub minutes: f64,  // estimated travel time
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub name: String,
    pub distance_km: f64,
    pub toll: f64,
    pub pavement: f64,
    pub stops: u32,
    pub minutes: f64,
    pub fuel_litres: f64,
    pub fuel_cost: f64,
    pub total_cost: f64,
    pub cost_per_km: f64,
    pub avg_speed_kmh: f64,
    pub cost_points: f64,     // /40
    pub time_points: f64,     // /30
    pub pavement_points: f64, // /20
    pub stops_points: f64,    // /10
    pub score: f64,           // /100
    pub cheapest: bool,
    pub fastest: bool,
    pub best_pavement: bool,
    pub warnings: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub params: Params,
    pub recommended: String,
    pub cheapest: String,
    pub fastest: String,
    pub best_pavement: String,
    pub caveats: Vec<&'static str>,
    pub ranking: Vec<Scored>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn fuel_litres(r: &Route, p: &Params) -> f64 {
    r.distance_km / p.consumption_km_l
}

pub fn total_cost(r: &Route, p: &Params) -> f64 {
    round2(r.toll + fuel_litres(r, p) * p.fuel_price)
}

pub fn warnings_for(r: &Route) -> Vec<&'static str> {
    let mut w = Vec::new();
    if r.pavement < 5.0 {
        w.push("rough_pavement");
    }
    if r.minutes >= 240.0 && r.stops == 0 {
        w.push("no_rest_stop");
    }
    if r.minutes >= 360.0 {
        w.push("long_drive_rest");
    }
    if r.distance_km / (r.minutes / 60.0) > 110.0 {
        w.push("check_speed_limits");
    }
    w
}

pub fn compare(routes: &[Route], params: &Params) -> Result<Summary, String> {
    if routes.is_empty() {
        return Err("no routes".into());
    }
    if params.fuel_price < 0.0 {
        return Err("fuel_price must be >= 0".into());
    }
    if params.consumption_km_l <= 0.0 {
        return Err("consumption_km_l must be > 0".into());
    }
    for r in routes {
        if r.name.trim().is_empty() {
            return Err("route without name".into());
        }
        if r.distance_km <= 0.0 {
            return Err(format!("distance_km must be > 0 in {}", r.name));
        }
        if r.toll < 0.0 {
            return Err(format!("toll must be >= 0 in {}", r.name));
        }
        if !(0.0..=10.0).contains(&r.pavement) {
            return Err(format!("pavement out of 0..10 in {}", r.name));
        }
        if r.minutes <= 0.0 {
            return Err(format!("minutes must be > 0 in {}", r.name));
        }
    }
    let min_cost = routes.iter().map(|r| total_cost(r, params)).fold(f64::INFINITY, f64::min);
    let min_minutes = routes.iter().map(|r| r.minutes).fold(f64::INFINITY, f64::min);
    let min_stops = routes.iter().map(|r| r.stops).min().unwrap_or(0);
    let max_pavement = routes.iter().map(|r| r.pavement).fold(f64::NEG_INFINITY, f64::max);

    let mut ranking: Vec<Scored> = routes
        .iter()
        .map(|r| {
            let litres = fuel_litres(r, params);
            let fuel = round2(litres * params.fuel_price);
            let total = total_cost(r, params);
            // A zero-cost route (free fuel, no toll) takes the full cost points.
            let cost_points = if total <= 0.0 { 40.0 } else { round2(40.0 * min_cost / total) };
            let time_points = round2(30.0 * min_minutes / r.minutes);
            let pavement_points = round2(20.0 * r.pavement / 10.0);
            let stops_points = round2(10.0 * (min_stops as f64 + 1.0) / (r.stops as f64 + 1.0));
            Scored {
                name: r.name.clone(),
                distance_km: r.distance_km,
                toll: r.toll,
                pavement: r.pavement,
                stops: r.stops,
                minutes: r.minutes,
                fuel_litres: round2(litres),
                fuel_cost: fuel,
                total_cost: total,
                cost_per_km: round2(total / r.distance_km),
                avg_speed_kmh: round2(r.distance_km / (r.minutes / 60.0)),
                cost_points,
                time_points,
                pavement_points,
                stops_points,
                score: round2(cost_points + time_points + pavement_points + stops_points),
                cheapest: (total - min_cost).abs() < 0.005,
                fastest: (r.minutes - min_minutes).abs() < 0.005,
                best_pavement: (r.pavement - max_pavement).abs() < 0.005,
                warnings: warnings_for(r),
            }
        })
        .collect();
    ranking.sort_by(|a, b| {
        b.score.partial_cmp(&a.score).unwrap().then(a.total_cost.partial_cmp(&b.total_cost).unwrap())
    });
    let cheapest = ranking.iter().find(|s| s.cheapest).unwrap().name.clone();
    let fastest = ranking.iter().find(|s| s.fastest).unwrap().name.clone();
    let best_pavement = ranking.iter().find(|s| s.best_pavement).unwrap().name.clone();
    Ok(Summary {
        count: ranking.len(),
        params: params.clone(),
        recommended: ranking[0].name.clone(),
        cheapest,
        fastest,
        best_pavement,
        caveats: vec!["check_official", "tolls_change", "weather_and_works"],
        ranking,
    })
}

/// Deterministic offline demo: fictional routes, fixed reference date 2026-12-17.
pub fn demo_routes() -> Vec<Route> {
    vec![
        Route { name: "Coastal Highway".into(), distance_km: 420.0, toll: 48.0, pavement: 8.5, stops: 3, minutes: 330.0 },
        Route { name: "Highland Pass".into(), distance_km: 365.0, toll: 12.0, pavement: 6.0, stops: 2, minutes: 360.0 },
        Route { name: "River Valley Road".into(), distance_km: 390.0, toll: 30.0, pavement: 9.2, stops: 4, minutes: 315.0 },
        Route { name: "Old Town Shortcut".into(), distance_km: 340.0, toll: 0.0, pavement: 4.0, stops: 1, minutes: 430.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let warn: Vec<String> = a.warnings.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"route\":\"{}\",\"distance_km\":{},\"toll\":{},\"pavement\":{},\"stops\":{},\"minutes\":{},\"fuel_litres\":{},\"fuel_cost\":{},\"total_cost\":{},\"cost_per_km\":{},\"avg_speed_kmh\":{},\"cost_points\":{},\"time_points\":{},\"pavement_points\":{},\"stops_points\":{},\"score\":{},\"cheapest\":{},\"fastest\":{},\"best_pavement\":{},\"warnings\":[{}]}}",
                crate::json::escape(&a.name), a.distance_km, a.toll, a.pavement, a.stops,
                a.minutes, a.fuel_litres, a.fuel_cost, a.total_cost, a.cost_per_km,
                a.avg_speed_kmh, a.cost_points, a.time_points, a.pavement_points,
                a.stops_points, a.score, a.cheapest, a.fastest, a.best_pavement, warn.join(",")
            )
        })
        .collect();
    let caveats: Vec<String> = s.caveats.iter().map(|x| format!("\"{}\"", x)).collect();
    format!(
        "{{\"agent\":\"ara1071\",\"date\":\"2026-12-17\",\"count\":{},\"fuel_price\":{},\"consumption_km_l\":{},\"recommended\":\"{}\",\"cheapest\":\"{}\",\"fastest\":\"{}\",\"best_pavement\":\"{}\",\"caveats\":[{}],\"ranking\":[{}]}}",
        s.count, s.params.fuel_price, s.params.consumption_km_l,
        crate::json::escape(&s.recommended), crate::json::escape(&s.cheapest),
        crate::json::escape(&s.fastest), crate::json::escape(&s.best_pavement),
        caveats.join(","), items.join(",")
    )
}

use ara1071::grafico::chart_svg;
use ara1071::json::parse_input;
use ara1071::nucleo::{compare, demo_routes, summary_json, total_cost, warnings_for, Params, Route};
use ara1071::web::PAGE;

fn route(name: &str, km: f64, toll: f64, pav: f64, stops: u32, min: f64) -> Route {
    Route { name: name.into(), distance_km: km, toll, pavement: pav, stops, minutes: min }
}

#[test]
fn demo_ranking_and_recommendation() {
    let s = compare(&demo_routes(), &Params::default()).unwrap();
    assert_eq!(s.count, 4);
    assert_eq!(s.recommended, "River Valley Road");
    assert_eq!(s.cheapest, "Old Town Shortcut");
    assert_eq!(s.fastest, "River Valley Road");
    assert_eq!(s.best_pavement, "River Valley Road");
    assert!((s.ranking[0].score - 82.62).abs() < 0.001);
    assert!(s.ranking[0].score > s.ranking[3].score);
    assert!(s.caveats.contains(&"check_official"));
}

#[test]
fn total_cost_is_toll_plus_fuel() {
    let r = route("x", 390.0, 30.0, 9.2, 4, 315.0);
    // 390/12 = 32.5 litres * 6.0 = 195 fuel + 30 toll = 225
    assert_eq!(total_cost(&r, &Params::default()), 225.0);
    // Doubling the fuel price raises the total, toll unchanged.
    let dear = Params { fuel_price: 12.0, consumption_km_l: 12.0 };
    assert_eq!(total_cost(&r, &dear), 420.0);
}

#[test]
fn score_components_are_explainable_and_sum() {
    let s = compare(&demo_routes(), &Params::default()).unwrap();
    for a in &s.ranking {
        let sum = a.cost_points + a.time_points + a.pavement_points + a.stops_points;
        assert!((sum - a.score).abs() < 0.011, "{}: {sum} vs {}", a.name, a.score);
        assert!(a.cost_points <= 40.0 && a.time_points <= 30.0);
        assert!(a.pavement_points <= 20.0 && a.stops_points <= 10.0);
    }
    // Cheapest route takes full cost points; fastest full time points.
    let cheap = s.ranking.iter().find(|a| a.cheapest).unwrap();
    assert_eq!(cheap.cost_points, 40.0);
    let fast = s.ranking.iter().find(|a| a.fastest).unwrap();
    assert_eq!(fast.time_points, 30.0);
}

#[test]
fn warnings() {
    assert!(warnings_for(&route("a", 340.0, 0.0, 4.0, 1, 430.0)).contains(&"rough_pavement"));
    assert!(warnings_for(&route("b", 500.0, 0.0, 9.0, 0, 300.0)).contains(&"no_rest_stop"));
    assert!(warnings_for(&route("c", 600.0, 0.0, 9.0, 3, 300.0)).contains(&"check_speed_limits"));
    assert!(warnings_for(&route("d", 200.0, 10.0, 9.0, 1, 150.0)).is_empty());
}

#[test]
fn errors() {
    assert!(compare(&[], &Params::default()).is_err());
    assert!(compare(&[route("x", 0.0, 0.0, 5.0, 0, 60.0)], &Params::default()).is_err());
    assert!(compare(&[route("x", 100.0, -1.0, 5.0, 0, 60.0)], &Params::default()).is_err());
    assert!(compare(&[route("x", 100.0, 0.0, 11.0, 0, 60.0)], &Params::default()).is_err());
    assert!(compare(&[route("x", 100.0, 0.0, 5.0, 0, 0.0)], &Params::default()).is_err());
    assert!(compare(&demo_routes(), &Params { fuel_price: 6.0, consumption_km_l: 0.0 }).is_err());
    assert!(parse_input("{}").is_err());
    assert!(parse_input("{\"routes\":[{\"route\":\"x\",\"distance_km\":1,\"toll\":0,\"pavement\":5,\"stops\":1.5,\"minutes\":60}]}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/rotas.json").unwrap();
    let (routes, params) = parse_input(&raw).unwrap();
    assert_eq!(routes.len(), 4);
    assert_eq!(params.fuel_price, 6.0);
    let s = compare(&routes, &params).unwrap();
    assert!(summary_json(&s).contains("\"recommended\":\"River Valley Road\""));
    assert!(summary_json(&s).contains("\"total_cost\":225"));
}

#[test]
fn chart_deterministic() {
    let a = chart_svg(&demo_routes(), &Params::default());
    assert_eq!(a, chart_svg(&demo_routes(), &Params::default()));
    assert!(a.contains("River Valley Road"));
    assert!(a.contains("#ffb340"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1071-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "/api/compare", "#ffb340"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every i18n key must exist exactly once per language (en/pt/es).
    for key in ["title", "subtitle", "formtitle", "formhint", "fuelprice", "consumption",
                "addroute", "compare", "comparator", "recommended", "cheapest", "fastest",
                "bestpavement", "score", "totalcost", "fuelcost", "toll", "distance",
                "pavement", "stops", "minutes", "route", "remove", "costpts", "timepts",
                "pavpts", "stoppts", "perkm", "avgspeed", "litres", "warnings",
                "nowarnings", "caveats", "limits", "ok", "err", "rough_pavement",
                "no_rest_stop", "long_drive_rest", "check_speed_limits", "check_official",
                "tolls_change", "weather_and_works"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif",
                     "assets/print.png", "assets/grafico.svg", "127.0.0.1:10710"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}

use ara1071::grafico::chart_svg;
use ara1071::json::parse_input;
use ara1071::nucleo::{compare, demo_routes, summary_json, Params, Summary};
use ara1071::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let (title, rec, cheap, fast) = match lang {
        "pt" => ("ARA 1071 — Guia de Estradas (demo, 2026-12-17)", "Recomendada", "mais barata", "mais rápida"),
        "es" => ("ARA 1071 — Guía de Carreteras (demo, 2026-12-17)", "Recomendada", "más barata", "más rápida"),
        _ => ("ARA 1071 — Road Guide (demo, 2026-12-17)", "Recommended", "cheapest", "fastest"),
    };
    println!("{}", title);
    for a in &s.ranking {
        println!(
            "- {:<20} score {:>6.2} total {:>7.2} (toll {:.2} + fuel {:.2}) {} km · {:.0} min · pavement {:.1} · {} stops{}",
            a.name, a.score, a.total_cost, a.toll, a.fuel_cost, a.distance_km, a.minutes,
            a.pavement, a.stops,
            if a.warnings.is_empty() { String::new() } else { format!(" · warnings: {}", a.warnings.join(", ")) }
        );
    }
    println!("{}: {} · {} {} · {} {}", rec, s.recommended, cheap, s.cheapest, fast, s.fastest);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:10710").expect("bind 127.0.0.1:10710");
    println!("ARA 1071 Road Guide at http://127.0.0.1:10710");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1071\",\"porta\":10710}");
        } else if first.starts_with("GET /api/demo") {
            let s = compare(&demo_routes(), &Params::default()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/compare") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body).and_then(|(r, p)| compare(&r, &p)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1071 1.0.0"),
        "demo" => show(&compare(&demo_routes(), &Params::default()).unwrap(), lang),
        "compare" | "comparar" => {
            let path = args.get(1).expect("usage: ara1071 compare exemplo/rotas.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let (routes, params) = parse_input(&raw).expect("parse routes");
            show(&compare(&routes, &params).expect("compare"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_routes(), &Params::default())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | compare <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}

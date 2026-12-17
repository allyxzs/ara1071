use crate::nucleo::{compare, Params, Route};

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Score bars per route (amber), deterministic byte-for-byte.
pub fn chart_svg(routes: &[Route], params: &Params) -> String {
    let s = compare(routes, params).expect("demo routes are valid");
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Route score comparison\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#171006\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#fff6e5\">ARA 1071 — Route score (0-100, higher is better)</text>\n");
    // dashed road centre line motif
    for i in 0..14 {
        out.push_str(&format!("<rect x=\"{}\" y=\"66\" width=\"34\" height=\"5\" rx=\"2\" fill=\"#ffb340\" opacity=\"0.55\"/>", 40 + i * 58));
    }
    out.push('\n');
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 96 + i * 82;
        let w = a.score / 100.0 * 460.0;
        let color = if i == 0 { "#ffb340" } else { "#8a6a35" };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#ffe3b3\">{}</text>",
            y + 22, xml(&a.name)
        ));
        out.push_str(&format!(
            "<rect x=\"260\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, color
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2} · total {:.2}</text>\n",
            272.0 + w, y + 22, a.score, a.total_cost
        ));
    }
    out.push_str(&format!(
        "<text x=\"40\" y=\"438\" font-family=\"monospace\" font-size=\"15\" fill=\"#d9b77c\">Recommended: {} · cheapest: {} · fastest: {}</text>\n",
        xml(&s.recommended), xml(&s.cheapest), xml(&s.fastest)
    ));
    out.push_str("</svg>\n");
    out
}

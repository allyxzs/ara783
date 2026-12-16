//! grafico.svg gerado pelo próprio código: a geladeira do turno da demo,
//! com os potes finais nas prateleiras e o placar na porta. Determinístico
//! byte a byte.

use crate::exemplo::resultado_demo;
use crate::nucleo::{fmt_pct, Resultado};

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    grafico_de(&resultado_demo())
}

pub fn grafico_de(r: &Resultado) -> String {
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"860\" height=\"520\" viewBox=\"0 0 860 520\">\n");
    // parede de azulejos da cozinha
    svg.push_str("<rect width=\"860\" height=\"520\" fill=\"#dce8dd\"/>\n");
    for x in (0..860).step_by(43) {
        svg.push_str(&format!(
            "<line x1=\"{x}\" y1=\"0\" x2=\"{x}\" y2=\"440\" stroke=\"#b9cfbc\" stroke-width=\"2\"/>\n"
        ));
    }
    for y in (0..440).step_by(43) {
        svg.push_str(&format!(
            "<line x1=\"0\" y1=\"{y}\" x2=\"860\" y2=\"{y}\" stroke=\"#b9cfbc\" stroke-width=\"2\"/>\n"
        ));
    }
    svg.push_str("<rect y=\"440\" width=\"860\" height=\"80\" fill=\"#8a7a63\"/>\n");
    // corpo da geladeira industrial (inox)
    svg.push_str("<rect x=\"70\" y=\"40\" width=\"470\" height=\"420\" rx=\"14\" fill=\"#c7ced1\" stroke=\"#6e7a7e\" stroke-width=\"3\"/>\n");
    svg.push_str("<rect x=\"92\" y=\"62\" width=\"426\" height=\"376\" fill=\"#eef4f2\" stroke=\"#9db3ac\" stroke-width=\"2\"/>\n");
    // prateleiras de grade
    for i in 0..3 {
        let y = 176 + i * 104;
        svg.push_str(&format!(
            "<rect x=\"92\" y=\"{y}\" width=\"426\" height=\"7\" fill=\"#8fa8a0\"/>\n"
        ));
        for x in (100..510).step_by(26) {
            svg.push_str(&format!(
                "<line x1=\"{x}\" y1=\"{}\" x2=\"{x}\" y2=\"{y}\" stroke=\"#c3d4cd\" stroke-width=\"3\"/>\n",
                y - 16
            ));
        }
    }
    // potes finais, dois por prateleira
    let cores = ["#d97b29", "#5b8a72", "#b3392e", "#c9a227"];
    for (i, e) in r.entradas.iter().take(6).enumerate() {
        let coluna = i % 2;
        let linha = i / 2;
        let x = 118 + coluna * 212;
        let base = 176 + linha * 104;
        let cor = cores[i % cores.len()];
        // pote translúcido com tampa
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"{}\" width=\"172\" height=\"72\" rx=\"8\" fill=\"#ffffff\" fill-opacity=\"0.72\" stroke=\"#7d948c\" stroke-width=\"2\"/>\n",
            base - 72
        ));
        svg.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"184\" height=\"14\" rx=\"5\" fill=\"{cor}\" stroke=\"#5d4a2a\"/>\n",
            x - 6,
            base - 86
        ));
        // conteúdo
        svg.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"156\" height=\"34\" rx=\"6\" fill=\"{cor}\" fill-opacity=\"0.45\"/>\n",
            x + 8,
            base - 42
        ));
        // etiqueta de fita crepe
        svg.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"150\" height=\"34\" fill=\"#f3e5c3\" stroke=\"#c9b078\" transform=\"rotate(-1.5 {} {})\"/>\n",
            x + 11,
            base - 66,
            x + 86,
            base - 49
        ));
        let nome = e.tabelas.join("+");
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Courier New, monospace\" font-size=\"15\" font-weight=\"bold\" fill=\"#33302a\">{}</text>\n",
            x + 20,
            base - 50,
            escapar(&nome)
        ));
        let validade = match e.estado {
            "fresco" => format!("válido · idade {}s", e.idade),
            "vencendo" => format!("VENCENDO · idade {}s", e.idade),
            _ => format!("VENCIDO · idade {}s", e.idade),
        };
        let cor_val = if e.estado == "fresco" { "#2e6b46" } else { "#b3392e" };
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Courier New, monospace\" font-size=\"12.5\" fill=\"{cor_val}\">{}</text>\n",
            x + 20,
            base - 36,
            escapar(&validade)
        ));
        if e.estado == "vencido" {
            svg.push_str(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"15\" fill=\"#b3392e\" stroke=\"#fdfaf2\" stroke-width=\"2\"/>\n<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"16\" fill=\"#fdfaf2\">!</text>\n",
                x + 164,
                base - 80,
                x + 164,
                base - 74
            ));
        }
    }
    // termômetro na lateral interna
    svg.push_str("<rect x=\"496\" y=\"84\" width=\"12\" height=\"150\" rx=\"6\" fill=\"#fdfaf2\" stroke=\"#6e7a7e\"/>\n");
    svg.push_str("<rect x=\"499\" y=\"170\" width=\"6\" height=\"61\" fill=\"#3d7ea6\"/>\n");
    svg.push_str("<circle cx=\"502\" cy=\"242\" r=\"11\" fill=\"#3d7ea6\" stroke=\"#6e7a7e\"/>\n");
    svg.push_str("<text x=\"502\" y=\"72\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"14\" fill=\"#33566e\">3°C</text>\n");
    // porta aberta à direita, com o placar do turno na prancheta
    svg.push_str("<rect x=\"566\" y=\"40\" width=\"252\" height=\"420\" rx=\"14\" fill=\"#b4bec2\" stroke=\"#6e7a7e\" stroke-width=\"3\"/>\n");
    svg.push_str("<rect x=\"592\" y=\"70\" width=\"200\" height=\"330\" fill=\"#f7efdc\" stroke=\"#a68d5f\" stroke-width=\"2\"/>\n");
    svg.push_str("<rect x=\"660\" y=\"54\" width=\"64\" height=\"26\" rx=\"6\" fill=\"#8a7a63\" stroke=\"#5d4f38\"/>\n");
    svg.push_str("<text x=\"692\" y=\"112\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"19\" fill=\"#33302a\">ARA 783</text>\n");
    svg.push_str("<text x=\"692\" y=\"136\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"15\" fill=\"#5d4f38\">Cache de Consultas</text>\n");
    let linhas = [
        (format!("consultas: {}", r.consultas), "#33302a"),
        (format!("hits frescos: {}", r.hits), "#2e6b46"),
        (format!("stale servido: {}", r.stale), "#b06a1b"),
        (format!("misses: {}", r.misses), "#b3392e"),
        (format!("hit rate: {}%", fmt_pct(r.hit_rate() * 100.0)), "#33566e"),
        (format!("invalidações: {}", r.invalidacoes), "#33302a"),
        (format!("despejos LRU: {}", r.eviccoes), "#33302a"),
        (
            format!("economia: {} ms ({}%)", r.economia_ms(), fmt_pct(r.economia_pct())),
            "#2e6b46",
        ),
    ];
    for (i, (linha, cor)) in linhas.iter().enumerate() {
        let y = 176 + i * 30;
        svg.push_str(&format!(
            "<line x1=\"612\" y1=\"{}\" x2=\"772\" y2=\"{}\" stroke=\"#d8c9a3\"/>\n",
            y + 7,
            y + 7
        ));
        svg.push_str(&format!(
            "<text x=\"616\" y=\"{y}\" font-family=\"Courier New, monospace\" font-size=\"15.5\" fill=\"{cor}\">{}</text>\n",
            escapar(linha)
        ));
    }
    svg.push_str("<text x=\"70\" y=\"496\" font-family=\"Georgia, serif\" font-size=\"17\" fill=\"#f7efdc\">reaproveitar sem dado velho — pote etiquetado, validade respeitada</text>\n");
    svg.push_str("</svg>\n");
    svg
}

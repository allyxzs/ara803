//! Piano-roll da composição demo em SVG, gerado pelo próprio código.

use crate::nucleo::{demo, nome_nota, PPQ};

pub fn grafico_svg() -> String {
    let c = demo();
    let (largura, altura) = (820, 420);
    let (x0, x1, y0, y1) = (64.0f64, 796.0f64, 84.0f64, 356.0f64);
    let total_ticks = (c.compassos * 4 * PPQ) as f64;
    let notas: Vec<u8> = c.eventos.iter().filter(|e| e.canal != 9).map(|e| e.nota).collect();
    let (min_n, max_n) = (*notas.iter().min().unwrap() as f64, *notas.iter().max().unwrap() as f64);
    let x = |tick: u32| x0 + tick as f64 / total_ticks * (x1 - x0);
    let y = |nota: u8| y1 - (nota as f64 - min_n) / (max_n - min_n + 1.0) * (y1 - y0);
    let alt_linha = (y1 - y0) / (max_n - min_n + 1.0);
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">\n"));
    svg.push_str(&format!("<rect width=\"{largura}\" height=\"{altura}\" fill=\"#241a12\"/>\n"));
    svg.push_str("<text x=\"64\" y=\"40\" font-family=\"monospace\" font-size=\"21\" fill=\"#f2e3c2\">ARA 803 · Música Generativa — piano-roll da demo</text>\n");
    svg.push_str(&format!(
        "<text x=\"64\" y=\"64\" font-family=\"monospace\" font-size=\"14\" fill=\"#c9a86a\">tom {} · semente {} · {} BPM · {} compassos · {} ({} eventos)</text>\n",
        c.tom, c.semente, c.bpm, c.compassos, c.progressao, c.eventos.len()));
    // linhas de compasso + nome do acorde
    for compasso in 0..=c.compassos {
        let bx = x(compasso * 4 * PPQ);
        svg.push_str(&format!(
            "<line x1=\"{bx:.1}\" y1=\"{y0}\" x2=\"{bx:.1}\" y2=\"{y1}\" stroke=\"#4a3826\"/>\n"));
        if compasso < c.compassos {
            let acorde = &c.acordes[(compasso as usize) % c.acordes.len()];
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#e8b34b\">{} ({})</text>\n",
                bx + 6.0, y0 - 6.0, acorde.nome, acorde.grau));
        }
    }
    // rótulos de altura extremos
    svg.push_str(&format!(
        "<text x=\"8\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#c9a86a\">{}</text>\n",
        y(max_n as u8) + 10.0, nome_nota(max_n as u8)));
    svg.push_str(&format!(
        "<text x=\"8\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#c9a86a\">{}</text>\n",
        y(min_n as u8) + 4.0, nome_nota(min_n as u8)));
    for e in c.eventos.iter().filter(|e| e.canal != 9) {
        let cor = match e.tipo {
            "melodia" => "#e8b34b",
            "acorde" => "#7a5c3e",
            _ => "#2e7d6b",
        };
        let w = (x(e.inicio + e.duracao) - x(e.inicio)).max(3.0);
        svg.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"{cor}\"/>\n",
            x(e.inicio), y(e.nota) - alt_linha * 0.8, (alt_linha * 0.8).max(3.0)));
    }
    svg.push_str(&format!(
        "<text x=\"64\" y=\"392\" font-family=\"monospace\" font-size=\"14\" fill=\"#c9a86a\">amarelo: melodia ({} notas) · marrom: acordes · verde: baixo · bateria fora do rolo ({} golpes)</text>\n",
        c.contar("melodia"), c.contar("bateria")));
    svg.push_str("</svg>\n");
    svg
}

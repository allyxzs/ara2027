//! Deterministic score chart SVG for ARA 2027.
use crate::nucleo::{avaliar, clamp, demo_itens, Resultado};

pub fn grafico_svg(resultados: Option<&[Resultado]>) -> String {
    let demo;
    let resultados: &[Resultado] = match resultados {
        Some(r) => r,
        None => {
            demo = avaliar(&demo_itens());
            // leak is avoided by rendering inside this scope via helper below
            return render(&demo);
        }
    };
    render(resultados)
}

fn render(resultados: &[Resultado]) -> String {
    let height = 64 + resultados.len() * 44;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 {}\" font-family=\"sans-serif\">\n",
        height
    );
    s += &format!("<rect width=\"720\" height=\"{}\" fill=\"#0b1020\"/>\n", height);
    s += "<text x=\"24\" y=\"34\" fill=\"#e8eefc\" font-size=\"19\" font-weight=\"bold\">ARA 2027 — score by item</text>\n";
    for (i, r) in resultados.iter().enumerate() {
        let y = 56 + i * 44;
        let width = clamp(r.score) * 4.2;
        let nome = r.nome.replace('&', "&amp;").replace('<', "&lt;");
        s += &format!("<text x=\"24\" y=\"{}\" fill=\"#a8b6d4\" font-size=\"14\">{}</text>\n", y + 16, nome);
        s += &format!(
            "<rect x=\"210\" y=\"{}\" width=\"{:.1}\" height=\"20\" rx=\"6\" fill=\"#2dd4bf\"/>\n",
            y, width
        );
        s += &format!(
            "<text x=\"{:.1}\" y=\"{}\" fill=\"#e8eefc\" font-size=\"14\">{:.1}</text>\n",
            218.0 + width,
            y + 16,
            r.score
        );
    }
    s += "</svg>\n";
    s
}

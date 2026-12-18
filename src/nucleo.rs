//! Core logic for ARA 2027 — Airport Ground Robot Planner (no external crates).
use crate::json::{escapar, Valor};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Resultado {
    pub nome: String,
    pub score: f64,
    pub band: &'static str,
    pub primary: f64,
    pub secondary: f64,
    pub note: &'static str,
}

pub fn clamp(v: f64) -> f64 {
    v.max(0.0).min(100.0)
}
pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
pub fn band(score: f64) -> &'static str {
    if score >= 80.0 {
        "good"
    } else if score >= 60.0 {
        "watch"
    } else if score >= 40.0 {
        "alert"
    } else {
        "critical"
    }
}
pub fn num(item: &Valor, chave: &str) -> f64 {
    item.get(chave).map(|v| v.numero()).unwrap_or(0.0)
}
pub fn resultado(item: &Valor, score: f64, primary: f64, secondary: f64, note: &'static str) -> Resultado {
    let score = round2(clamp(score));
    Resultado {
        nome: item.get("name").map(|v| v.texto().to_string()).unwrap_or_else(|| "?".into()),
        score,
        band: band(score),
        primary,
        secondary,
        note,
    }
}

/// ETA from lane distance and robot speed plus bag loading time; slack is the
/// deadline margin and drives the task score.
pub fn avaliar(itens: &[Valor]) -> Vec<Resultado> {
    itens.iter().map(|it| {
        let bags = num(it, "bags");
        let distance = num(it, "distance_m");
        let speed = num(it, "speed_kmh");
        let deadline = num(it, "deadline_min");
        let travel = if speed > 0.0 { distance / (speed * 1000.0 / 60.0) } else { 0.0 };
        let eta = travel + bags * 0.15;
        let slack = deadline - eta;
        let mut score = clamp(70.0 + slack * 3.0 - bags * 0.05);
        let note = if slack < 0.0 { score = score.min(35.0); "will miss deadline: add a robot" }
            else if slack < 3.0 { "tight: dispatch now" }
            else { "comfortable margin" };
        resultado(it, score, round2(eta), round2(slack), note)
    }).collect()
}

fn item(nome: &str, campos: &[(&str, f64)]) -> Valor {
    let mut mapa = BTreeMap::new();
    mapa.insert("name".to_string(), Valor::Texto(nome.to_string()));
    for (k, v) in campos {
        mapa.insert(k.to_string(), Valor::Num(*v));
    }
    Valor::Objeto(mapa)
}

pub fn demo_itens() -> Vec<Valor> {
    vec![
    item("Flight 104 bags", &[("bags", 86.0), ("distance_m", 1400.0), ("speed_kmh", 18.0), ("deadline_min", 22.0)]),
    item("Tow stand 12", &[("bags", 0.0), ("distance_m", 900.0), ("speed_kmh", 8.0), ("deadline_min", 15.0)]),
    item("Flight 220 bags", &[("bags", 140.0), ("distance_m", 2100.0), ("speed_kmh", 16.0), ("deadline_min", 24.0)]),
    item("Guidance gate 7", &[("bags", 0.0), ("distance_m", 600.0), ("speed_kmh", 12.0), ("deadline_min", 10.0)]),
    item("Flight 318 bags", &[("bags", 64.0), ("distance_m", 1800.0), ("speed_kmh", 20.0), ("deadline_min", 16.0)])
    ]
}

pub fn resumir(resultados: &[Resultado]) -> (usize, f64, usize, String) {
    let count = resultados.len();
    if count == 0 {
        return (0, 0.0, 0, "-".to_string());
    }
    let avg = round2(resultados.iter().map(|r| r.score).sum::<f64>() / count as f64);
    let alerts = resultados.iter().filter(|r| r.band == "alert" || r.band == "critical").count();
    let worst = resultados
        .iter()
        .min_by(|x, y| x.score.partial_cmp(&y.score).unwrap())
        .map(|r| r.nome.clone())
        .unwrap_or_else(|| "-".into());
    (count, avg, alerts, worst)
}

pub fn payload_json(itens: &[Valor]) -> String {
    let resultados = avaliar(itens);
    let (count, avg, alerts, worst) = resumir(&resultados);
    let items: Vec<String> = resultados
        .iter()
        .map(|r| {
            format!(
                "{{\"name\":\"{}\",\"score\":{},\"band\":\"{}\",\"primary\":{},\"secondary\":{},\"note\":\"{}\"}}",
                escapar(&r.nome), r.score, r.band, r.primary, r.secondary, escapar(r.note)
            )
        })
        .collect();
    format!(
        "{{\"items\":[{}],\"summary\":{{\"count\":{},\"avg_score\":{},\"alerts\":{},\"worst\":\"{}\"}}}}",
        items.join(","), count, avg, alerts, escapar(&worst)
    )
}

pub fn demo_texto() -> String {
    let resultados = avaliar(&demo_itens());
    let (count, avg, alerts, worst) = resumir(&resultados);
    let mut linhas = vec![format!("ARA 2027 — Airport Ground Robot Planner (demo, 2026-12-18)")];
    for r in &resultados {
        linhas.push(format!(
            "- {:<18} score {:6.1}  {:<8} eta (min) {:7.1}  slack (min) {:7.1}  {}",
            r.nome, r.score, r.band, r.primary, r.secondary, r.note
        ));
    }
    linhas.push(format!("{} items · avg score {:.1} · {} alerts · worst {}", count, avg, alerts, worst));
    linhas.join("\n")
}

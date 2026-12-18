//! Local JSON API + trilingual dashboard for ARA 2027, 127.0.0.1 only.
use crate::json::{analisar, Valor};
use crate::nucleo::{demo_itens, payload_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 20270;
pub const PAGINA: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2027 — Airport Ground Robot Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#2dd4bf33,transparent),#070b16;color:#e8eefc}
.wrap{max-width:1120px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(24px,4vw,40px);margin:4px 0} .sub{color:#a8b6d4;max-width:640px;margin:0}
.pill{background:#ffffff14;border:1px solid #2dd4bf66;border-radius:999px;padding:5px 12px;color:#2dd4bf;font-weight:700;font-size:13px}
.langs{display:flex;gap:6px;flex-wrap:wrap} .langs button,.btn{background:#ffffff10;color:#e8eefc;border:1px solid #ffffff2a;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:650}
.langs button.on{background:#2dd4bf;color:#08111f;border-color:#2dd4bf}
.hero{width:100%;height:auto;background:linear-gradient(160deg,#ffffff12,#ffffff05);border:1px solid #ffffff1f;border-radius:22px;padding:10px;margin:18px 0;backdrop-filter:blur(8px)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-bottom:16px}
.stat,.card{background:linear-gradient(165deg,#ffffff14,#ffffff06);border:1px solid #ffffff1f;border-radius:18px;padding:16px;backdrop-filter:blur(8px)}
.stat b{font-size:34px;color:#2dd4bf;display:block} .stat span,.card small{color:#9fb0cf}
.controls{display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin:6px 0 16px} input[type=range]{accent-color:#2dd4bf}
.grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}
@media(max-width:720px){.grid{grid-template-columns:1fr}}
.card h3{margin:0 0 6px;font-size:18px;overflow-wrap:anywhere} .score{font-size:40px;font-weight:800;color:#2dd4bf}
.band{float:right;border-radius:999px;padding:4px 11px;font-size:12px;font-weight:750;background:#2dd4bf2b;color:#2dd4bf;border:1px solid #2dd4bf77}
.bar{height:9px;background:#ffffff17;border-radius:99px;overflow:hidden;margin:10px 0} .bar i{display:block;height:100%;background:linear-gradient(90deg,#2dd4bf,#ffffff);border-radius:99px}
.nums{display:flex;flex-wrap:wrap;gap:16px} .nums b{font-size:20px} footer{color:#7d8cab;margin-top:22px;font-size:13px}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 2027 · 127.0.0.1:20270</span><h1 id="t-title"></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<svg viewBox="0 0 640 170" class="hero" aria-hidden="true"><path d="M-40 170 L120 0" stroke="#475569" stroke-width="4" stroke-dasharray="14 10"/><path d="M80 170 L240 0" stroke="#2dd4bf" stroke-width="4" stroke-dasharray="14 10"/><path d="M200 170 L360 0" stroke="#475569" stroke-width="4" stroke-dasharray="14 10"/><path d="M320 170 L480 0" stroke="#2dd4bf" stroke-width="4" stroke-dasharray="14 10"/><path d="M440 170 L600 0" stroke="#475569" stroke-width="4" stroke-dasharray="14 10"/><path d="M560 170 L720 0" stroke="#2dd4bf" stroke-width="4" stroke-dasharray="14 10"/><path d="M680 170 L840 0" stroke="#475569" stroke-width="4" stroke-dasharray="14 10"/><rect x="288" y="66" width="64" height="30" rx="8" fill="#2dd4bf"/><circle cx="304" cy="100" r="8" fill="#0b1020"/><circle cx="338" cy="100" r="8" fill="#0b1020"/><path d="M470 30 l60 26 -60 26 14-26z" fill="#e2e8f0"/></svg>
<section class="stats">
<div class="stat"><b id="s-count">–</b><span id="t-items"></span></div>
<div class="stat"><b id="s-avg">–</b><span id="t-avg"></span></div>
<div class="stat"><b id="s-alerts">–</b><span id="t-alerts"></span></div>
</section>
<div class="controls"><button class="btn" id="run"></button>
<label><span id="t-threshold"></span> <input type="range" id="thr" min="0" max="100" value="0"> <b id="thrval">0</b></label>
<button class="btn" id="sortbtn"></button><span id="shown"></span></div>
<main class="grid" id="grid"></main>
<footer id="t-footer"></footer></div>
<script>
const I18N={"en": {"title": "Airport Ground Robot Planner", "subtitle": "Baggage, towing and guidance robot tasks checked against their deadlines — on the apron, locally.", "items": "Tasks", "primary": "ETA (min)", "secondary": "Slack (min)", "band_good": "Good", "band_watch": "Watch", "band_alert": "Alert", "band_critical": "Critical", "score": "Score", "avg": "Average score", "alerts": "Alerts", "threshold": "Minimum score", "sort": "Sort by score", "run": "Run demo", "footer": "Local only · 127.0.0.1 · no telemetry", "loading": "Loading demo…", "shown": "shown"}, "pt": {"title": "Planejador de Robôs de Solo de Aeroporto", "subtitle": "Tarefas de robôs de bagagem, reboque e orientação conferidas contra seus prazos — no pátio, localmente.", "items": "Tarefas", "primary": "Tempo est. (min)", "secondary": "Folga (min)", "band_good": "Bom", "band_watch": "Atenção", "band_alert": "Alerta", "band_critical": "Crítico", "score": "Índice", "avg": "Índice médio", "alerts": "Alertas", "threshold": "Índice mínimo", "sort": "Ordenar por índice", "run": "Rodar demo", "footer": "Somente local · 127.0.0.1 · sem telemetria", "loading": "Carregando demo…", "shown": "exibidos"}, "es": {"title": "Planificador de Robots de Tierra de Aeropuerto", "subtitle": "Tareas de robots de equipaje, remolque y guiado comprobadas contra sus plazos — en la plataforma, localmente.", "items": "Tareas", "primary": "Tiempo est. (min)", "secondary": "Margen (min)", "band_good": "Bueno", "band_watch": "Atención", "band_alert": "Alerta", "band_critical": "Crítico", "score": "Índice", "avg": "Índice medio", "alerts": "Alertas", "threshold": "Índice mínimo", "sort": "Ordenar por índice", "run": "Ejecutar demo", "footer": "Solo local · 127.0.0.1 · sin telemetría", "loading": "Cargando demo…", "shown": "mostrados"}};
let lang=localStorage.getItem("ara2027-lang")||"en"; if(!I18N[lang])lang="en";
let items=[],sorted=false;
const $=id=>document.getElementById(id);
function apply(){const t=I18N[lang];document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 for(const k of ["title","subtitle","items","avg","alerts","threshold","footer"]) $("t-"+k).textContent=t[k];
 $("run").textContent=t.run; $("sortbtn").textContent=t.sort;
 document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 localStorage.setItem("ara2027-lang",lang); render();}
function render(){const t=I18N[lang],thr=+$("thr").value;$("thrval").textContent=thr;
 let list=items.filter(i=>i.score>=thr); if(sorted)list=[...list].sort((x,y)=>y.score-x.score);
 $("shown").textContent=list.length+"/"+items.length+" "+t.shown;
 $("grid").innerHTML=list.map(i=>`<article class="card"><span class="band">${t["band_"+i.band]}</span><h3>${i.name}</h3>
 <div class="score">${i.score.toFixed(1)}</div><small>${t.score}</small>
 <div class="bar"><i style="width:${Math.max(0,Math.min(100,i.score))}%"></i></div>
 <div class="nums"><span><small>${t.primary}</small><br><b>${i.primary.toFixed(1)}</b></span>
 <span><small>${t.secondary}</small><br><b>${i.secondary.toFixed(1)}</b></span></div></article>`).join("");}
async function load(){const r=await fetch("/api/demo");const d=await r.json();items=d.items;
 $("s-count").textContent=d.summary.count;$("s-avg").textContent=d.summary.avg_score.toFixed(1);
 $("s-alerts").textContent=d.summary.alerts;render();}
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;apply();});
$("thr").oninput=render;$("sortbtn").onclick=()=>{sorted=!sorted;render();};$("run").onclick=load;
apply();load();
</script></body></html>"##;

pub fn health_json() -> String {
    format!("{{\"ok\":true,\"agente\":\"ara2027\",\"porta\":{}}}", PORT)
}

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        _ => "404 Not Found",
    };
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        corpo.len(),
        corpo
    );
    let _ = stream.write_all(resposta.as_bytes());
}

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 2027 at http://127.0.0.1:{} (Ctrl+C to stop)", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut cabecalho_fim = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if cabecalho_fim.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            cabecalho_fim = Some(pos + 4);
                            let cab = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for linha in cab.lines() {
                                if let Some(v) = linha.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(fim) = cabecalho_fim {
                        if buf.len() >= fim + content_length {
                            break;
                        }
                    }
                }
                Err(_) => break,
            }
        }
        let texto = String::from_utf8_lossy(&buf).to_string();
        let mut partes = texto.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("");
        let mut linha = cabecalho.split_whitespace();
        let metodo = linha.next().unwrap_or("");
        let caminho = linha.next().unwrap_or("");
        match (metodo, caminho) {
            ("GET", "/") => responder(&mut stream, 200, "text/html", PAGINA),
            ("GET", "/api/health") => responder(&mut stream, 200, "application/json", &health_json()),
            ("GET", "/api/demo") => {
                responder(&mut stream, 200, "application/json", &payload_json(&demo_itens()))
            }
            ("POST", "/api/plan") => match analisar(corpo) {
                Ok(v) => {
                    let itens = match v.get("items") {
                        Some(Valor::Lista(l)) => l.clone(),
                        _ => Vec::new(),
                    };
                    responder(&mut stream, 200, "application/json", &payload_json(&itens));
                }
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", crate::json::escapar(&e)),
                ),
            },
            _ => responder(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}

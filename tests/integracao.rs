use ara2027::grafico::grafico_svg;
use ara2027::json::analisar;
use ara2027::nucleo::{avaliar, band, demo_itens, demo_texto, payload_json, resumir};
use ara2027::web::{health_json, PAGINA};

#[test]
fn demo_shape() {
    let resultados = avaliar(&demo_itens());
    assert_eq!(resultados.len(), 5);
    for r in &resultados {
        assert!((0.0..=100.0).contains(&r.score));
    }
    let (count, _avg, _alerts, _worst) = resumir(&resultados);
    assert_eq!(count, 5);
}

#[test]
fn demo_deterministic() {
    assert_eq!(demo_texto(), demo_texto());
    assert!(demo_texto().contains("ARA 2027"));
}

#[test]
fn empty_input() {
    let (count, avg, alerts, worst) = resumir(&[]);
    assert_eq!((count, alerts), (0, 0));
    assert_eq!(avg, 0.0);
    assert_eq!(worst, "-");
    assert!(payload_json(&[]).contains("\"count\":0"));
}

#[test]
fn bands() {
    assert_eq!(band(90.0), "good");
    assert_eq!(band(70.0), "watch");
    assert_eq!(band(50.0), "alert");
    assert_eq!(band(10.0), "critical");
}

#[test]
fn json_roundtrip_input() {
    let v = analisar("{\"items\":[{\"name\":\"x\"}]}").unwrap();
    assert!(v.get("items").is_some());
    assert!(analisar("{bad").is_err());
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(None), grafico_svg(None));
    assert!(grafico_svg(None).contains("#2dd4bf"));
}

#[test]
fn health_payload() {
    assert!(health_json().contains("\"agente\":\"ara2027\""));
    assert!(health_json().contains("20270"));
}

#[test]
fn i18n_dictionaries_same_keys() {
    // Each dictionary key appears exactly 3 times (en/pt/es) in the page.
    for chave in ["\"title\":", "\"subtitle\":", "\"score\":", "\"primary\":",
                  "\"secondary\":", "\"band_good\":", "\"band_critical\":", "\"footer\":"] {
        assert_eq!(PAGINA.matches(chave).count(), 3, "key {}", chave);
    }
    assert!(PAGINA.contains("data-lang=\"pt\""));
    assert!(PAGINA.contains("localStorage"));
    assert!(PAGINA.contains("||\"en\""));
}

#[test]
fn readmes_exist_and_link() {
    for nome in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let texto = std::fs::read_to_string(nome).unwrap();
        for outro in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(texto.contains(outro), "{} links {}", nome, outro);
        }
    }
}

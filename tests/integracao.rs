use ara763::exemplo::{relatorio_demo, ESCALA_DEMO};
use ara763::grafico::grafico_svg;
use ara763::json::{analisar_json, relatorio_json, Valor};
use ara763::nucleo::{montar_escala, relatorio_texto};
use ara763::web::rotear;

#[test]
fn demo_justa_e_sem_violacoes() {
    let r = relatorio_demo();
    assert_eq!(r.dias, 14);
    assert_eq!(r.escala.len(), 14);
    assert!(r.escala.iter().all(|d| d.plantonista.is_some()));
    assert_eq!(r.diferenca_max_min, 1);
    assert_eq!(r.diferenca_fins_de_semana, 1);
    assert!(r.violacoes.is_empty());
    let total: usize = r.pessoas.iter().map(|p| p.plantoes).sum();
    assert_eq!(total, 14);
}

#[test]
fn demo_respeita_indisponibilidade_e_descanso() {
    let r = relatorio_demo();
    // Fábio indisponível nos dias 1 e 2; Carla no dia 6; Elisa no dia 13.
    assert_ne!(r.escala[0].plantonista.as_deref(), Some("Fábio"));
    assert_ne!(r.escala[1].plantonista.as_deref(), Some("Fábio"));
    assert_ne!(r.escala[5].plantonista.as_deref(), Some("Carla"));
    assert_ne!(r.escala[12].plantonista.as_deref(), Some("Elisa"));
    // Descanso mínimo de 1 dia: ninguém pega dias vizinhos.
    for par in r.escala.windows(2) {
        assert_ne!(par[0].plantonista, par[1].plantonista);
    }
    // 2026-12-26 é sábado e 2027-01-03 é domingo.
    assert!(r.escala[5].fim_de_semana);
    assert_eq!(r.escala[5].dia_semana, "sábado");
    assert!(r.escala[13].fim_de_semana);
    assert_eq!(r.escala[13].data, "2027-01-03");
}

#[test]
fn exemplo_embutido_igual_ao_arquivo() {
    let arquivo = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/escala.json"))
        .expect("exemplo/escala.json");
    assert_eq!(arquivo.trim(), ESCALA_DEMO.trim());
}

#[test]
fn dia_sem_ninguem_disponivel_vira_violacao() {
    let r = montar_escala(
        r#"{"inicio":"2026-12-21","dias":2,"pessoas":[{"nome":"Ana","indisponivel":[1]}]}"#,
    )
    .unwrap();
    assert!(r.escala[0].plantonista.is_none());
    assert_eq!(r.escala[1].plantonista.as_deref(), Some("Ana"));
    assert_eq!(r.violacoes.len(), 1);
}

#[test]
fn descanso_relaxado_quando_impossivel() {
    // Uma pessoa só, 3 dias, descanso 1: dias 2 relaxa (ou fica vazio? não:
    // relaxa e registra violação, mantendo cobertura).
    let r = montar_escala(
        r#"{"inicio":"2026-12-21","dias":3,"descanso_minimo_dias":1,"pessoas":[{"nome":"Ana"}]}"#,
    )
    .unwrap();
    assert!(r.escala.iter().all(|d| d.plantonista.as_deref() == Some("Ana")));
    assert!(!r.violacoes.is_empty());
    assert_eq!(r.pessoas[0].maior_sequencia, 3);
}

#[test]
fn fim_de_semana_equilibrado_entre_duas_pessoas() {
    // 2026-12-21 segunda; 7 dias => sábado e domingo para pessoas distintas.
    let r = montar_escala(
        r#"{"inicio":"2026-12-21","dias":7,"pessoas":[{"nome":"Ana"},{"nome":"Bruno"}]}"#,
    )
    .unwrap();
    assert_eq!(r.diferenca_fins_de_semana, 0);
    assert!(r.diferenca_max_min <= 1);
}

#[test]
fn configuracao_invalida_e_rejeitada() {
    assert!(montar_escala("{}").is_err());
    assert!(montar_escala(r#"{"pessoas":[]}"#).is_err());
    assert!(montar_escala(r#"{"inicio":"21/12/2026","pessoas":[{"nome":"Ana"}]}"#).is_err());
    assert!(montar_escala("não é json").is_err());
}

#[test]
fn parser_json_basico() {
    let v = analisar_json(r#"{"a":[1,2.5,"três",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").and_then(|b| b.get("c")).and_then(Valor::texto), Some("d"));
    assert_eq!(v.get("a").and_then(Valor::lista).map(|l| l.len()), Some(5));
    assert!(analisar_json("{").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(relatorio_texto(&relatorio_demo()), relatorio_texto(&relatorio_demo()));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("cartões de ponto"));
    let json = relatorio_json(&relatorio_demo());
    assert!(analisar_json(&json).is_ok());
}

#[test]
fn rotas_health_demo_montar_e_pagina() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara763\""));
    assert!(corpo.contains("\"porta\":7630"));
    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"diferenca_max_min\":1"));
    let (status, _, corpo) = rotear(
        "POST",
        "/api/montar",
        r#"{"inicio":"2026-12-21","dias":4,"pessoas":[{"nome":"Ana"},{"nome":"Bruno"}]}"#,
    );
    assert_eq!(status, 200);
    assert!(corpo.contains("\"dias\":4"));
    let (status, _, _) = rotear("POST", "/api/montar", "{}");
    assert_eq!(status, 400);
    let (status, _, corpo) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("Plantão Inteligente"));
    assert!(corpo.contains("relogio"));
}

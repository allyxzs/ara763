//! Configuração de demonstração embutida: o mesmo arquivo de
//! exemplo/escala.json (14 dias a partir de 2026-12-21, 6 pessoas),
//! montado de forma determinística e offline.

use crate::nucleo::{montar_escala, Relatorio};

pub const ESCALA_DEMO: &str = include_str!("../exemplo/escala.json");

pub fn relatorio_demo() -> Relatorio {
    montar_escala(ESCALA_DEMO).expect("escala de demonstração válida")
}

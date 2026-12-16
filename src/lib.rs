//! ARA 763 · Plantão Inteligente — escala de plantão justa, 100% local.
//!
//! Monta a escala respeitando indisponibilidades e descanso mínimo,
//! equilibra fins de semana, mede fadiga e sugere trocas. Sem crates
//! externas, sem rede (o servidor escuta apenas em 127.0.0.1:7630).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

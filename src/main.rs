//! CLI do ARA 763 · Plantão Inteligente:
//! demo, montar, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara763::exemplo::relatorio_demo;
use ara763::grafico::grafico_svg;
use ara763::json::relatorio_json;
use ara763::nucleo::{montar_escala, relatorio_texto};
use ara763::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 763 · Plantão Inteligente — relógio de ponto que distribui os cartões
Escala de plantão justa: descanso mínimo, indisponibilidades, fins de
semana equilibrados, fadiga por pessoa e trocas sugeridas. 100% local.

Uso:
  ara763 demo                          escala determinística de exemplo
  ara763 montar <escala.json>          monta a escala da configuração
  ara763 montar <escala.json> --json   relatório em JSON
  ara763 grafico [caminho]             cartões de ponto SVG (padrão: assets/grafico.svg)
  ara763 serve [porta]                 relógio de ponto em http://127.0.0.1:7630/
  ara763 --version                     versão
  ara763 --help                        esta ajuda

Exemplo de configuração: exemplo/escala.json
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            print!("{}", relatorio_texto(&relatorio_demo()));
            ExitCode::SUCCESS
        }
        "montar" => montar_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("cartões de ponto escritos em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara763 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn montar_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara763 montar <escala.json> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    match std::fs::read_to_string(caminho) {
        Ok(texto) => match montar_escala(&texto) {
            Ok(r) => {
                if json {
                    println!("{}", relatorio_json(&r));
                } else {
                    print!("{}", relatorio_texto(&r));
                }
                if r.violacoes.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(e) => {
                eprintln!("escala inválida: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}

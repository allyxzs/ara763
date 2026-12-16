//! Núcleo do ARA 763 · Plantão Inteligente: monta escala de plantão com
//! restrições (indisponibilidade, descanso mínimo), justiça de fins de
//! semana, fadiga por pessoa e sugestões de troca. Determinístico.

use crate::json::{analisar_json, Valor};

#[derive(Debug, Clone)]
pub struct DiaEscala {
    pub dia: usize,
    pub data: String,
    pub dia_semana: String,
    pub fim_de_semana: bool,
    pub plantonista: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PessoaStats {
    pub nome: String,
    pub plantoes: usize,
    pub fins_de_semana: usize,
    pub maior_sequencia: usize,
    pub fadiga: usize,
}

#[derive(Debug, Clone)]
pub struct Relatorio {
    pub inicio: String,
    pub dias: usize,
    pub descanso_minimo_dias: usize,
    pub escala: Vec<DiaEscala>,
    pub pessoas: Vec<PessoaStats>,
    pub diferenca_max_min: usize,
    pub diferenca_fins_de_semana: usize,
    pub desvio_padrao: f64,
    pub violacoes: Vec<String>,
    pub trocas_sugeridas: Vec<String>,
}

struct Pessoa {
    nome: String,
    indisponivel: Vec<usize>,
}

/// Dias desde a época civil (algoritmo de Howard Hinnant) — para saber
/// o dia da semana sem crates de data.
fn dias_desde_civil(ano: i64, mes: u32, dia: u32) -> i64 {
    let ano = if mes <= 2 { ano - 1 } else { ano };
    let era = if ano >= 0 { ano } else { ano - 399 } / 400;
    let yoe = ano - era * 400;
    let mp = ((mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn bissexto(ano: i64) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

fn somar_dias(ano: i64, mes: u32, dia: u32, soma: usize) -> (i64, u32, u32) {
    let (mut a, mut m, mut d) = (ano, mes, dia);
    for _ in 0..soma {
        let dias_no_mes = match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ => {
                if bissexto(a) {
                    29
                } else {
                    28
                }
            }
        };
        d += 1;
        if d > dias_no_mes {
            d = 1;
            m += 1;
            if m > 12 {
                m = 1;
                a += 1;
            }
        }
    }
    (a, m, d)
}

const DIAS_SEMANA: [&str; 7] = ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"];

pub fn montar_escala(entrada: &str) -> Result<Relatorio, String> {
    let raiz = analisar_json(entrada)?;
    let inicio = raiz
        .get("inicio")
        .and_then(Valor::texto)
        .unwrap_or("2026-12-21")
        .to_string();
    let partes: Vec<&str> = inicio.split('-').collect();
    if partes.len() != 3 {
        return Err(format!("inicio deve ser AAAA-MM-DD, veio {inicio}"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| "ano inválido em inicio")?;
    let mes: u32 = partes[1].parse().map_err(|_| "mês inválido em inicio")?;
    let dia0: u32 = partes[2].parse().map_err(|_| "dia inválido em inicio")?;
    if !(1..=12).contains(&mes) || !(1..=31).contains(&dia0) {
        return Err(format!("data de inicio inválida: {inicio}"));
    }
    let dias = raiz.get("dias").and_then(Valor::numero).unwrap_or(14.0) as usize;
    if dias == 0 || dias > 366 {
        return Err("dias deve ficar entre 1 e 366".into());
    }
    let descanso = raiz
        .get("descanso_minimo_dias")
        .and_then(Valor::numero)
        .unwrap_or(1.0) as usize;
    let pessoas_json = raiz
        .get("pessoas")
        .and_then(Valor::lista)
        .ok_or("configuração sem lista de pessoas")?;
    if pessoas_json.is_empty() {
        return Err("escala sem pessoas".into());
    }
    let mut pessoas: Vec<Pessoa> = Vec::new();
    for p in pessoas_json {
        let nome = p
            .get("nome")
            .and_then(Valor::texto)
            .ok_or("pessoa sem nome")?
            .to_string();
        let indisponivel = p
            .get("indisponivel")
            .and_then(Valor::lista)
            .map(|l| {
                l.iter()
                    .filter_map(Valor::numero)
                    .map(|n| n as usize)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        pessoas.push(Pessoa { nome, indisponivel });
    }

    // 1970-01-01 foi quinta; com segunda=0, o deslocamento é +3.
    let base = dias_desde_civil(ano, mes, dia0);
    let eh_fds = |dia: usize| -> bool {
        let semana = (base + (dia - 1) as i64 + 3).rem_euclid(7);
        semana >= 5
    };

    let n = pessoas.len();
    let mut total = vec![0usize; n];
    let mut fds = vec![0usize; n];
    let mut ultimo: Vec<Option<usize>> = vec![None; n];
    let mut historico: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut escala: Vec<DiaEscala> = Vec::new();
    let mut violacoes: Vec<String> = Vec::new();

    for dia in 1..=dias {
        let fim_de_semana = eh_fds(dia);
        let (a, m, d) = somar_dias(ano, mes, dia0, dia - 1);
        let semana = (base + (dia - 1) as i64 + 3).rem_euclid(7) as usize;
        let disponiveis: Vec<usize> = (0..n)
            .filter(|&i| !pessoas[i].indisponivel.contains(&dia))
            .collect();
        if disponiveis.is_empty() {
            violacoes.push(format!(
                "dia {dia} ({d:02}/{m:02}) sem plantonista: todo mundo indisponível"
            ));
            escala.push(DiaEscala {
                dia,
                data: format!("{a}-{m:02}-{d:02}"),
                dia_semana: DIAS_SEMANA[semana].to_string(),
                fim_de_semana,
                plantonista: None,
            });
            continue;
        }
        let descansou = |i: usize| match ultimo[i] {
            None => true,
            Some(u) => dia - u > descanso,
        };
        let mut candidatos: Vec<usize> = disponiveis.iter().copied().filter(|&i| descansou(i)).collect();
        if candidatos.is_empty() {
            candidatos = disponiveis.clone();
            violacoes.push(format!(
                "dia {dia} ({d:02}/{m:02}): descanso mínimo de {descanso} dia(s) relaxado — ninguém tinha descansado"
            ));
        }
        // Justiça: em fim de semana manda quem tem menos fins de semana;
        // em dia útil, quem tem menos plantões. Fadiga recente desempata.
        let fadiga_recente = |i: usize| historico[i].iter().filter(|&&h| dia - h <= 7).count();
        candidatos.sort_by_key(|&i| {
            if fim_de_semana {
                (fds[i], total[i], fadiga_recente(i), i)
            } else {
                (total[i], fds[i], fadiga_recente(i), i)
            }
        });
        let escolhido = candidatos[0];
        total[escolhido] += 1;
        if fim_de_semana {
            fds[escolhido] += 1;
        }
        ultimo[escolhido] = Some(dia);
        historico[escolhido].push(dia);
        escala.push(DiaEscala {
            dia,
            data: format!("{a}-{m:02}-{d:02}"),
            dia_semana: DIAS_SEMANA[semana].to_string(),
            fim_de_semana,
            plantonista: Some(pessoas[escolhido].nome.clone()),
        });
    }

    let stats: Vec<PessoaStats> = (0..n)
        .map(|i| {
            let mut maior_sequencia = 0usize;
            let mut atual = 0usize;
            let mut anterior: Option<usize> = None;
            for &d in &historico[i] {
                atual = if anterior == Some(d - 1) { atual + 1 } else { 1 };
                maior_sequencia = maior_sequencia.max(atual);
                anterior = Some(d);
            }
            PessoaStats {
                nome: pessoas[i].nome.clone(),
                plantoes: total[i],
                fins_de_semana: fds[i],
                maior_sequencia,
                // Fadiga: plantão pesa 10, fim de semana pesa 15 a mais,
                // sequência longa pesa 20 por dia seguido.
                fadiga: total[i] * 10 + fds[i] * 15 + maior_sequencia * 20,
            }
        })
        .collect();

    let diferenca = |valores: &[usize]| {
        valores.iter().max().unwrap_or(&0) - valores.iter().min().unwrap_or(&0)
    };
    let media = total.iter().sum::<usize>() as f64 / n as f64;
    let variancia = total
        .iter()
        .map(|&t| (t as f64 - media).powi(2))
        .sum::<f64>()
        / n as f64;

    // Troca sugerida quando o fim de semana pesa demais em alguém.
    let mut trocas: Vec<String> = Vec::new();
    if diferenca(&fds) >= 2 {
        let sobrecarregado = (0..n).max_by_key(|&i| fds[i]).unwrap();
        let leve = (0..n).min_by_key(|&i| fds[i]).unwrap();
        if let Some(dia_fds) = escala
            .iter()
            .find(|d| d.fim_de_semana && d.plantonista.as_deref() == Some(pessoas[sobrecarregado].nome.as_str()))
        {
            trocas.push(format!(
                "{} está com {} fins de semana e {} com {}: passar o dia {} ({}) para {} equilibra sem mexer no total",
                pessoas[sobrecarregado].nome,
                fds[sobrecarregado],
                pessoas[leve].nome,
                fds[leve],
                dia_fds.dia,
                dia_fds.data,
                pessoas[leve].nome
            ));
        }
    }
    if trocas.is_empty() && violacoes.is_empty() {
        trocas.push("nenhuma troca necessária: escala dentro das restrições e equilibrada".to_string());
    }

    Ok(Relatorio {
        inicio,
        dias,
        descanso_minimo_dias: descanso,
        escala,
        pessoas: stats,
        diferenca_max_min: diferenca(&total),
        diferenca_fins_de_semana: diferenca(&fds),
        desvio_padrao: variancia.sqrt(),
        violacoes,
        trocas_sugeridas: trocas,
    })
}

pub fn relatorio_texto(r: &Relatorio) -> String {
    let mut linhas = vec![format!(
        "Escala de {} dias a partir de {} · descanso mínimo {} dia(s) entre plantões",
        r.dias, r.inicio, r.descanso_minimo_dias
    )];
    for d in &r.escala {
        linhas.push(format!(
            "  dia {:>2} · {} {:<7}{} → {}",
            d.dia,
            d.data,
            d.dia_semana,
            if d.fim_de_semana { " (fds)" } else { "      " },
            d.plantonista.as_deref().unwrap_or("— SEM PLANTONISTA")
        ));
    }
    linhas.push("Por pessoa (plantões · fins de semana · maior sequência · fadiga):".to_string());
    for p in &r.pessoas {
        linhas.push(format!(
            "  {:<8} {} · {} · {} · {}",
            p.nome, p.plantoes, p.fins_de_semana, p.maior_sequencia, p.fadiga
        ));
    }
    linhas.push(format!(
        "Justiça: diferença máx–mín {} plantão(ões), {} em fins de semana, desvio padrão {:.2}",
        r.diferenca_max_min, r.diferenca_fins_de_semana, r.desvio_padrao
    ));
    for v in &r.violacoes {
        linhas.push(format!("Violação: {v}"));
    }
    for t in &r.trocas_sugeridas {
        linhas.push(format!("Troca sugerida: {t}"));
    }
    linhas.join("\n") + "\n"
}

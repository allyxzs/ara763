//! JSON manual (só stdlib): parser genérico para a configuração da escala
//! e serialização do relatório.

use crate::nucleo::Relatorio;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn analisar_json(entrada: &str) -> Result<Valor, String> {
    let chars: Vec<char> = entrada.chars().collect();
    let mut pos = 0usize;
    let valor = valor(&chars, &mut pos)?;
    pular_espacos(&chars, &mut pos);
    if pos != chars.len() {
        return Err(format!("lixo depois do JSON na posição {pos}"));
    }
    Ok(valor)
}

fn pular_espacos(c: &[char], pos: &mut usize) {
    while *pos < c.len() && c[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn valor(c: &[char], pos: &mut usize) -> Result<Valor, String> {
    pular_espacos(c, pos);
    match c.get(*pos) {
        Some('{') => {
            *pos += 1;
            let mut pares = Vec::new();
            pular_espacos(c, pos);
            if c.get(*pos) == Some(&'}') {
                *pos += 1;
                return Ok(Valor::Objeto(pares));
            }
            loop {
                let chave = match valor(c, pos)? {
                    Valor::Texto(s) => s,
                    _ => return Err("chave de objeto deve ser texto".into()),
                };
                pular_espacos(c, pos);
                if c.get(*pos) != Some(&':') {
                    return Err("esperava ':' em objeto".into());
                }
                *pos += 1;
                let v = valor(c, pos)?;
                pares.push((chave, v));
                pular_espacos(c, pos);
                match c.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => {
                        *pos += 1;
                        return Ok(Valor::Objeto(pares));
                    }
                    _ => return Err("esperava ',' ou '}' em objeto".into()),
                }
            }
        }
        Some('[') => {
            *pos += 1;
            let mut itens = Vec::new();
            pular_espacos(c, pos);
            if c.get(*pos) == Some(&']') {
                *pos += 1;
                return Ok(Valor::Lista(itens));
            }
            loop {
                itens.push(valor(c, pos)?);
                pular_espacos(c, pos);
                match c.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => {
                        *pos += 1;
                        return Ok(Valor::Lista(itens));
                    }
                    _ => return Err("esperava ',' ou ']' em lista".into()),
                }
            }
        }
        Some('"') => Ok(Valor::Texto(texto(c, pos)?)),
        Some('t') => literal(c, pos, "true", Valor::Bool(true)),
        Some('f') => literal(c, pos, "false", Valor::Bool(false)),
        Some('n') => literal(c, pos, "null", Valor::Nulo),
        Some(ch) if ch.is_ascii_digit() || *ch == '-' => numero(c, pos),
        outro => Err(format!("valor JSON inesperado: {outro:?}")),
    }
}

fn literal(c: &[char], pos: &mut usize, esperado: &str, v: Valor) -> Result<Valor, String> {
    for ch in esperado.chars() {
        if c.get(*pos) != Some(&ch) {
            return Err(format!("literal inválido, esperava {esperado}"));
        }
        *pos += 1;
    }
    Ok(v)
}

fn numero(c: &[char], pos: &mut usize) -> Result<Valor, String> {
    let inicio = *pos;
    while *pos < c.len() && matches!(c[*pos], '0'..='9' | '-' | '+' | '.' | 'e' | 'E') {
        *pos += 1;
    }
    let s: String = c[inicio..*pos].iter().collect();
    s.parse::<f64>()
        .map(Valor::Num)
        .map_err(|_| format!("número inválido: {s}"))
}

fn texto(c: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // aspas iniciais
    let mut out = String::new();
    loop {
        match c.get(*pos) {
            None => return Err("texto sem fechar aspas".into()),
            Some('"') => {
                *pos += 1;
                return Ok(out);
            }
            Some('\\') => {
                *pos += 1;
                match c.get(*pos) {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('u') => {
                        let hex: String = c.get(*pos + 1..*pos + 5).ok_or("escape \\u curto")?.iter().collect();
                        let codigo = u32::from_str_radix(&hex, 16).map_err(|_| "escape \\u inválido")?;
                        out.push(char::from_u32(codigo).unwrap_or('�'));
                        *pos += 4;
                    }
                    _ => return Err("escape inválido em texto".into()),
                }
                *pos += 1;
            }
            Some(ch) => {
                out.push(*ch);
                *pos += 1;
            }
        }
    }
}

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

pub fn relatorio_json(r: &Relatorio) -> String {
    let escala: Vec<String> = r
        .escala
        .iter()
        .map(|d| {
            format!(
                "{{\"dia\":{},\"data\":{},\"dia_semana\":{},\"fim_de_semana\":{},\"plantonista\":{}}}",
                d.dia,
                texto_json(&d.data),
                texto_json(&d.dia_semana),
                d.fim_de_semana,
                d.plantonista
                    .as_deref()
                    .map(texto_json)
                    .unwrap_or_else(|| "null".into())
            )
        })
        .collect();
    let pessoas: Vec<String> = r
        .pessoas
        .iter()
        .map(|p| {
            format!(
                "{{\"nome\":{},\"plantoes\":{},\"fins_de_semana\":{},\"maior_sequencia\":{},\"fadiga\":{}}}",
                texto_json(&p.nome),
                p.plantoes,
                p.fins_de_semana,
                p.maior_sequencia,
                p.fadiga
            )
        })
        .collect();
    let lista_textos = |itens: &[String]| {
        itens.iter().map(|s| texto_json(s)).collect::<Vec<_>>().join(",")
    };
    format!(
        "{{\"inicio\":{},\"dias\":{},\"descanso_minimo_dias\":{},\"escala\":[{}],\"pessoas\":[{}],\"diferenca_max_min\":{},\"diferenca_fins_de_semana\":{},\"desvio_padrao\":{:.2},\"violacoes\":[{}],\"trocas_sugeridas\":[{}]}}",
        texto_json(&r.inicio),
        r.dias,
        r.descanso_minimo_dias,
        escala.join(","),
        pessoas.join(","),
        r.diferenca_max_min,
        r.diferenca_fins_de_semana,
        r.desvio_padrao,
        lista_textos(&r.violacoes),
        lista_textos(&r.trocas_sugeridas),
    )
}

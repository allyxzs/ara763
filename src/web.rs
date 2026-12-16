//! Servidor web local (só 127.0.0.1) e a página-objeto: relógio de ponto
//! antigo com cartões furados por pessoa. Sem CDN, sem fonte externa.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::relatorio_demo;
use crate::json::relatorio_json;
use crate::nucleo::montar_escala;

pub const PORTA_PADRAO: u16 = 7630;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 763 · Plantão Inteligente — relógio de ponto em http://127.0.0.1:{porta}/ (Ctrl+C para fechar)");
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!("{{\"ok\":true,\"agente\":\"ara763\",\"versao\":\"1.0.0\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => (200, JSON, relatorio_json(&relatorio_demo())),
        ("POST", "/api/montar") => match montar_escala(corpo) {
            Ok(r) => (200, JSON, relatorio_json(&r)),
            Err(e) => (
                400,
                JSON,
                format!("{{\"erro\":{}}}", crate::json::texto_json(&format!("escala inválida: {e}"))),
            ),
        },
        _ => (404, JSON, "{\"erro\":\"não encontrado\"}".to_string()),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn pagina() -> String {
    let r = relatorio_demo();
    let mut cartoes = String::new();
    for pessoa in &r.pessoas {
        let furos: String = r
            .escala
            .iter()
            .map(|dia| {
                let meu = dia.plantonista.as_deref() == Some(pessoa.nome.as_str());
                let classe = if meu && dia.fim_de_semana {
                    "furo fds"
                } else if meu {
                    "furo meu"
                } else {
                    "furo"
                };
                format!("<span class=\"{classe}\" title=\"dia {} {}\"></span>", dia.dia, dia.data)
            })
            .collect();
        cartoes.push_str(&format!(
            "<div class=\"cartao\"><b>{}</b><div class=\"furos\">{furos}</div><span>{} plantões · {} fds · fadiga {}</span></div>",
            esc(&pessoa.nome),
            pessoa.plantoes,
            pessoa.fins_de_semana,
            pessoa.fadiga
        ));
    }
    let dias: String = r
        .escala
        .iter()
        .map(|d| {
            format!(
                "<li{}>dia {} · {} {} → <b>{}</b></li>",
                if d.fim_de_semana { " class=\"fds\"" } else { "" },
                d.dia,
                d.data,
                esc(&d.dia_semana),
                esc(d.plantonista.as_deref().unwrap_or("— sem plantonista"))
            )
        })
        .collect();
    let trocas: String = r
        .trocas_sugeridas
        .iter()
        .map(|t| format!("<li>{}</li>", esc(t)))
        .collect();
    format!(
        r#"<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>ARA 763 — Plantão Inteligente</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;background:#e8e0cc;color:#4a3b28;font-family:Georgia,'Times New Roman',serif}}
.parede{{max-width:1020px;margin:0 auto;padding:26px 16px 48px}}
.topo{{display:flex;gap:26px;align-items:center;flex-wrap:wrap}}
.relogio{{width:168px;height:168px;border-radius:50%;background:#f7f1de;border:12px solid #5d4a33;
position:relative;box-shadow:0 6px 0 #0002,inset 0 0 0 3px #b8a888;flex:none}}
.relogio::before{{content:"12";position:absolute;top:6px;left:50%;transform:translateX(-50%);font-family:'Courier New',monospace}}
.relogio::after{{content:"6";position:absolute;bottom:6px;left:50%;transform:translateX(-50%);font-family:'Courier New',monospace}}
.ponteiro{{position:absolute;left:50%;bottom:50%;background:#4a3b28;transform-origin:bottom center;border-radius:4px}}
.hora{{width:7px;height:44px;transform:translateX(-50%) rotate(305deg)}}
.minuto{{width:5px;height:64px;transform:translateX(-50%) rotate(60deg)}}
.eixo{{position:absolute;left:50%;top:50%;width:14px;height:14px;border-radius:50%;background:#c9930a;transform:translate(-50%,-50%)}}
h1{{margin:0}}.sub{{color:#7a6a50;font-style:italic}}
.rack{{background:#8a6844;border-radius:10px;padding:16px;margin:22px 0;box-shadow:inset 0 0 0 4px #75552f}}
.cartao{{background:#f7f1de;border-radius:4px;padding:10px 14px;margin:10px 0;display:flex;gap:16px;align-items:center;flex-wrap:wrap}}
.cartao b{{width:64px;font-family:'Courier New',monospace}}
.furos{{display:flex;gap:7px;flex:1}}
.furo{{width:17px;height:17px;border-radius:50%;background:#ddd2b8;box-shadow:inset 0 2px 3px #0003}}
.furo.meu{{background:#4a3b28}}.furo.fds{{background:#c9930a}}
.painel{{background:#f7f1de;border:2px solid #b8a888;border-radius:10px;padding:16px 22px;margin:16px 0}}
ul{{line-height:1.9}}li.fds{{color:#8a5f06}}code{{color:#8a5f06}}
textarea{{width:100%;min-height:120px;background:#fffdf4;color:#4a3b28;border:1px solid #b8a888;font-family:monospace;padding:10px}}
button{{background:#5d4a33;color:#f7f1de;border:0;padding:10px 22px;font-size:15px;border-radius:4px;cursor:pointer;font-family:Georgia,serif}}
pre{{background:#fffdf4;padding:14px;overflow-x:auto;border-radius:6px;font-size:13px}}
footer{{text-align:center;color:#7a6a50;font-size:13px}}
</style></head><body><div class="parede">
<div class="topo"><div class="relogio"><div class="ponteiro hora"></div><div class="ponteiro minuto"></div><div class="eixo"></div></div>
<div><h1>ARA 763 · Plantão Inteligente</h1>
<p class="sub">On-call justo sem burnout: o relógio de ponto distribui os cartões respeitando descanso, indisponibilidade e fins de semana.</p>
<p>Escala de {dias} dias desde {inicio} · diferença máx–mín <b>{dif}</b> plantão(ões) · desvio padrão {desvio:.2}</p></div></div>
<div class="rack">{cartoes}</div>
<section class="painel"><h2>Cartão da quinzena</h2><ul>{lista_dias}</ul>
<h3>Trocas sugeridas</h3><ul>{trocas}</ul></section>
<section class="painel"><h2>Bata o ponto da sua equipe</h2>
<textarea id="config" placeholder='{{"inicio":"2026-12-21","dias":14,"descanso_minimo_dias":1,"pessoas":[{{"nome":"Ana","indisponivel":[3]}}]}}'></textarea>
<p><button id="btn">Montar escala</button> <span id="resumo"></span></p>
<pre id="saida">A escala montada aparece aqui.</pre></section>
<footer>ARA 763 · porta 7630 · só 127.0.0.1</footer></div>
<script>
document.getElementById('btn').onclick=async()=>{{
 const r=await fetch('/api/montar',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:document.getElementById('config').value}});
 const d=await r.json();
 document.getElementById('resumo').textContent=d.erro?d.erro:(d.dias+' dias · diferença máx–mín '+d.diferenca_max_min);
 document.getElementById('saida').textContent=JSON.stringify(d,null,2);
}};
</script></body></html>"#,
        dias = r.dias,
        inicio = r.inicio,
        dif = r.diferenca_max_min,
        desvio = r.desvio_padrao,
        cartoes = cartoes,
        lista_dias = dias,
        trocas = trocas,
    )
}

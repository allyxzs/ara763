//! Gráfico determinístico: cartões de ponto por pessoa, com furos de
//! plantão (dourado = fim de semana). Byte a byte igual a cada geração.

use crate::exemplo::relatorio_demo;

pub fn grafico_svg() -> String {
    let r = relatorio_demo();
    let mut partes = vec![
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="720" height="420" viewBox="0 0 720 420">"#.to_string(),
        r##"<rect width="720" height="420" fill="#e8e0cc"/>"##.to_string(),
        r##"<text x="24" y="38" font-family="Georgia,serif" font-size="20" fill="#4a3b28">ARA 763 — cartões de ponto da escala (demo)</text>"##.to_string(),
        format!(
            r##"<text x="24" y="62" font-family="monospace" font-size="13" fill="#7a6a50">{} dias desde {} · furo dourado = fim de semana · diferença máx–mín {}</text>"##,
            r.dias, r.inicio, r.diferenca_max_min
        ),
    ];
    for (i, pessoa) in r.pessoas.iter().enumerate() {
        let y = 84 + i * 52;
        partes.push(format!(
            r##"<rect x="24" y="{y}" width="672" height="42" rx="4" fill="#f7f1de" stroke="#b8a888"/>"##
        ));
        partes.push(format!(
            r##"<text x="36" y="{}" font-family="monospace" font-size="14" fill="#4a3b28">{}</text>"##,
            y + 27,
            pessoa.nome
        ));
        for dia in &r.escala {
            let x = 150 + (dia.dia - 1) * 36;
            let meu = dia.plantonista.as_deref() == Some(pessoa.nome.as_str());
            let (preenchimento, raio) = if meu && dia.fim_de_semana {
                ("#c9930a", 11)
            } else if meu {
                ("#4a3b28", 11)
            } else {
                ("#ddd2b8", 6)
            };
            partes.push(format!(
                r##"<circle cx="{x}" cy="{}" r="{raio}" fill="{preenchimento}"/>"##,
                y + 21
            ));
            if i == 0 {
                partes.push(format!(
                    r##"<text x="{x}" y="{}" text-anchor="middle" font-family="monospace" font-size="10" fill="#7a6a50">{}</text>"##,
                    y - 6,
                    dia.dia
                ));
            }
        }
        partes.push(format!(
            r##"<text x="660" y="{}" font-family="monospace" font-size="13" fill="#4a3b28">{}× · fadiga {}</text>"##,
            y + 27,
            pessoa.plantoes,
            pessoa.fadiga
        ));
    }
    partes.push(
        r##"<text x="24" y="408" font-family="monospace" font-size="12" fill="#7a6a50">relógio de ponto antigo · descanso mínimo respeitado · ninguém em burnout</text>"##
            .to_string(),
    );
    partes.push("</svg>".to_string());
    partes.push(String::new());
    partes.join("\n")
}

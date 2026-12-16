# ARA 763 — Plantão Inteligente

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo ARA 763">

**On-call justo sem burnout: o relógio de ponto antigo distribui os cartões respeitando descanso, indisponibilidade e fins de semana.**

O ARA 763 monta a escala de plantão a partir de uma configuração JSON (`inicio`, `dias`, `descanso_minimo_dias` e `pessoas` com dias `indisponivel`). A cada dia ele escolhe quem está disponível, descansou o mínimo e — em fim de semana — tem menos fins de semana acumulados; em dia útil, quem tem menos plantões. O relatório traz a escala dia a dia com data e dia da semana reais, **fadiga por pessoa** (plantão, fim de semana e sequência longa pesam), medidas de justiça (diferença máx–mín, desvio padrão), violações explícitas quando a restrição é impossível e **trocas sugeridas** quando o fim de semana pesa demais em alguém. Só stdlib do Rust, sem crates, determinístico e 100% local.

![print do relógio de ponto](assets/print.png)

## Exemplo real (demo)

`./bin/ara763 demo` monta `exemplo/escala.json` — 14 dias a partir de segunda 2026-12-21, 6 pessoas:

```text
Escala de 14 dias a partir de 2026-12-21 · descanso mínimo 1 dia(s) entre plantões
  dia  1 · 2026-12-21 segunda       → Ana
  dia  6 · 2026-12-26 sábado  (fds) → Fábio
  dia  7 · 2026-12-27 domingo (fds) → Ana
  dia 13 · 2027-01-02 sábado  (fds) → Bruno
  dia 14 · 2027-01-03 domingo (fds) → Carla
Por pessoa (plantões · fins de semana · maior sequência · fadiga):
  Ana      2 · 1 · 1 · 55
  Bruno    3 · 1 · 1 · 65
  Carla    3 · 1 · 1 · 65
  Diego    2 · 0 · 1 · 40
  Elisa    2 · 0 · 1 · 40
  Fábio    2 · 1 · 1 · 55
Justiça: diferença máx–mín 1 plantão(ões), 1 em fins de semana, desvio padrão 0.47
Troca sugerida: nenhuma troca necessária: escala dentro das restrições e equilibrada
```

Ninguém pega dias vizinhos, ninguém cai no dia em que se declarou indisponível e os 4 dias de fim de semana vão para 4 pessoas diferentes.

![gráfico dos cartões de ponto](assets/grafico.svg)

## Como rodar (CLI)

Requer Rust/cargo (zero crates externas).

```bash
./bin/ara763 demo                          # escala determinística de exemplo
./bin/ara763 montar exemplo/escala.json    # sua configuração
./bin/ara763 montar minha-escala.json --json
./bin/ara763 grafico assets/grafico.svg
./bin/ara763 serve                         # relógio de ponto local
./bin/ara763 --version
```

`montar` sai com código 1 se houver violação (dia sem plantonista ou descanso relaxado) — útil em CI local. A configuração aceita até 366 dias; fins de semana são calculados da data real.

## Interface web

`./bin/ara763 serve` abre o **relógio de ponto antigo** em <http://127.0.0.1:7630>: relógio de parede, rack de cartões furados por pessoa (furo dourado = fim de semana), a quinzena dia a dia, trocas sugeridas e um campo para montar a escala da sua equipe.

API JSON (só localhost):

- `GET /api/health` → `{"ok":true,"agente":"ara763","versao":"1.0.0","porta":7630}`
- `GET /api/demo` → relatório completo da demo
- `POST /api/montar` com a configuração JSON → relatório completo

## Testes

```bash
make test    # cargo test (justiça, restrições, rotas)
make check   # testes + gráfico byte a byte + demo + exemplo
```

## Privacidade

Tudo roda localmente: sem rede externa, sem CDN, sem telemetria e sem crates de terceiros. O servidor escuta só em `127.0.0.1:7630` e os nomes da equipe nunca saem da sua máquina.

## Licença

MIT © 2026 allyxzs. Família ARA 7xx — Engenharia & Qualidade.

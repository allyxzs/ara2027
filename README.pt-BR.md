<p align="center"><img src="assets/demo.gif" alt="ARA 2027 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2027 logo" width="120"></p>

# ARA 2027 — Planejador de Robôs de Solo de Aeroporto

**Tarefas de robôs de bagagem, reboque e orientação conferidas contra seus prazos — no pátio, localmente.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2027/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 2027 planeja tarefas de robôs de solo no pátio do aeroporto: a partir de número de malas, distância da faixa, velocidade do robô e prazo, calcula o tempo estimado incluindo carregamento, a folga do prazo e um índice de tarefa que sinaliza as corridas com maior risco de perder o voo.

- Dashboard escuro premium com metáfora visual própria, números grandes e filtro/ordenação por índice
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 2027](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara2027 demo
./bin/ara2027 plan exemplo/tasks.json
./bin/ara2027 grafico assets/grafico.svg
./bin/ara2027 serve   # http://127.0.0.1:20270
make check
```

## Demo determinística

```text
ARA 2027 — Airport Ground Robot Planner (demo, 2026-12-18)
- Flight 104 bags    score   79.0  watch    eta (min)    17.6  slack (min)     4.4  comfortable margin
- Tow stand 12       score   94.8  good     eta (min)     6.8  slack (min)     8.2  comfortable margin
- Flight 220 bags    score   35.0  critical eta (min)    28.9  slack (min)    -4.9  will miss deadline: add a robot
- Guidance gate 7    score   91.0  good     eta (min)     3.0  slack (min)     7.0  comfortable margin
- Flight 318 bags    score   69.8  watch    eta (min)    15.0  slack (min)     1.0  tight: dispatch now
5 items · avg score 73.9 · 1 alerts · worst Flight 220 bags
```

## Entrada de exemplo

[`exemplo/tasks.json`](exemplo/tasks.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Formato de entrada: `{"items": [{{"name": "...", ...}}]}` — veja o arquivo para os campos exatos.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | verificação de saúde: `{"ok":true,"agente":"ara2027","porta":20270}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/plan` | avalia seus próprios itens `{"items":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Isto é uma ajuda local de planejamento com números que você fornece. Não substitui o controle de operações do aeroporto, regras de segurança do lado ar, procedimentos de FOD e de posição nem um supervisor de pátio qualificado. Movimentação no lado ar deve seguir autorizações oficiais.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

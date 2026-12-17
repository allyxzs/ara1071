<p align="center"><img src="assets/demo.gif" alt="ARA 1071 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1071 logo" width="120"></p>

# ARA 1071 — Guia de Estradas

**Compare suas rotas — distância, pedágios, pavimento, paradas e tempo — com custo total e pontuação explicável, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1071/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1071 ajuda em decisões práticas de estrada a partir dos números que **você** informa para cada opção de rota: distância (km), pedágios, qualidade do pavimento (0–10), paradas planejadas e tempo estimado (minutos). Com o preço do combustível e o consumo (km/litro), ele calcula litros, custo de combustível, **custo total (pedágio + combustível)**, custo por km e velocidade média implícita, e classifica as rotas com uma pontuação explicável de 0 a 100:

- **Custo 40** — relativo ao menor custo total
- **Tempo 30** — relativo à rota mais rápida
- **Pavimento 20** — sua nota de qualidade 0–10
- **Paradas 10** — menos paradas planejadas, menos interrupções

Ele marca a rota mais barata, a mais rápida e a de melhor pavimento, recomenda o melhor equilíbrio e avisa sobre pavimento ruim, viagens longas sem descanso e velocidades médias implausíveis.

- Comparador interativo: edite/adicione/remova rotas no navegador e recalcule na hora
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1071](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1071 demo
./bin/ara1071 compare exemplo/rotas.json
./bin/ara1071 grafico assets/grafico.svg
./bin/ara1071 serve   # http://127.0.0.1:10710
make check
```

`demo` e `compare` aceitam `--lang en|pt|es`.

## Demo determinística

Rotas fictícias fixas, data de referência 2026-12-17, combustível 6,00/litro, 12 km/litro:

```text
ARA 1071 — Guia de Estradas (demo, 2026-12-17)
- River Valley Road    score  82.62 total  225.00 (toll 30.00 + fuel 195.00) 390 km · 315 min · pavement 9.2 · 4 stops
- Old Town Shortcut    score  79.98 total  170.00 (toll 0.00 + fuel 170.00) 340 km · 430 min · pavement 4.0 · 1 stops · warnings: rough_pavement, long_drive_rest
- Highland Pass        score  79.88 total  194.50 (toll 12.00 + fuel 182.50) 365 km · 360 min · pavement 6.0 · 2 stops · warnings: long_drive_rest
- Coastal Highway      score  77.00 total  258.00 (toll 48.00 + fuel 210.00) 420 km · 330 min · pavement 8.5 · 3 stops
Recomendada: River Valley Road · mais barata Old Town Shortcut · mais rápida River Valley Road
```

## Exemplo de entrada

Veja [`exemplo/rotas.json`](exemplo/rotas.json) — dados fictícios fixos, totalmente offline:

```json
{"fuel_price": 6.0, "consumption_km_l": 12.0,
 "routes": [{"route": "River Valley Road", "distance_km": 390, "toll": 30.0,
             "pavement": 9.2, "stops": 4, "minutes": 315}]}
```

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1071","porta":10710}` |
| GET | `/api/demo` | comparação da demo determinística |
| POST | `/api/compare` | compara `{"fuel_price":…,"consumption_km_l":…,"routes":[…]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:10710`, offline, sem telemetria, sem CDN e sem nuvem. Suas rotas nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É uma comparação local dos números que você digita — **não tem dados ao vivo** e **não substitui** informações oficiais de trânsito, pedágio ou condições da rodovia. Pedágios e combustível mudam de preço, e clima ou obras podem mudar tempo e segurança em qualquer rota: confira fontes oficiais antes de viajar e planeje descansos em viagens longas.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).

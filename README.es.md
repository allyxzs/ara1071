<p align="center"><img src="assets/demo.gif" alt="ARA 1071 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1071 logo" width="120"></p>

# ARA 1071 — Guía de Carreteras

**Compara tus rutas — distancia, peajes, pavimento, paradas y tiempo — con costo total y puntuación explicable, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1071/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1071 ayuda en decisiones prácticas de carretera a partir de los números que **tú** aportas para cada opción de ruta: distancia (km), peajes, calidad del pavimento (0–10), paradas planificadas y tiempo estimado (minutos). Con el precio del combustible y el consumo (km/litro) calcula litros, costo de combustible, **costo total (peaje + combustible)**, costo por km y velocidad media implícita, y clasifica las rutas con una puntuación explicable de 0 a 100:

- **Costo 40** — relativo al menor costo total
- **Tiempo 30** — relativo a la ruta más rápida
- **Pavimento 20** — tu nota de calidad 0–10
- **Paradas 10** — menos paradas planificadas, menos interrupciones

Marca la ruta más barata, la más rápida y la de mejor pavimento, recomienda el mejor equilibrio y avisa sobre pavimento malo, viajes largos sin descanso y velocidades medias inverosímiles.

- Comparador interactivo: edita/añade/quita rutas en el navegador y recalcula al instante
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1071](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1071 demo
./bin/ara1071 compare exemplo/rotas.json
./bin/ara1071 grafico assets/grafico.svg
./bin/ara1071 serve   # http://127.0.0.1:10710
make check
```

`demo` y `compare` aceptan `--lang en|pt|es`.

## Demo determinista

Rutas ficticias fijas, fecha de referencia 2026-12-17, combustible 6,00/litro, 12 km/litro:

```text
ARA 1071 — Guía de Carreteras (demo, 2026-12-17)
- River Valley Road    score  82.62 total  225.00 (toll 30.00 + fuel 195.00) 390 km · 315 min · pavement 9.2 · 4 stops
- Old Town Shortcut    score  79.98 total  170.00 (toll 0.00 + fuel 170.00) 340 km · 430 min · pavement 4.0 · 1 stops · warnings: rough_pavement, long_drive_rest
- Highland Pass        score  79.88 total  194.50 (toll 12.00 + fuel 182.50) 365 km · 360 min · pavement 6.0 · 2 stops · warnings: long_drive_rest
- Coastal Highway      score  77.00 total  258.00 (toll 48.00 + fuel 210.00) 420 km · 330 min · pavement 8.5 · 3 stops
Recomendada: River Valley Road · más barata Old Town Shortcut · más rápida River Valley Road
```

## Ejemplo de entrada

Mira [`exemplo/rotas.json`](exemplo/rotas.json): datos ficticios fijos, totalmente sin conexión:

```json
{"fuel_price": 6.0, "consumption_km_l": 12.0,
 "routes": [{"route": "River Valley Road", "distance_km": 390, "toll": 30.0,
             "pavement": 9.2, "stops": 4, "minutes": 315}]}
```

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1071","porta":10710}` |
| GET | `/api/demo` | comparación de la demo determinista |
| POST | `/api/compare` | compara `{"fuel_price":…,"consumption_km_l":…,"routes":[…]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:10710`, sin conexión, sin telemetría, sin CDN y sin nube. Tus rutas nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es una comparación local de los números que escribes: **no tiene datos en vivo** y **no sustituye** la información oficial de tráfico, peajes o estado de la carretera. Peajes y combustible cambian de precio, y el clima o las obras pueden cambiar el tiempo y la seguridad en cualquier ruta: consulta fuentes oficiales antes de viajar y planifica descansos en viajes largos.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).

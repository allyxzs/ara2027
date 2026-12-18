<p align="center"><img src="assets/demo.gif" alt="ARA 2027 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2027 logo" width="120"></p>

# ARA 2027 — Planificador de Robots de Tierra de Aeropuerto

**Tareas de robots de equipaje, remolque y guiado comprobadas contra sus plazos — en la plataforma, localmente.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2027/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 2027 planifica tareas de robots de tierra en la plataforma del aeropuerto: a partir de número de maletas, distancia del carril, velocidad del robot y plazo, calcula el tiempo estimado incluyendo carga, el margen del plazo y un índice de tarea que señala las carreras con mayor riesgo de perder el vuelo.

- Panel oscuro premium con metáfora visual propia, números grandes y filtro/orden por índice
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 2027](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara2027 demo
./bin/ara2027 plan exemplo/tasks.json
./bin/ara2027 grafico assets/grafico.svg
./bin/ara2027 serve   # http://127.0.0.1:20270
make check
```

## Demo determinista

```text
ARA 2027 — Airport Ground Robot Planner (demo, 2026-12-18)
- Flight 104 bags    score   79.0  watch    eta (min)    17.6  slack (min)     4.4  comfortable margin
- Tow stand 12       score   94.8  good     eta (min)     6.8  slack (min)     8.2  comfortable margin
- Flight 220 bags    score   35.0  critical eta (min)    28.9  slack (min)    -4.9  will miss deadline: add a robot
- Guidance gate 7    score   91.0  good     eta (min)     3.0  slack (min)     7.0  comfortable margin
- Flight 318 bags    score   69.8  watch    eta (min)    15.0  slack (min)     1.0  tight: dispatch now
5 items · avg score 73.9 · 1 alerts · worst Flight 220 bags
```

## Entrada de ejemplo

[`exemplo/tasks.json`](exemplo/tasks.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Formato de entrada: `{"items": [{{"name": "...", ...}}]}` — vea el archivo para los campos exactos.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | verificación de salud: `{"ok":true,"agente":"ara2027","porta":20270}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/plan` | evalúa sus propios elementos `{"items":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Sus datos nunca salen de su máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Esto es una ayuda local de planificación con cifras que usted aporta. No sustituye el control de operaciones del aeropuerto, las normas de seguridad del lado aire, los procedimientos de FOD y de puesto ni a un supervisor de plataforma cualificado. El movimiento en el lado aire debe seguir autorizaciones oficiales.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

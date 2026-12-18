<p align="center"><img src="assets/demo.gif" alt="ARA 1579 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1579 logo" width="120"></p>

# ARA 1579 — E-commerce Rights Checker

**La flecha de devolución tiene plazo — cuéntalo antes de que cierre.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1579/actions/workflows/ci.yml/badge.svg)

> ⚖️ Solo información general y planificación — no es asesoramiento legal. Las reglas varían según el lugar y cambian con el tiempo; verifica con organismos oficiales y busca un abogado calificado o la defensoría pública para tu caso.

## Qué hace

Cuenta la ventana de desistimiento de la compra en línea (7 días en el ejemplo brasileño, configurable) y una ventana de aviso de defecto desde la entrega, dice si cada una sigue abierta en tu fecha de referencia y estima el reembolso incluyendo el envío.

- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demostración determinista sin conexión, gráfico SVG del propio código
- Solo biblioteca estándar, cero dependencias, escucha solo en 127.0.0.1

## Interfaz

![ARA 1579](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Rust, standard library only.

```bash
./bin/ara1579 demo
./bin/ara1579 check exemplo/order.json
./bin/ara1579 grafico assets/grafico.svg
./bin/ara1579 serve   # http://127.0.0.1:15790
make check
```

## Demostración determinista (datos ficticios, fecha de referencia 2026-12-18)

```text
ARA 1579 — E-commerce Rights Checker (demo, 2026-12-18)
withdrawal deadline 2026-12-21 (open, 3 days left) · defect deadline 2027-03-14
refund estimate 369.80 (price 349.90 + shipping 19.90)
```

## Entrada de ejemplo

[`exemplo/order.json`](exemplo/order.json) — fictional, fixed data, fully offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1579","porta":15790}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/check` | main analysis (JSON body like the example) |

## Pruebas

```bash
make check
```

## Privacidad

Todo corre en tu máquina. Sin red externa, sin CDN, sin telemetría, sin cuenta. Tu entrada nunca sale de 127.0.0.1.

## Límites honestos

Las estimaciones y listas son ayudas de planificación basadas solo en los números que escribes; no leen contratos, recibos ni registros oficiales y no pueden confirmar lo que decidirá una empresa, un tribunal o un organismo. Solo información general y planificación — no es asesoramiento legal. Las reglas varían según el lugar y cambian con el tiempo; verifica con organismos oficiales y busca un abogado calificado o la defensoría pública para tu caso.

MIT — Copyright (c) 2026 allyxzs

<p align="center"><img src="assets/demo.gif" alt="ARA 1579 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1579 logo" width="120"></p>

# ARA 1579 — E-commerce Rights Checker

**A seta de devolução tem prazo — conte antes que ele feche.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1579/actions/workflows/ci.yml/badge.svg)

> ⚖️ Informação geral e planejamento apenas — não é aconselhamento jurídico. As regras variam por local e mudam com o tempo; verifique junto a órgãos oficiais e procure um advogado qualificado ou a defensoria pública para o seu caso.

## O que faz

Conta a janela de arrependimento da compra online (7 dias no exemplo brasileiro, configurável) e uma janela de aviso de defeito a partir da entrega, diz se cada uma ainda está aberta na sua data de referência e estima o reembolso incluindo o frete.

- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demonstração determinística offline, gráfico SVG do próprio código
- Só biblioteca padrão, zero dependências, escuta só em 127.0.0.1

## Interface

![ARA 1579](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Rust, standard library only.

```bash
./bin/ara1579 demo
./bin/ara1579 check exemplo/order.json
./bin/ara1579 grafico assets/grafico.svg
./bin/ara1579 serve   # http://127.0.0.1:15790
make check
```

## Demonstração determinística (dados fictícios, data de referência 2026-12-18)

```text
ARA 1579 — E-commerce Rights Checker (demo, 2026-12-18)
withdrawal deadline 2026-12-21 (open, 3 days left) · defect deadline 2027-03-14
refund estimate 369.80 (price 349.90 + shipping 19.90)
```

## Entrada de exemplo

[`exemplo/order.json`](exemplo/order.json) — fictional, fixed data, fully offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1579","porta":15790}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/check` | main analysis (JSON body like the example) |

## Testes

```bash
make check
```

## Privacidade

Tudo roda na sua máquina. Sem rede externa, sem CDN, sem telemetria, sem conta. Sua entrada nunca sai de 127.0.0.1.

## Limites honestos

Estimativas e listas são ajudas de planejamento baseadas só nos números que você digita; não leem contratos, recibos ou registros oficiais e não podem confirmar o que uma empresa, tribunal ou órgão decidirá. Informação geral e planejamento apenas — não é aconselhamento jurídico. As regras variam por local e mudam com o tempo; verifique junto a órgãos oficiais e procure um advogado qualificado ou a defensoria pública para o seu caso.

MIT — Copyright (c) 2026 allyxzs

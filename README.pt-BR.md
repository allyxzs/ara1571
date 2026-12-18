<p align="center"><img src="assets/demo.gif" alt="ARA 1571 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1571 logo" width="120"></p>

# ARA 1571 — Construtor de Denúncia Ambiental

**Mapa de evidências na margem do rio que transforma incidentes ambientais em denúncia estruturada e pronta — localmente.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1571/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1571 organiza incidentes ambientais (poluição, desmatamento, resíduos, água, ruído), pontua impacto por gravidade e status, sinaliza evidências faltantes e monta a lista da denúncia (fatos, evidências, testemunhas, providências pedidas).

- Dashboard escuro premium com painel-herói próprio (Mapa de evidências da margem), registros clicáveis e barras de prioridade
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico gerado pelo próprio código

## Interface

![ARA 1571](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1571 demo
./bin/ara1571 build exemplo/incidents.json
./bin/ara1571 grafico assets/grafico.svg
./bin/ara1571 serve   # http://127.0.0.1:15710
make check
```

## Demo determinística

```text
ARA 1571 — Environmental Complaint Builder (demo, 2026-12-18)
- Clearing on the north bank · deforestation · level 5/5 · filed · evidence 6
- Oil sheen below the bridge · pollution · level 5/5 · draft · evidence 4
- Foam at the water intake · water · level 4/5 · draft · evidence 0
- Sewage smell at the culvert · pollution · level 4/5 · filed · evidence 1
- Construction debris in stream · waste · level 3/5 · filed · evidence 2
- Night noise from the depot · noise · level 2/5 · answered · evidence 3
6 records · readiness 42% · urgent open 4 · avg level 3.83
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios fixos (data de referência 2026-12-18), totalmente offline. Cada item: `name`, `kind`, `level` (1–5), `status`, `evidence` (nº de evidências/documentos arquivados).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1571","porta":15710}` |
| GET | `/api/demo` | deterministic demo |
| POST | `/api/build` | analyze `{"items":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com preferência salva em `localStorage`.

## Limites honestos

Limites jurídicos honestos: este é um organizador local e guia em linguagem simples, baseado apenas nos dados que você fornece. NÃO é aconselhamento jurídico e não substitui advogado, Defensoria Pública nem órgãos oficiais. Leis, prazos e procedimentos variam por lugar e mudam com o tempo — confirme sempre em fontes oficiais e com profissionais qualificados antes de agir.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

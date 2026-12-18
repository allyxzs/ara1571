<p align="center"><img src="assets/demo.gif" alt="ARA 1571 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1571 logo" width="120"></p>

# ARA 1571 — Constructor de Denuncia Ambiental

**Mapa de evidencias en la orilla del río que convierte incidentes ambientales en una denuncia estructurada y lista — localmente.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1571/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1571 organiza incidentes ambientales (contaminación, deforestación, residuos, agua, ruido), puntúa el impacto por gravedad y estado, señala evidencias faltantes y arma la lista de la denuncia (hechos, evidencias, testigos, medidas solicitadas).

- Panel oscuro premium con panel héroe propio (Mapa de evidencias de la orilla), registros clicables y barras de prioridad
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico generado por el propio código

## Interfaz

![ARA 1571](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1571 demo
./bin/ara1571 build exemplo/incidents.json
./bin/ara1571 grafico assets/grafico.svg
./bin/ara1571 serve   # http://127.0.0.1:15710
make check
```

## Demo determinista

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

## Ejemplo de entrada

Ver [`exemplo/`](exemplo/) — datos ficticios fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Cada ítem: `name`, `kind`, `level` (1–5), `status`, `evidence` (nº de evidencias/documentos archivados).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1571","porta":15710}` |
| GET | `/api/demo` | deterministic demo |
| POST | `/api/build` | analyze `{"items":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Límites jurídicos honestos: este es un organizador local y guía en lenguaje sencillo, basado solo en los datos que aportas. NO es asesoramiento jurídico y no sustituye a un abogado, la defensoría pública ni organismos oficiales. Las leyes, plazos y procedimientos varían según el lugar y cambian con el tiempo: confirma siempre en fuentes oficiales y con profesionales cualificados antes de actuar.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

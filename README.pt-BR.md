# Ticktape

[English](README.md) · Português · [Español](README.es.md)

Apontador de horas desktop, local-first, para freelancers e equipes pequenas.

O Ticktape é um app desktop nativo (Rust + iced) com CLI complementar (`ttape`). Registra projetos e apontamentos localmente em SQLite. Sem conta, sem nuvem, sem telemetria.

> O Ticktape não é um sistema de controle de ponto legal/CLT.

## Início rápido

Saída esperada:

```console
$ ttape start "Acme redesign" "wireframes"
started	1	Acme redesign	2026-12-05T15:24:42.965392149+00:00
$ ttape status
running	1	Acme redesign	2026-12-05 15:24:42	00:00:00
$ ttape stop
stopped	1	00:00:00
```

## O que é validado

- Um único timer ativo: iniciar outro é recusado e apontamentos manuais não se sobrepõem.
- A importação (Toggl, Clockify) mostra pré-visualização e detecta duplicados antes de gravar.
- O arredondamento vale só para relatórios e exportações, nunca para o tempo guardado.
- A detecção de ociosidade avisa "indisponível" quando nenhum backend funciona, em vez de fingir precisão.
- A lógica central tem 41 testes automatizados no workspace, incluindo testes de captura de interface nos três idiomas e nos dois temas.

## Recursos

- Um timer por vez (entrada / parar)
- Projetos (cliente, valor/hora, cor, arquivar)
- Edição manual com proteção contra sobreposição
- Detecção de ociosidade (Windows / X11 / GNOME Mutter) com fallback explícito para pausa manual
- Relatórios de dia e semana (horas por dia/projeto, valor a faturar)
- Exportação: CSV, JSON, ICS, JSON de proposta/recibo
- Importação: CSV do Toggl e do Clockify (pré-visualização + detecção de duplicados)
- Banco SQLite local (WAL) compartilhado pela GUI e pelo CLI
- Idiomas: inglês, português (Brasil), espanhol
- Tema escuro por padrão, tema claro opcional

## Build

Requisitos: Rust 1.88+ (edition 2024). No Linux, podem ser necessárias bibliotecas de desenvolvimento X11/Wayland usadas pelo iced/winit.

```bash
cargo build --release -p ticktape -p ticktape-cli
```

Binários:
- `target/release/ticktape` (GUI)
- `target/release/ttape` (CLI)

## CLI

```bash
ttape start "Nome do projeto" "nota opcional"
ttape stop
ttape status
ttape today
ttape week
ttape export --format csv --from 2026-01-01 --to 2026-01-31 --out relatorio.csv
ttape import toggl.csv --apply
ttape serve-shortcut-help
```

`ttape status` retorna código 0 quando há timer em andamento e 1 quando parado.

## Atalho global

O Ticktape não registra atalho global portátil dentro do app (limitação do Wayland). Configure um atalho no ambiente de desktop chamando o `ttape`. Veja:

```bash
ttape serve-shortcut-help
```

## Detecção de ociosidade (honesta)

- Windows: `GetLastInputInfo`.
- Linux X11: extensão XScreenSaver.
- Linux Wayland/GNOME: `org.gnome.Mutter.IdleMonitor` via D-Bus.
- Se nenhum backend funcionar, o app mostra: "Detecção de ociosidade indisponível neste ambiente: use pausa manual." Sem precisão inventada.

O Ticktape nunca captura tela, teclas, título de janela ou conteúdo.

## Dados

Banco padrão:
- Linux: `~/.local/share/ticktape/ticktape.db` (ou `$XDG_DATA_HOME/ticktape/ticktape.db`)
- Windows: `%APPDATA%\ticktape\ticktape.db`

## Como testar

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Licença

MIT. Veja `LICENSE`, `LEGAL.md` e `THIRD_PARTY.md`.

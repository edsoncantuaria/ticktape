# Progresso

## Estado atual

- Etapa A (core + CLI): concluída.
- Etapa B (GUI + testes): concluída.
- Etapa C (docs/CI/empacotamento): em andamento.

## Contagens reais

- Testes passando no workspace (`cargo test --workspace`): 29
  - `ticktape` (GUI/bin): 5
  - `ticktape-cli` (integração): 3
  - `ticktape-core` (domínio): 19
  - `ticktape-core` (contraste): 2
  - doc-tests: 0
- Idiomas de UI: 3 (en, pt-BR, es)
- Capturas geradas: 6 (`docs/screenshots`, 3 idiomas x 2 temas)

## Implementado

- Workspace Rust com `ticktape-core`, `ticktape` (GUI) e `ticktape-cli` (`ttape`).
- Domínio: projetos, apontamentos, uma entrada aberta por vez, proteção contra sobreposição, arredondamento só em relatório/exportação.
- SQLite com migração v1 e modo WAL.
- Relatórios dia/semana, exportação CSV/JSON/ICS/JSON de proposta, importação Toggl/Clockify por arquivo.
- Detecção de ociosidade por trait injetável: Windows (`GetLastInputInfo`), Linux X11 (`XScreenSaver`), Linux GNOME/Mutter (D-Bus). Fallback honesto quando indisponível.
- GUI iced/tiny-skia com telas Hoje/Semana/Projetos/Importar-Exportar/Ajustes/Sobre.
- Confirmações na própria interface (sem diálogo nativo).
- Recuperação de timer aberto ao reabrir.

## Pendências / limites conhecidos

- Build/release medidos ainda em registro final (`docs/revisao.md`).
- Ociosidade no Windows: implementação presente, **não testada** neste ambiente Linux.
- Atalho global: não registrado pelo app; `ttape serve-shortcut-help` documenta configuração no GNOME/KDE/Windows.
- Bandeja do sistema: não implementada (documentado).
- Empacotamento AppImage/.deb/MSI: não construído aqui; apenas documentado/CI.

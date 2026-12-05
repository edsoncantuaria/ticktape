# Ticktape

[English](README.md) · [Português](README.pt-BR.md) · Español

Registrador de tiempo de escritorio, local-first, para freelancers y equipos pequeños.

Ticktape es una aplicación de escritorio nativa (Rust + iced) con CLI complementaria (`ttape`). Registra proyectos y entradas de tiempo localmente en SQLite. Sin cuenta, sin nube, sin telemetría.

> Ticktape no es un sistema legal de control horario laboral.

## Inicio rápido

Salida esperada:

```console
$ ttape start "Acme redesign" "wireframes"
started	1	Acme redesign	2026-12-05T15:24:42.965392149+00:00
$ ttape status
running	1	Acme redesign	2026-12-05 15:24:42	00:00:00
$ ttape stop
stopped	1	00:00:00
```

## Qué se valida

- Un único temporizador activo: iniciar otro se rechaza y las entradas manuales no se solapan.
- La importación (Toggl, Clockify) muestra una vista previa y detecta duplicados antes de guardar.
- El redondeo solo aplica a informes y exportaciones, nunca al tiempo almacenado.
- La detección de inactividad avisa "no disponible" cuando ningún backend funciona, en lugar de fingir precisión.
- La lógica central tiene 41 pruebas automatizadas en el workspace, incluidas pruebas de capturas de la interfaz en los tres idiomas y los dos temas.

## Funciones

- Un temporizador a la vez (fichar entrada / detener)
- Proyectos (cliente, tarifa por hora, color, archivar)
- Edición manual con protección contra superposición
- Detección de inactividad (Windows / X11 / GNOME Mutter) con alternativa explícita de pausa manual
- Informes diarios y semanales (horas por día/proyecto, importe facturable)
- Exportación: CSV, JSON, ICS, JSON de propuesta/recibo
- Importación: CSV de Toggl y Clockify (vista previa + detección de duplicados)
- Base SQLite local (WAL) compartida por GUI y CLI
- Idiomas: inglés, portugués (Brasil), español
- Tema oscuro por defecto, tema claro opcional

## Compilación

Requisitos: Rust 1.88+ (edition 2024). En Linux pueden ser necesarias bibliotecas de desarrollo X11/Wayland usadas por iced/winit.

```bash
cargo build --release -p ticktape -p ticktape-cli
```

Binarios:
- `target/release/ticktape` (GUI)
- `target/release/ttape` (CLI)

## CLI

```bash
ttape start "Nombre del proyecto" "nota opcional"
ttape stop
ttape status
ttape today
ttape week
ttape export --format csv --from 2026-01-01 --to 2026-01-31 --out informe.csv
ttape import toggl.csv --apply
ttape serve-shortcut-help
```

`ttape status` sale con código 0 cuando hay un temporizador en curso y 1 cuando está detenido.

## Atajo global

Ticktape no registra un atajo global portátil dentro de la app (limitación de Wayland). Configure un atajo en su entorno de escritorio usando `ttape`. Vea:

```bash
ttape serve-shortcut-help
```

## Detección de inactividad (honesta)

- Windows: `GetLastInputInfo`.
- Linux X11: extensión XScreenSaver.
- Linux Wayland/GNOME: `org.gnome.Mutter.IdleMonitor` por D-Bus.
- Si ningún backend funciona, la app muestra: "Detección de inactividad no disponible en este entorno: use pausa manual." Sin precisión inventada.

Ticktape nunca captura pantalla, teclas, títulos de ventana ni contenido.

## Datos

Base de datos por defecto:
- Linux: `~/.local/share/ticktape/ticktape.db` (o `$XDG_DATA_HOME/ticktape/ticktape.db`)
- Windows: `%APPDATA%\ticktape\ticktape.db`

## Cómo probar

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Licencia

MIT. Vea `LICENSE`, `LEGAL.md` y `THIRD_PARTY.md`.

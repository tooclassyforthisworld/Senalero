# Señalero

Editor de señales de tránsito y nomenclatura vial de México. Rust + GPUI, tipografía México, exportación a SVG y DWG. **Versión 0.2.0: prototipo funcional, no validado para fabricación.**

```sh
# Debian/Ubuntu
sudo apt install libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfreetype-dev libfontconfig-dev mesa-vulkan-drivers
cargo run --release -p senalero -- examples/u-turn.senalero
cargo test
```

GPUI 0.3.0 necesita un Rust estable más reciente que 1.97 (usa `trim_prefix_suffix` y `drop_guard`). Con 1.97 se puede compilar así, solo para pruebas:

```sh
RUSTC_BOOTSTRAP=1 RUSTFLAGS="-Zcrate-attr=feature(trim_prefix_suffix,drop_guard)" cargo build
```

## Instalación en Linux

```sh
cargo build --release
./install.sh                                  # en ~/.local
sudo PREFIX=/usr/local ./install.sh           # para todo el sistema
./install.sh --uninstall                      # desinstala (con el mismo PREFIX)
```

Instala el ejecutable, el lanzador (`data/*.desktop`), los íconos y el tipo de archivo `application/x-senalero`, para que Señalero aparezca en el menú de aplicaciones y abra los archivos `.senalero` con doble clic.

## Sitio web

El sitio está en `docs/` (GitHub Pages: *Settings ▸ Pages*, rama `main`, carpeta `/docs`). Las señales del tutorial se regeneran con `cargo run -p senalero-core --example tutorial && python3 tools/esquemas_tutorial.py` (requiere fontTools, brotli y uharfbuzz).

## Estructura

- `crates/core`: modelo, maquetación en cm, SVG, DWG (crate `acadrust`), lector de .po.
- `crates/app`: interfaz GPUI.
- `po/`: plantilla `senalero.pot` y `es.po` (componente gettext bilingüe en Weblate: máscara `po/*.po`, plantilla `po/senalero.pot`).
- `help/`: ayuda integrada (F1). `examples/`: `cargo run -p senalero-core --example gallery`; nombres en uno y dos renglones (y `help/img/`): `--example names`; señales en puente (figura III.4-31): `--example gantry`.
- `docs/diseno.md`: diseño de interfaz. `docs/normativa.md`: qué está verificado y qué no.

## Licencias

Código: GPL-3.0-or-later. `crates/app/src/text_input.rs` deriva de un ejemplo de GPUI (Apache-2.0). `acadrust`: MPL-2.0. Tipografía México: dominio público (ver `assets/fonts/AUTHORS.txt`).

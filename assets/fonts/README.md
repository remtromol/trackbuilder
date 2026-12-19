# Bundled Typography

Place the following `.ttf` font files in this directory and build with `--features bundled-fonts` (or enable `bundled-fonts` in `Cargo.toml` default features):

- `Inter-Regular.ttf`
- `Inter-SemiBold.ttf`
- `JetBrainsMono-Regular.ttf`

`src/ui/theme.rs` loads them via `include_bytes!` when `bundled-fonts` is enabled, falling back cleanly to egui's built-in fonts during initial scaffolding.

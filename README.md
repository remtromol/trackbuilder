# FIM Circuit Studio 3D

100% native Rust desktop application (zero WebView, no Tauri, no Electron, no Node.js) for designing 1:1 scale motorcycle/motorsport circuits in a hybrid 2D CAD + 3D PBR workspace and exporting Godot 4.7.2 / Blender `.glb` models.

## Prerequisites

### Nobara Linux / Fedora (KDE Plasma Wayland)
```bash
sudo dnf install gcc-c++ clang mold pkg-config wayland-devel libxkbcommon-devel vulkan-loader-devel libxcb-devel
cargo install cargo-generate-rpm
```

### Windows 11 (`x86_64-pc-windows-msvc`)
- Install `rustup` (MSVC toolchain) + Visual Studio Build Tools (Desktop development with C++).
- Install WiX packager: `cargo install cargo-wix`

## Run & Build

```bash
# Fast incremental dev build (uses .cargo/config.toml mold / rust-lld)
cargo run

# Lint & Release build
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## Native Installers

```bash
# Nobara / Fedora RPM
strip -s target/release/fim-circuit-studio
cargo generate-rpm
rpm -qpl target/generate-rpm/*.rpm

# Windows MSI
cargo wix --no-build
```

## Bundled Fonts

Drop `Inter-Regular.ttf`, `Inter-SemiBold.ttf`, and `JetBrainsMono-Regular.ttf` into `assets/fonts/` and enable the `bundled-fonts` feature in `Cargo.toml`.

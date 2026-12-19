# FIM Circuit Studio 3D — Finalized Architecture & Handoff Spec

## Locked-In Architectural Decisions
- **Packaging & CI:** Native `.rpm` (`cargo-generate-rpm` in `fedora:latest` container) + Windows `.msi` (`cargo-wix`), `.desktop`/`.svg`/`.ico` assets, `windows_subsystem = "windows"`, and `.github/workflows/release.yml` on `v*` tags.
- **Linkers & Persistence:** Committed `.cargo/config.toml` (`rust-lld.exe` on Windows, `clang` + `mold` on Linux/CI) and `directories::ProjectDirs` for last folder, window/splitter layout, and crash-recovery autosave (with startup Restore/Discard modal prompt).
- **Barrier-to-Track Pairing & Infield:** Freeform `BarrierPoint`s project to their nearest track centerline parameter `s` to slice matching track-edge spans for `earcutr` runoff triangulation; infield auto-fills as interpolated grass stitched to inner barrier heights.
- **Overpass Crossing Behavior:** Upper bridge zone (`±25 m` margin, clearance `>= 5.5 m`) suppresses runoffs/hills/kerbs and uses `1.5 m` shoulders + concrete parapets (no piers); lower pass-under keeps normal runoffs/barriers with terrain cut out only under the bridge footprint.
- **Kerb Storage & Elevation Smoothing:** Strictly manual kerbs stored as normalized loop arc-length intervals `(side, s_start, s_end, profile)`; Gaussian elevation smoothing (`sigma` 2–12, default 6) is non-destructive at spline-sampling time.
- **Interactive 3D Rebuild Cadence:** Live-rebuild track, kerbs, and barriers during 2D drags; defer `Terrain_Bowl`, ~210 instanced trees, and `-colonly` preview until pointer-up.
- **Godot 4.7.2 `.glb` Export:** Auto-recenter/rotate on export so Start/Finish is always at `(0, 0, 0)` facing `-Z`; embed 1024×1024 Albedo PNGs + scalar roughness/metallic factors; export 4 sector meshes + 5 empty `Node3D` timing/spawn markers (`StartFinish_Spawn`, `Sector_1_Gate`..`Sector_4_Gate`) + 6 split `-colonly` collider meshes (`TrackBarriers-colonly` as a smooth 2.5m-tall catch wall).
- **Minimap Export & Undo:** Clean transparent-background game-HUD `.svg`/`.png` minimaps; 50-step pointer-up/commit `CircuitProject` Undo/Redo stack; translucent egui chrome with `Stroke::NONE` and no custom blur shader.

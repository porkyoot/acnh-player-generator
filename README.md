# 🍃 acnh-player-generator

> 🏝️ A cozy, fast **Rust + wgpu** wardrobe studio and rigged `.glb` character exporter built for use with your own local asset dump from a famous cute animal island life-sim game on Switch.

![Rust Edition 2024](https://img.shields.io/badge/Rust-2024_Edition-2e8656?style=flat-square&logo=rust&logoColor=fcfaf5)
![License MIT or Apache-2.0](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-60a9d6?style=flat-square)
![GUI egui and wgpu](https://img.shields.io/badge/3D_Studio-egui_%2B_wgpu-3a3026?style=flat-square)
![Unsafe Forbid](https://img.shields.io/badge/unsafe-forbidden-2e8656?style=flat-square)

---

## ✨ Features

- **Real-time 3D wardrobe studio** — Browse hair, headwear, accessories, tops, bottoms, socks, shoes, bags, and handheld items on a cozy grassy pedestal with turntable view, wireframe toggle, and soft 3-point island lighting.
- **Full face & style customization** — Pick from 8 skin tones, 16 hair colors, 8 eye iris colors, 3 nose shapes, cheek blush presets, custom eye/mouth styles, and auto cap-compatible hair switching.
- **Poses & reaction emotes** — Preview and export 10 skeletal poses (`tpose`, `relaxed`, `wave`, `cheer`, `hold_tool`, `think`, `surprise`, `shy`, `sit`, `sleep`) and 11 facial expressions (`neutral`, `happy`, `joy`, `glee`, `surprised`, `angry`, `sad`, `sleepy`, `smug`, `shy`, `curious`).
- **Rigged glTF 2.0 (`.glb`) export** — Merge Collada skeletons, reconstruct tangent-space `+Z` normal channels from 2-channel BC5 maps, apply `Mix.R` skin-mask blending, and emit clean rigged `.glb` files both interactively and headlessly.
- **Fine-tune transforms & presets** — Adjust per-slot position offsets, yaw, and scale, then save and reload named outfit presets.
- **Bilingual UI** — Built-in English (`en`) and French (`fr`) Fluent localization dictionaries.
- **Strict Rust quality** — Zero `unsafe`, zero `.unwrap()`/`.expect()`/`panic!()`, acyclic workspace crate boundaries, and automated static governance.

## 🧰 Requirements

- A Rust toolchain compatible with **Edition 2024** (locked in [mise.toml](./mise.toml))
- A GPU backend supported by `wgpu` (Vulkan, Metal, or DX12; software/headless rendering supported for `render-ui`)
- Optional developer tooling via `mise` / `Taskfile.yml`: `task`, `lefthook`, `taplo`, `cargo-nextest`, `cargo-deny`, `cargo-mutants`, `garde`
- **Your own legally obtained local asset dump** (no game assets are distributed with or linked from this repository)

## 🚀 Quick Start

### Launch the interactive 3D Studio

```bash
cargo run --release -p acnh-app --bin acnh-wardrobe -- --dump-dir path/to/your/dump
```

Or with the included [Taskfile.yml](./Taskfile.yml):

```bash
task run -- --dump-dir path/to/your/dump
```

### Export a rigged `.glb` headlessly

```bash
cargo run --release -p acnh-app --bin acnh-wardrobe -- \
  --dump-dir path/to/your/dump \
  export \
  --out exports/player_outfit.glb \
  --skin-tone 1 \
  --hair-color 1 \
  --eye-color 0 \
  --hair PlayerHair00 \
  --cap CapHatAcorn0 \
  --pose wave \
  --expression joy
```

### Render a headless studio screenshot

```bash
task render:ui
```

## 🎛️ CLI Options

| Flag | Default | Description |
| :--- | :--- | :--- |
| `--dump-dir` | `ACNH2.0` | Path to your local extracted asset folder (global flag) |
| `--out` | `exports/player_outfit.glb` | Destination `.glb` path for `export` |
| `--skin-tone` | `1` | Skin tone index (`0..=7`) |
| `--hair-color` | `1` | Hair color index (`0..=15`) |
| `--eye-color` | `0` | Eye iris color index (`0..=7`) |
| `--nose` | `0` | Nose shape (`0`, `1`, or `2`) |
| `--cheek` | `1` | Cheek blush (`0` = none, `1..=3` = blush styles) |
| `--eye` / `--mouth` | default | Optional eye or mouth style ID |
| `--hair`, `--cap`, `--accessory` | none | Head-slot model variant IDs |
| `--top`, `--bottom`, `--socks`, `--shoes`, `--bag`, `--handheld` | none | Outfit-slot model variant IDs |
| `--pose` | `relaxed` | Skeletal pose slug |
| `--expression` | `neutral` | Facial expression slug |

## 🎨 Cozy Palette

The studio UI uses warm parchment cards, crisp leaf green accents, and soft sky tones defined in [crates/acnh-tokens/src/palette.rs](./crates/acnh-tokens/src/palette.rs):

| Token | RGB | Role |
| :--- | :--- | :--- |
| `BG_CANVAS` | `246, 241, 227` | Warm cream canvas backdrop |
| `BG_PANEL` | `238, 231, 212` | Parchment side panel surface |
| `BG_CARD` | `252, 249, 240` | Soft item card surface |
| `BG_CARD_ACTIVE` | `212, 238, 215` | Equipped item highlight |
| `ACCENT_LEAF` | `46, 134, 86` | Signature leaf green primary accent |
| `ACCENT_SKY` | `96, 169, 214` | Warm sky blue secondary accent |
| `TEXT_PRIMARY` | `58, 48, 38` | Dark roast ink body text |
| `TEXT_MUTED` | `122, 108, 92` | Warm cocoa secondary text |

## 🏗️ Architecture

The workspace is structured as a strict acyclic DAG enforcing **Functional Core, Imperative Shell** — pure I/O-free crates handle domain rules, tokens, Collada parsing, and glTF encoding, while disk/GPU concerns stay isolated in `acnh-io` and `acnh-app`.

```mermaid
flowchart LR
  app["acnh-app\n(egui + wgpu + CLI)"]
  io["acnh-io\n(scan, PNG, BC5, cache)"]
  export["acnh-export\n(rigged .glb encoder)"]
  collada["acnh-collada\n(DAE parser & merger)"]
  core["acnh-core\n(#![no_std] domain)"]
  tokens["acnh-tokens\n(#![no_std] palette)"]
  i18n["acnh-i18n\n(en / fr Fluent)"]

  app --> io
  app --> tokens
  app --> i18n
  app --> core
  io --> export
  io --> collada
  io --> core
  export --> collada
  export --> core
  collada --> core
```

| Crate | Responsibility |
| :--- | :--- |
| `acnh-core` | Pure `#![no_std]` wardrobe domain types, slots, pairing rules, expressions, and poses |
| `acnh-tokens` | Pure `#![no_std]` design tokens for UI surfaces, layout, and character tints |
| `acnh-i18n` | Pure localization loader backed by `locales/en.ftl` and `locales/fr.ftl` |
| `acnh-collada` | Pure Collada parser, skeleton merger, body visibility filter, and pose evaluator |
| `acnh-export` | Pure rigged glTF 2.0 (`.glb`) binary packer and material builder |
| `acnh-io` | Filesystem scanner, texture/normal-map processing, pedestal props, and outfit storage |
| `acnh-app` | Desktop 3D studio GUI and headless `export` / `render-ui` CLI binary |

## 🛠️ Development & Quality Gates

All checks are wired into [Taskfile.yml](./Taskfile.yml) and [lefthook.yml](./lefthook.yml):

```bash
task fmt      # Check rustfmt and taplo formatting
task lint     # Run clippy (-D warnings) and garde check
task audit    # Check dependencies and licenses with cargo-deny
task test     # Run workspace tests with cargo-nextest
task check    # Run fmt, lint, audit, and test together
```

## 📁 Local Asset Layout

Place your own extracted asset dump at `./ACNH2.0/` (already listed in [.gitignore](./.gitignore)) or pass `--dump-dir /path/to/dump`. Generated `.glb` files and rendered previews are written to `./exports/` (also gitignored).

## ⚖️ Disclaimer

This project is an independent, fan-made open-source tool created for learning and personal 3D workflow use. It is **not** affiliated with, endorsed by, sponsored by, or connected to the creators, publishers, or rights holders of the famous cute animal island life-sim game on Switch.

No game assets, textures, models, audio, fonts, icons, or proprietary data are included in, bundled with, or linked from this repository. Users must supply their own legally obtained files locally.

## 📄 License

Licensed under either of **MIT** or **Apache-2.0**, at your option.

# Third-Party Notices

This document lists the third-party open-source libraries, build tools, embedded binaries, icons, and fonts used by **Klippy**. Exact resolved versions and licenses were extracted from `package-lock.json` and `src-tauri/Cargo.lock`. Full license texts and copyright notices are stored in [`/licenses`](./licenses).

---

## 1. Copyleft & Weak-Copyleft License Flags

- **No GPL / AGPL / Non-Commercial dependencies** are present in `package-lock.json` or `src-tauri/Cargo.lock`.
- **Weak File-Level Copyleft (`MPL-2.0`):**
  - `nucleo-matcher` (`0.3.1`, direct Rust dependency) and transitive Rust crates `cssparser` (`0.38.0`), `cssparser-macros` (`0.7.1`), `selectors` (`0.41.0`), `dtoa-short` (`0.3.5`), and `option-ext` (`0.2.0`) are licensed under **MPL-2.0**.
  - `lightningcss` (`1.33.0` and platform-specific prebuilt binaries, pulled transitively by `@tailwindcss/vite` at **build time only**) is licensed under **MPL-2.0**.
  - **How MPL-2.0 affects this project:** MPL-2.0 is a file-level weak copyleft license. You may compile and distribute unmodified MPL-2.0 crates/files inside an MIT-licensed application without re-licensing your own code under MPL-2.0, provided you retain the MPL-2.0 notices/license text (included in [`/licenses`](./licenses)) and make any modifications *to those MPL-2.0 files themselves* available under MPL-2.0.
- **Disjunctive License Including LGPL (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`):**
  - `r-efi` (`5.3.0` and `7.2.0`, transitive Rust crate) is dual/tri-licensed under `MIT OR Apache-2.0 OR LGPL-2.1-or-later`. Because it is disjunctive (`OR`), Klippy uses it under **MIT** or **Apache-2.0**, avoiding LGPL requirements.

---

## 2. Fonts, Icons, Binaries & Code Snippets

| Item | Version | Purpose | License | Origin / URL | Distribution |
| :--- | :--- | :--- | :--- | :--- | :--- |
| System UI Sans / Monospace Fonts | OS-provided | UI typography (no third-party font files bundled) | N/A | OS system fonts | Referenced by CSS only |
| App Icons (`src-tauri/icons/*`) | `0.1.0` | Application & tray icons generated via `tauri icon` from an original PNG | MIT (project own work) | Generated in-repo | Bundled in repo |
| UI Vector Icons (`lucide-react`) | `1.94.0` | UI icons (star, search, copy, trash, settings, etc.) | ISC | https://lucide.dev | Installed as npm dependency |
| SQLite C Amalgamation (`libsqlite3-sys`) | `0.37.0` | Embedded SQLite engine compiled via `rusqlite` `bundled` feature | Public Domain (SQLite) / MIT (`libsqlite3-sys` wrapper) | https://github.com/rusqlite/rusqlite | Compiled from dependency (`licenses/rust-libsqlite3-sys-0.37.0-LICENSE.txt`) |
| Third-Party Code Snippets | None | No external code snippets copied into this repository | N/A | N/A | None |

---

## 3. Direct Rust Dependencies (`src-tauri/Cargo.toml`)

All Rust dependencies below are installed via Cargo (`Cargo.lock`) and compiled into the application binary (not vendored in the repo).

| Name | Version | Purpose | License | Official URL | License File |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `aes-gcm` | `0.10.3` | AES-256-GCM authenticated encryption at rest | Apache-2.0 OR MIT | https://github.com/RustCrypto/AEADs | `licenses/rust-aes-gcm-0.10.3-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `base64` | `0.22.1` | Base64 encoding for keyring keys and image data URLs | MIT OR Apache-2.0 | https://github.com/marshallpierce/rust-base64 | `licenses/rust-base64-0.22.1-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `clipboard-rs` | `0.3.6` | Cross-platform clipboard monitoring, multi-format read/write | MIT | https://github.com/ChurchTao/clipboard-rs | `licenses/rust-clipboard-rs-0.3.6-LICENSE.txt` |
| `enigo` | `0.6.1` | Cross-platform paste keystroke simulation (`Ctrl+V` / `Cmd+V`) | MIT | https://github.com/enigo-rs/enigo | `licenses/rust-enigo-0.6.1-LICENSE.txt` |
| `hex` | `0.4.3` | Hex encoding for SHA-256 content hashes | MIT OR Apache-2.0 | https://github.com/KokaKiwi/rust-hex | `licenses/rust-hex-0.4.3-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `image` | `0.25.10` | PNG normalization, dimension validation, and thumbnail generation | MIT OR Apache-2.0 | https://github.com/image-rs/image | `licenses/rust-image-0.25.10-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `keyring` | `3.6.3` | OS credential storage (Windows Credential Manager, macOS Keychain, Linux Secret Service / keyutils) | MIT OR Apache-2.0 | https://github.com/hwchen/keyring-rs | `licenses/rust-keyring-3.6.3-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `nucleo-matcher` | `0.3.1` | Fast in-memory fuzzy search (**FLAGGED: weak copyleft**) | **MPL-2.0** | https://github.com/helix-editor/nucleo | `licenses/rust-nucleo-matcher-0.3.1-LICENSE.txt` |
| `parking_lot` | `0.12.5` | Fast synchronization primitives (`Mutex`) | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot | `licenses/rust-parking_lot-0.12.5-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `rand` | `0.8.8` | CSPRNG (`OsRng`) for 256-bit keys and 96-bit GCM nonces | MIT OR Apache-2.0 | https://github.com/rust-random/rand | `licenses/rust-rand-0.8.8-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `rusqlite` | `0.39.0` | Ergonomic SQLite bindings (`bundled` feature) | MIT | https://github.com/rusqlite/rusqlite | `licenses/rust-rusqlite-0.39.0-LICENSE.txt` |
| `serde` | `1.0.230` | Serialization / deserialization framework | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | `licenses/rust-serde-1.0.230-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `serde_json` | `1.0.157` | JSON config & IPC payload serialization | MIT OR Apache-2.0 | https://github.com/serde-rs/json | `licenses/rust-serde_json-1.0.157-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `sha2` | `0.10.9` | SHA-256 hashing for deduplication & AAD binding | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes | `licenses/rust-sha2-0.10.9-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `tauri` | `2.13.1` | Desktop application runtime, WebView, and system tray | Apache-2.0 OR MIT | https://tauri.app/ (https://github.com/tauri-apps/tauri) | `licenses/rust-tauri-2.13.1-LICENSE-MIT.txt`, `LICENSE-APACHE-2.0` |
| `tauri-build` | `2.8.1` | Build-time Tauri codegen & resource embedding | Apache-2.0 OR MIT | https://tauri.app/ (https://github.com/tauri-apps/tauri) | `licenses/rust-tauri-build-2.8.1-LICENSE-MIT.txt`, `LICENSE-APACHE-2.0` |
| `tauri-plugin-autostart` | `2.7.0` | Cross-platform Start at Login integration | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace | `licenses/rust-tauri-plugin-autostart-2.7.0-LICENSE_MIT.txt`, `LICENSE_APACHE-2.0` |
| `tauri-plugin-global-shortcut` | `2.4.1` | Custom global keyboard shortcut registration | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace | `licenses/rust-tauri-plugin-global-shortcut-2.4.1-LICENSE_MIT.txt`, `LICENSE_APACHE-2.0` |
| `tauri-plugin-single-instance` | `2.5.5` | Single-instance process guard | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace | `licenses/rust-tauri-plugin-single-instance-2.5.5-LICENSE_MIT.txt`, `LICENSE_APACHE-2.0` |
| `thiserror` | `2.0.21` | Structured error derivation | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | `licenses/rust-thiserror-2.0.21-LICENSE-MIT.txt`, `LICENSE-APACHE` |
| `windows` (Windows target only) | `0.61.3` | Windows Shell thumbnail extraction (`IShellItemImageFactory`) | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs | `licenses/rust-windows-0.61.3-license-mit.txt`, `license-apache-2.0` |
| `zeroize` | `1.9.2` | Zeroing sensitive keys and decrypted clip buffers in RAM | Apache-2.0 OR MIT | https://github.com/RustCrypto/utils | `licenses/rust-zeroize-1.9.2-LICENSE-MIT.txt`, `LICENSE-APACHE` |

---

## 4. Direct Frontend & Build Dependencies (`package.json`)

All JavaScript/TypeScript dependencies below are installed via npm (`package-lock.json`).

| Name | Version | Purpose | License | Official URL | License File |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `@tauri-apps/api` | `2.13.0` | Frontend IPC (`invoke`, `listen`) bindings for Tauri | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri | `licenses/npm-tauri-apps-api-LICENSE-MIT.txt`, `LICENSE-APACHE-2.0` |
| `@tauri-apps/cli` | `2.13.1` | Build & icon generation CLI (dev dependency) | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri | `licenses/npm-tauri-apps-cli-LICENSE-MIT.txt`, `LICENSE-APACHE-2.0` |
| `@tauri-apps/plugin-autostart` | `2.7.0` | Frontend bindings for autostart plugin | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace | `licenses/npm-tauri-apps-plugin-autostart-LICENSE.spdx.txt` |
| `@tauri-apps/plugin-global-shortcut` | `2.4.1` | Frontend bindings for global-shortcut plugin | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace | `licenses/npm-tauri-apps-plugin-global-shortcut-LICENSE.spdx.txt` |
| `@tailwindcss/vite` | `4.3.5` | Local Tailwind CSS Vite plugin (dev/build dependency) | MIT | https://tailwindcss.com | `licenses/npm-tailwindcss-vite-LICENSE.txt` |
| `@types/react` | `19.3.4` | TypeScript type definitions for React (dev dependency) | MIT | https://github.com/DefinitelyTyped/DefinitelyTyped | `licenses/npm-types-react-LICENSE.txt` |
| `@types/react-dom` | `19.3.0` | TypeScript type definitions for ReactDOM (dev dependency) | MIT | https://github.com/DefinitelyTyped/DefinitelyTyped | `licenses/npm-types-react-dom-LICENSE.txt` |
| `@vitejs/plugin-react` | `6.3.1` | Vite React integration (dev dependency) | MIT | https://github.com/vitejs/vite-plugin-react | `licenses/npm-vitejs-plugin-react-LICENSE.txt` |
| `lucide-react` | `1.94.0` | Vector UI icons | ISC | https://lucide.dev | `licenses/npm-lucide-react-LICENSE.txt` |
| `react` | `19.3.1` | UI component library | MIT | https://react.dev/ | `licenses/npm-react-LICENSE.txt` |
| `react-dom` | `19.3.1` | React DOM renderer | MIT | https://react.dev/ | `licenses/npm-react-dom-LICENSE.txt` |
| `tailwindcss` | `4.3.5` | Utility CSS framework compiled offline at build time | MIT | https://tailwindcss.com | `licenses/npm-tailwindcss-LICENSE.txt` |
| `typescript` | `5.9.3` | Static type checking (dev dependency) | Apache-2.0 | https://www.typescriptlang.org/ | `licenses/npm-typescript-LICENSE.txt.txt` |
| `vite` | `8.4.4` | Local frontend bundler (dev dependency) | MIT | https://vite.dev/ (VERIFY URL if redirected from vitejs.dev) | `licenses/npm-vite-LICENSE.md.txt` |

---

## 5. Transitive Dependency License Summary

- **Rust (`src-tauri/Cargo.lock`, resolved by `cargo metadata`):**
  - Predominantly `MIT`, `Apache-2.0`, `MIT OR Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `BSL-1.0`, `0BSD`, `CC0-1.0`, `Unlicense`, and `Unicode-3.0`.
  - Transitive `MPL-2.0` crates: `cssparser` (`0.38.0`), `cssparser-macros` (`0.7.1`), `dtoa-short` (`0.3.5`), `option-ext` (`0.2.0`), `selectors` (`0.41.0`) — license files for `cssparser`, `cssparser-macros`, `dtoa-short`, and `option-ext` are included in [`/licenses`](./licenses); `selectors` (`0.41.0`, https://github.com/servo/stylo) declares `MPL-2.0` in its crate manifest without a standalone `LICENSE` file in the crate archive (**VERIFY** upstream LICENSE file in `servo/stylo` if redistributing source).
  - Transitive `MIT OR Apache-2.0 OR LGPL-2.1-or-later` crate: `r-efi` (`5.3.0`, `7.2.0`, https://github.com/r-efi/r-efi) — used under the permissive `MIT` / `Apache-2.0` option; no standalone `LICENSE` file is shipped in the crate archive (**VERIFY** upstream repo if needed).
- **npm (`package-lock.json`):**
  - Predominantly `MIT`, `Apache-2.0`, `Apache-2.0 OR MIT`, `ISC`, `BSD-3-Clause`, `0BSD`, and `BlueOak-1.0.0`.
  - Transitive build-time `MPL-2.0` package: `lightningcss` (`1.33.0` + platform binaries) — license included in `licenses/npm-lightningcss-LICENSE.txt`.

> Run `cargo metadata --format-version 1` (in `src-tauri`) or `npx license-checker` before publishing any release build to re-verify transitive licenses after dependency updates.

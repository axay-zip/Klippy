# Klippy

A fast, strictly offline, encrypted cross-platform clipboard manager for **Windows, macOS, and Linux**, built with **Tauri v2 (Rust)** and **React + TypeScript + Tailwind CSS**.

Klippy preserves your default OS copy/paste bindings (`Ctrl+V` / `Cmd+V` / `Win+V`) and lets you choose between:
- **System Tray / Menu Bar (Copy Mode):** Click the tray icon or pick from the *Recent Clips* submenu to copy an item back onto your clipboard, then paste manually anywhere with your normal shortcut.
- **Custom Global Shortcut (Floating Quick-Paste Mode):** Bind your own shortcut (e.g. `Ctrl+Shift+V`, `Alt+Shift+C`, or any custom modifier + key) to open a floating keyboard-first overlay that pastes right into your active window.

---

## Features

- **Strictly Offline & Isolated:** Zero network crates, no remote fonts/CDNs, `connect-src 'none'` CSP, `freezePrototype: true`, and single-instance enforcement.
- **Encrypted at Rest (AES-256-GCM):** Every clip payload, preview string, plain-text fallback, and image thumbnail is encrypted with unique 96-bit CSPRNG nonces and column/record AAD binding. The 256-bit master key is stored in the OS keyring (`Windows Credential Manager`, `macOS Keychain`, or `Linux Secret Service / keyutils`, with an explicit `0600` keyfile fallback if no keyring daemon is running).
- **Multi-Format Capture:** Plain text & URLs, normalized PNG images (with thumbnails and dimension-bomb caps), rich text (HTML/RTF with plain-text fallback), file lists, and custom formats.
- **Media File Thumbnails:** Generates compact encrypted thumbnails when copying image files (`.png`, `.jpg`, `.jpeg`, `.webp`, `.bmp`, `.gif`) across all OSes, and extracts native Explorer thumbnails for video/audio/media files on Windows.
- **Password Manager Protection & Loop Prevention:** Automatically skips concealed clipboard hints (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `org.nspasteboard.ConcealedType`, `x-kde-passwordManagerHint`) and prevents self-paste duplicate loops.
- **Keyboard-First UX:** Instant in-memory fuzzy search (`nucleo-matcher`), one-key **Favorites Only** toggle (`Tab` by default, configurable), `Shift+Enter` Paste as Plain Text, `Ctrl/Cmd+1..9` quick paste, `Ctrl/Cmd+D` star/unstar, and Dark/Light themes.

---

## Requirements

- **Node.js** `20+` and `npm`
- **Rust** toolchain (`rustc` / `cargo`, edition 2021)
- **Platform prerequisites for Tauri v2:**
  - **Windows:** Microsoft Edge WebView2 (preinstalled on Windows 10/11) and Visual Studio C++ Build Tools.
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`). Grant **Accessibility** permission to Klippy if using automatic `Cmd+V` paste simulation.
  - **Linux:** `libwebkit2gtk-4.1-dev`, `libappindicator3-dev` (or `libayatana-appindicator3-dev`), `librsvg2-dev`, `libssl-dev`, `libxdo-dev` (for `enigo` on X11), and a Secret Service daemon (optional fallback exists). On Wayland, global paste injection is blocked by compositor security, so Klippy copies the item to the clipboard cleanly for manual `Ctrl+V`.

---

## Installation & Running

1. **Clone the repository and install frontend dependencies:**
   ```bash
   git clone https://github.com/axay-zip/Klippy.git
   cd Klippy
   npm install
   ```
2. **Copy `.env.example` (optional — Klippy runs out of the box with no env file):**
   ```bash
   cp .env.example .env
   ```
3. **Run in development mode:**
   ```bash
   npm run tauri dev
   ```
4. **Build a release binary / installer:**
   ```bash
   npm run tauri build
   ```
   *(Use `npx tauri build --no-bundle` if you only want the standalone executable without platform installers.)*

5. **Run unit tests and linter:**
   ```bash
   npm run build
   cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test
   ```

6. **Run the live clipboard tests (optional):** these check capture and write-back of text, HTML, images, and files against the real OS clipboard, so they need a desktop session and **overwrite whatever you have copied**.
   ```bash
   cd src-tauri && cargo test --test live_clipboard -- --ignored --test-threads=1
   ```

> **macOS, building from source:** after each rebuild, macOS may ask again for keychain access (Klippy finishes starting only once you answer) and for Accessibility permission, because an unsigned build counts as a new app.

---

## Configuration & Environment Variables

All user preferences (custom shortcut, favorites filter key, Start at Login, retention limit, max item size, theme, and auto-paste behavior) are managed inside the **Settings** modal and persisted locally in `config.json`.

Optional environment variables (see [`.env.example`](./.env.example)):

| Variable | Purpose | Default |
| :--- | :--- | :--- |
| `TAURI_DEV_HOST` | Host/IP for the Vite dev server during remote or VM development | `localhost` |
| `KLIPPY_DATA_DIR` | Override directory for `clips.db` (and fallback `master.key`) | OS App Data directory |
| `KLIPPY_CONFIG_DIR` | Override directory for `config.json` | OS App Config directory |
| `KLIPPY_KEYRING_SERVICE` | OS keyring service identifier | `com.klippy.clipboard` |
| `KLIPPY_KEYRING_ACCOUNT` | OS keyring account slot name | `master-key` |
| `RUST_LOG` | Optional Rust log verbosity (`error`, `warn`, `info`, `debug`) | `warn` |

---

## Short Usage Example

1. Launch Klippy — it starts silently in the **system tray / menu bar** and monitors clipboard copies offline.
2. **Option A (Tray Copy Mode):** Click the tray icon (or open *Recent Clips* in its right-click menu), select a clip to copy it back to your clipboard, then paste manually with `Ctrl+V` / `Cmd+V`.
3. **Option B (Floating Paste Mode):** Press your custom shortcut (default `Ctrl+Shift+V` on Windows/Linux, `Command+Shift+V` on macOS — rebindable in **Settings**).
   - Type to fuzzy-search.
   - Press `Tab` (single key press) to filter **Favorites Only**.
   - Press `Enter` to paste directly into the previous window (or `Shift+Enter` to paste as plain text).

---

## Project Structure

```text
Klippy/
├── src/                        # React + TypeScript + Tailwind UI
│   ├── components/             # SearchBar, ClipList, ClipPreview, SettingsModal, ShortcutRecorder
│   ├── hooks/                  # Keyboard navigation hook
│   └── App.tsx
├── src-tauri/                  # Rust backend
│   ├── capabilities/           # Minimal Tauri v2 capability allowlist
│   ├── icons/                  # Generated desktop & tray icons
│   ├── src/
│   │   ├── clipboard.rs        # Watcher, multi-format capture, media thumbnails, self-paste guard
│   │   ├── commands.rs         # Tauri IPC commands & custom shortcut registration
│   │   ├── config.rs           # Persistent local settings
│   │   ├── crypto.rs           # OS keyring + AES-256-GCM encryption + zeroization
│   │   ├── db.rs               # Encrypted SQLite storage & pruning
│   │   ├── paste.rs            # Cross-platform paste simulation & Wayland fallback
│   │   ├── search.rs           # In-memory nucleo fuzzy search
│   │   └── lib.rs              # App setup, tray menu & plugins
│   └── Cargo.toml
├── licenses/                   # Third-party copyright & license texts
├── THIRD-PARTY-NOTICES.md      # Full dependency & license inventory
└── LICENSE                     # MIT License
```

---

## Acknowledgements

Klippy is built on top of these open-source projects (full versions, licenses, and notice texts are documented in [`THIRD-PARTY-NOTICES.md`](./THIRD-PARTY-NOTICES.md)):

- [Tauri](https://tauri.app/) & Tauri Plugins (`global-shortcut`, `autostart`, `single-instance`) — cross-platform desktop runtime
- [React](https://react.dev/), [TypeScript](https://www.typescriptlang.org/), [Vite](https://vite.dev/), and [Tailwind CSS](https://tailwindcss.com/) — frontend UI & build tooling
- [Lucide](https://lucide.dev/) — UI icons
- [rusqlite](https://github.com/rusqlite/rusqlite) & [SQLite](https://www.sqlite.org/) — embedded local database
- [RustCrypto `aes-gcm`](https://github.com/RustCrypto/AEADs), [`sha2`](https://github.com/RustCrypto/hashes), and [`zeroize`](https://github.com/RustCrypto/utils) — encryption, hashing, and memory hygiene
- [keyring-rs](https://github.com/hwchen/keyring-rs) — OS credential storage
- [clipboard-rs](https://github.com/ChurchTao/clipboard-rs) — cross-platform clipboard monitoring and multi-format I/O
- [image-rs](https://github.com/image-rs/image) — PNG normalization and thumbnail generation
- [enigo](https://github.com/enigo-rs/enigo) — cross-platform paste input simulation
- [nucleo](https://github.com/helix-editor/nucleo) (`nucleo-matcher`) — high-speed fuzzy matching
- [windows-rs](https://github.com/microsoft/windows-rs) — Windows Shell media thumbnail extraction

---

## License

Licensed under the [MIT License](./LICENSE).

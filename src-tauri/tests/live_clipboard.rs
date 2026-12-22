//! End-to-end tests against the real OS clipboard.
//!
//! They overwrite whatever is currently copied and need a desktop session, so they are
//! ignored by default. Run them with:
//!
//! ```bash
//! cargo test --test live_clipboard -- --ignored --test-threads=1
//! ```

use std::sync::Arc;
use std::time::{Duration, Instant};

use clipboard_rs::common::RustImage;
use clipboard_rs::{
    Clipboard, ClipboardContent, ClipboardContext, RustImageData, WatcherShutdown,
};
use klippy_lib::clipboard::{start_watcher, write_payload_to_clipboard, SelfPasteGuard};
use klippy_lib::config::AppConfig;
use klippy_lib::crypto::CryptoService;
use klippy_lib::db::{ClipDb, ClipKind, ClipSummary};
use parking_lot::Mutex;

/// Longer than the watcher's polling interval, so an unwanted capture would have landed.
const SETTLE: Duration = Duration::from_millis(1200);

struct Harness {
    db: Arc<ClipDb>,
    config: Arc<Mutex<AppConfig>>,
    guard: Arc<SelfPasteGuard>,
    ctx: ClipboardContext,
    shutdown: Option<WatcherShutdown>,
}

impl Harness {
    fn start() -> Self {
        let crypto = Arc::new(CryptoService::from_raw_key([7u8; 32]));
        let db = Arc::new(ClipDb::open_in_memory(crypto).unwrap());
        let config = Arc::new(Mutex::new(AppConfig::default()));
        let guard = Arc::new(SelfPasteGuard::new());
        let shutdown = start_watcher(
            Arc::clone(&db),
            Arc::clone(&config),
            Arc::clone(&guard),
            || {},
        );
        assert!(shutdown.is_some(), "clipboard watcher failed to start");
        std::thread::sleep(SETTLE);
        db.clear_all().unwrap();
        Self {
            db,
            config,
            guard,
            ctx: ClipboardContext::new().unwrap(),
            shutdown,
        }
    }

    fn wait_for_single_clip(&self) -> ClipSummary {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            let mut clips = self.db.list_all_summaries().unwrap();
            if !clips.is_empty() {
                assert_eq!(clips.len(), 1, "one copy must produce one clip");
                return clips.remove(0);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("copied content was never captured");
    }

    /// Puts a stored clip back on the clipboard and checks Klippy does not re-capture it.
    fn write_back(&self, id: i64, plain_only: bool) {
        let payload = self.db.get_payload(id).unwrap();
        write_payload_to_clipboard(&payload, plain_only, &self.guard).unwrap();
        std::thread::sleep(SETTLE);
        let clips = self.db.list_all_summaries().unwrap();
        assert_eq!(clips.len(), 1, "own clipboard write was captured as a new clip");
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            shutdown.stop();
        }
    }
}

#[test]
#[ignore = "overwrites the system clipboard"]
fn text_is_captured_and_written_back() {
    let h = Harness::start();
    let text = "https://example.com/ünïcode 🎉\nsecond line";
    h.ctx.set_text(text.to_string()).unwrap();

    let clip = h.wait_for_single_clip();
    assert_eq!(clip.kind, ClipKind::Text);
    assert_eq!(clip.meta_info.as_deref(), Some("URL"));

    h.write_back(clip.id, false);
    assert_eq!(h.ctx.get_text().unwrap(), text);
}

#[test]
#[ignore = "overwrites the system clipboard"]
fn html_is_captured_and_written_back_rich_or_plain() {
    let h = Harness::start();
    h.ctx
        .set(vec![
            ClipboardContent::Html("<b>hello</b> world".into()),
            ClipboardContent::Text("hello world".into()),
        ])
        .unwrap();

    let clip = h.wait_for_single_clip();
    assert_eq!(clip.kind, ClipKind::Rich);
    assert_eq!(clip.preview_text, "hello world");

    h.write_back(clip.id, false);
    assert!(h.ctx.get_html().unwrap().contains("<b>hello</b>"));
    assert_eq!(h.ctx.get_text().unwrap(), "hello world");

    h.write_back(clip.id, true);
    assert_eq!(h.ctx.get_text().unwrap(), "hello world");
    assert!(h.ctx.get_html().map_or(true, |s| s.is_empty()));
}

#[test]
#[ignore = "overwrites the system clipboard"]
fn image_is_captured_with_thumbnail_and_not_duplicated_on_write_back() {
    let h = Harness::start();
    let mut png = Vec::new();
    image::RgbaImage::from_fn(400, 300, |x, y| {
        image::Rgba([x as u8, y as u8, (x ^ y) as u8, 255])
    })
    .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
    .unwrap();
    h.ctx
        .set_image(RustImageData::from_bytes(&png).unwrap())
        .unwrap();

    let clip = h.wait_for_single_clip();
    assert_eq!(clip.kind, ClipKind::Image);
    assert_eq!(clip.meta_info.as_deref(), Some("400×300"));
    assert!(clip.has_thumbnail);

    h.write_back(clip.id, false);
    assert_eq!(h.ctx.get_image().unwrap().get_size(), (400, 300));
}

#[test]
#[ignore = "overwrites the system clipboard"]
fn files_are_captured_and_written_back() {
    let h = Harness::start();
    let dir = std::env::temp_dir().join(format!("klippy_live_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let paths: Vec<String> = ["my notes é.txt", "100% #1.txt"]
        .iter()
        .map(|name| {
            let p = dir.join(name);
            std::fs::write(&p, b"x").unwrap();
            p.to_string_lossy().into_owned()
        })
        .collect();
    h.ctx.set_files(paths.clone()).unwrap();

    let clip = h.wait_for_single_clip();
    assert_eq!(clip.kind, ClipKind::Other);
    assert_eq!(clip.meta_info.as_deref(), Some("2 file(s)"));

    h.write_back(clip.id, false);
    let restored = h.ctx.get_files().unwrap();
    assert_eq!(restored.len(), paths.len());
    for p in &restored {
        assert!(std::path::Path::new(p).is_file(), "unusable path {p}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[ignore = "overwrites the system clipboard"]
fn concealed_and_paused_copies_are_not_captured() {
    let h = Harness::start();
    h.ctx
        .set(vec![
            ClipboardContent::Text("hunter2".into()),
            ClipboardContent::Other("org.nspasteboard.ConcealedType".into(), vec![1]),
        ])
        .unwrap();
    std::thread::sleep(SETTLE);
    assert!(h.db.list_all_summaries().unwrap().is_empty());

    h.config.lock().monitoring_paused = true;
    h.ctx.set_text("copied while paused".into()).unwrap();
    std::thread::sleep(SETTLE);
    assert!(h.db.list_all_summaries().unwrap().is_empty());
}

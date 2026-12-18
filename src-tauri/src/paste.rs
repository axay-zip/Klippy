use enigo::{
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Settings,
};
use std::time::Duration;
use thiserror::Error;

use crate::clipboard::strip_html_tags;
use crate::db::{ClipKind, DecryptedClipPayload};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PasteOutcome {
    Pasted,
    CopiedFallback,
}

#[derive(Debug, Error)]
pub enum PasteError {
    #[error("clipboard write failed: {0}")]
    Clipboard(String),
    #[error("key injection failed: {0}")]
    KeyInjection(String),
}

pub fn can_simulate_paste() -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("WAYLAND_DISPLAY").is_none()
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        true
    }
}

pub fn build_paste_text_only(payload: &DecryptedClipPayload) -> Option<String> {
    if let Some(fb) = &payload.plain_fallback {
        return Some(String::from_utf8_lossy(fb).into_owned());
    }
    match payload.kind {
        ClipKind::Image => None,
        ClipKind::Text | ClipKind::Other => {
            Some(String::from_utf8_lossy(&payload.payload).into_owned())
        }
        ClipKind::Rich => {
            let raw = String::from_utf8_lossy(&payload.payload).into_owned();
            if payload.mime_type == "text/html" {
                Some(strip_html_tags(&raw))
            } else {
                Some(raw)
            }
        }
    }
}

pub fn simulate_paste_keystroke() -> Result<PasteOutcome, PasteError> {
    if !can_simulate_paste() {
        return Ok(PasteOutcome::CopiedFallback);
    }

    // Brief pause so the OS finishes restoring focus to the previous active window.
    std::thread::sleep(Duration::from_millis(65));

    let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
        return Ok(PasteOutcome::CopiedFallback);
    };

    #[cfg(target_os = "macos")]
    let modifier = Key::Meta;
    #[cfg(not(target_os = "macos"))]
    let modifier = Key::Control;

    if enigo.key(modifier, Press).is_err() {
        return Ok(PasteOutcome::CopiedFallback);
    }
    let click_res = enigo.key(Key::Unicode('v'), Click);
    let _ = enigo.key(modifier, Release);

    if click_res.is_err() {
        return Ok(PasteOutcome::CopiedFallback);
    }
    Ok(PasteOutcome::Pasted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zeroize::Zeroizing;

    #[test]
    fn plain_text_extraction_prefers_plain_fallback_for_rich_clips() {
        let rich = DecryptedClipPayload {
            kind: ClipKind::Rich,
            mime_type: "text/html".into(),
            content_hash: "h".into(),
            payload: Zeroizing::new(b"<b>hello</b>".to_vec()),
            plain_fallback: Some(Zeroizing::new(b"hello".to_vec())),
        };
        assert_eq!(build_paste_text_only(&rich).as_deref(), Some("hello"));

        let text = DecryptedClipPayload {
            kind: ClipKind::Text,
            mime_type: "text/plain".into(),
            content_hash: "h2".into(),
            payload: Zeroizing::new(b"plain".to_vec()),
            plain_fallback: None,
        };
        assert_eq!(build_paste_text_only(&text).as_deref(), Some("plain"));
    }
}

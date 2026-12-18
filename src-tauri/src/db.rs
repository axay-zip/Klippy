use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Arc;
use thiserror::Error;
use zeroize::Zeroizing;

use crate::crypto::{restrict_file_permissions, CryptoError, CryptoService};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClipKind {
    Text,
    Image,
    Rich,
    Other,
}

impl ClipKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ClipKind::Text => "text",
            ClipKind::Image => "image",
            ClipKind::Rich => "rich",
            ClipKind::Other => "other",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "image" => ClipKind::Image,
            "rich" => ClipKind::Rich,
            "other" => ClipKind::Other,
            _ => ClipKind::Text,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipSummary {
    pub id: i64,
    pub kind: ClipKind,
    pub mime_type: String,
    pub content_hash: String,
    pub preview_text: String,
    pub byte_size: usize,
    pub meta_info: Option<String>,
    pub has_thumbnail: bool,
    pub is_favorite: bool,
    pub created_at: i64,
    pub last_used_at: i64,
}

pub struct NewClip<'a> {
    pub kind: ClipKind,
    pub mime_type: &'a str,
    pub content_hash: &'a str,
    pub preview_text: &'a str,
    pub payload: &'a [u8],
    pub plain_fallback: Option<&'a [u8]>,
    pub thumbnail_png: Option<&'a [u8]>,
    pub meta_info: Option<&'a str>,
    pub now_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsertOutcome {
    pub id: i64,
    pub inserted_new: bool,
}

pub struct DecryptedClipPayload {
    pub kind: ClipKind,
    pub mime_type: String,
    pub content_hash: String,
    pub payload: Zeroizing<Vec<u8>>,
    pub plain_fallback: Option<Zeroizing<Vec<u8>>>,
}

#[derive(Debug, Error)]
pub enum DbError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("crypto error: {0}")]
    Crypto(#[from] CryptoError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("clip not found: {0}")]
    NotFound(i64),
}

pub struct ClipDb {
    conn: Mutex<Connection>,
    crypto: Arc<CryptoService>,
}

fn aad(column: &str, content_hash: &str) -> Vec<u8> {
    format!("{column}:{content_hash}").into_bytes()
}

impl ClipDb {
    pub fn open(path: &Path, crypto: Arc<CryptoService>) -> Result<Self, DbError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        restrict_file_permissions(path)?;
        let db = Self {
            conn: Mutex::new(conn),
            crypto,
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open_in_memory(crypto: Arc<CryptoService>) -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Mutex::new(conn),
            crypto,
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), DbError> {
        let conn = self.conn.lock();
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA secure_delete = ON;
            PRAGMA synchronous = NORMAL;

            CREATE TABLE IF NOT EXISTS clips (
                id                   INTEGER PRIMARY KEY AUTOINCREMENT,
                kind                 TEXT NOT NULL CHECK (kind IN ('text', 'image', 'rich', 'other')),
                mime_type            TEXT NOT NULL,
                content_hash         TEXT NOT NULL UNIQUE,
                preview_enc          BLOB NOT NULL,
                preview_nonce        BLOB NOT NULL,
                payload_enc          BLOB NOT NULL,
                nonce                BLOB NOT NULL,
                plain_fallback_enc   BLOB,
                plain_fallback_nonce BLOB,
                thumbnail_enc        BLOB,
                thumbnail_nonce      BLOB,
                byte_size            INTEGER NOT NULL,
                meta_info            TEXT,
                is_favorite          INTEGER NOT NULL DEFAULT 0,
                favorite_order       INTEGER,
                created_at           INTEGER NOT NULL,
                last_used_at         INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_clips_last_used ON clips(last_used_at DESC);
            CREATE INDEX IF NOT EXISTS idx_clips_favorite ON clips(is_favorite, favorite_order DESC, last_used_at DESC);
            "#,
        )?;
        Ok(())
    }

    pub fn insert_or_bump(
        &self,
        clip: &NewClip<'_>,
        max_non_favorites: usize,
    ) -> Result<InsertOutcome, DbError> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;

        let existing_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM clips WHERE content_hash = ?1",
                params![clip.content_hash],
                |row| row.get(0),
            )
            .optional()?;

        if let Some(id) = existing_id {
            tx.execute(
                "UPDATE clips SET last_used_at = ?1 WHERE id = ?2",
                params![clip.now_ms, id],
            )?;
            tx.commit()?;
            return Ok(InsertOutcome {
                id,
                inserted_new: false,
            });
        }

        let (preview_enc, preview_nonce) = self
            .crypto
            .encrypt(clip.preview_text.as_bytes(), &aad("preview", clip.content_hash))?;
        let (payload_enc, payload_nonce) = self
            .crypto
            .encrypt(clip.payload, &aad("payload", clip.content_hash))?;

        let (plain_fallback_enc, plain_fallback_nonce) = match clip.plain_fallback {
            Some(bytes) => {
                let (ct, n) = self
                    .crypto
                    .encrypt(bytes, &aad("plain_fallback", clip.content_hash))?;
                (Some(ct), Some(n.to_vec()))
            }
            None => (None, None),
        };

        let (thumbnail_enc, thumbnail_nonce) = match clip.thumbnail_png {
            Some(bytes) => {
                let (ct, n) = self
                    .crypto
                    .encrypt(bytes, &aad("thumbnail", clip.content_hash))?;
                (Some(ct), Some(n.to_vec()))
            }
            None => (None, None),
        };

        tx.execute(
            r#"
            INSERT INTO clips (
                kind, mime_type, content_hash,
                preview_enc, preview_nonce,
                payload_enc, nonce,
                plain_fallback_enc, plain_fallback_nonce,
                thumbnail_enc, thumbnail_nonce,
                byte_size, meta_info, is_favorite, favorite_order,
                created_at, last_used_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 0, NULL, ?14, ?14)
            "#,
            params![
                clip.kind.as_str(),
                clip.mime_type,
                clip.content_hash,
                preview_enc,
                preview_nonce.as_slice(),
                payload_enc,
                payload_nonce.as_slice(),
                plain_fallback_enc,
                plain_fallback_nonce,
                thumbnail_enc,
                thumbnail_nonce,
                clip.payload.len() as i64,
                clip.meta_info,
                clip.now_ms,
            ],
        )?;
        let id = tx.last_insert_rowid();

        if max_non_favorites > 0 {
            tx.execute(
                r#"
                DELETE FROM clips
                WHERE is_favorite = 0
                  AND id NOT IN (
                      SELECT id FROM clips
                      WHERE is_favorite = 0
                      ORDER BY last_used_at DESC, id DESC
                      LIMIT ?1
                  )
                "#,
                params![max_non_favorites as i64],
            )?;
        }

        tx.commit()?;
        Ok(InsertOutcome {
            id,
            inserted_new: true,
        })
    }

    pub fn list_all_summaries(&self) -> Result<Vec<ClipSummary>, DbError> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, kind, mime_type, content_hash, preview_enc, preview_nonce,
                   byte_size, meta_info, thumbnail_enc IS NOT NULL, is_favorite,
                   created_at, last_used_at
            FROM clips
            ORDER BY last_used_at DESC, id DESC
            "#,
        )?;

        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Vec<u8>>(4)?,
                row.get::<_, Vec<u8>>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, bool>(8)?,
                row.get::<_, i64>(9)?,
                row.get::<_, i64>(10)?,
                row.get::<_, i64>(11)?,
            ))
        })?;

        let mut out = Vec::new();
        for row in rows {
            let (
                id,
                kind_str,
                mime_type,
                content_hash,
                preview_enc,
                preview_nonce,
                byte_size,
                meta_info,
                has_thumbnail,
                is_fav,
                created_at,
                last_used_at,
            ) = row?;

            let preview_bytes = self
                .crypto
                .decrypt(&preview_enc, &preview_nonce, &aad("preview", &content_hash))?;
            let preview_text = String::from_utf8_lossy(&preview_bytes).into_owned();

            out.push(ClipSummary {
                id,
                kind: ClipKind::parse(&kind_str),
                mime_type,
                content_hash,
                preview_text,
                byte_size: byte_size.max(0) as usize,
                meta_info,
                has_thumbnail,
                is_favorite: is_fav != 0,
                created_at,
                last_used_at,
            });
        }
        Ok(out)
    }

    pub fn get_payload(&self, id: i64) -> Result<DecryptedClipPayload, DbError> {
        let conn = self.conn.lock();
        let row = conn
            .query_row(
                r#"
                SELECT kind, mime_type, content_hash, payload_enc, nonce,
                       plain_fallback_enc, plain_fallback_nonce
                FROM clips WHERE id = ?1
                "#,
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Vec<u8>>(3)?,
                        row.get::<_, Vec<u8>>(4)?,
                        row.get::<_, Option<Vec<u8>>>(5)?,
                        row.get::<_, Option<Vec<u8>>>(6)?,
                    ))
                },
            )
            .optional()?
            .ok_or(DbError::NotFound(id))?;

        let (kind_str, mime_type, content_hash, payload_enc, nonce, fb_enc, fb_nonce) = row;
        let payload = self
            .crypto
            .decrypt(&payload_enc, &nonce, &aad("payload", &content_hash))?;

        let plain_fallback = match (fb_enc, fb_nonce) {
            (Some(ct), Some(n)) => Some(self.crypto.decrypt(
                &ct,
                &n,
                &aad("plain_fallback", &content_hash),
            )?),
            _ => None,
        };

        Ok(DecryptedClipPayload {
            kind: ClipKind::parse(&kind_str),
            mime_type,
            content_hash,
            payload,
            plain_fallback,
        })
    }

    pub fn get_thumbnail(&self, id: i64) -> Result<Option<Vec<u8>>, DbError> {
        let conn = self.conn.lock();
        let row = conn
            .query_row(
                "SELECT content_hash, thumbnail_enc, thumbnail_nonce FROM clips WHERE id = ?1",
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<Vec<u8>>>(1)?,
                        row.get::<_, Option<Vec<u8>>>(2)?,
                    ))
                },
            )
            .optional()?
            .ok_or(DbError::NotFound(id))?;

        match (row.1, row.2) {
            (Some(ct), Some(n)) => {
                let dec = self.crypto.decrypt(&ct, &n, &aad("thumbnail", &row.0))?;
                Ok(Some(dec.to_vec()))
            }
            _ => Ok(None),
        }
    }

    pub fn toggle_favorite(&self, id: i64) -> Result<bool, DbError> {
        let conn = self.conn.lock();
        let current: Option<i64> = conn
            .query_row(
                "SELECT is_favorite FROM clips WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        let current = current.ok_or(DbError::NotFound(id))?;
        let next = if current == 0 { 1 } else { 0 };
        let order: Option<i64> = if next == 1 {
            Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0),
            )
        } else {
            None
        };
        conn.execute(
            "UPDATE clips SET is_favorite = ?1, favorite_order = ?2 WHERE id = ?3",
            params![next, order, id],
        )?;
        Ok(next == 1)
    }

    pub fn delete_clip(&self, id: i64) -> Result<(), DbError> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM clips WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_non_favorites(&self) -> Result<usize, DbError> {
        let conn = self.conn.lock();
        let affected = conn.execute("DELETE FROM clips WHERE is_favorite = 0", [])?;
        Ok(affected)
    }

    pub fn clear_all(&self) -> Result<usize, DbError> {
        let conn = self.conn.lock();
        let affected = conn.execute("DELETE FROM clips", [])?;
        Ok(affected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> ClipDb {
        let crypto = Arc::new(CryptoService::from_raw_key([11u8; 32]));
        ClipDb::open_in_memory(crypto).expect("in-memory db")
    }

    #[test]
    fn insert_deduplicates_by_hash_and_bumps_last_used() {
        let db = test_db();
        let first = db
            .insert_or_bump(
                &NewClip {
                    kind: ClipKind::Text,
                    mime_type: "text/plain",
                    content_hash: "h1",
                    preview_text: "hello world",
                    payload: b"hello world",
                    plain_fallback: None,
                    thumbnail_png: None,
                    meta_info: None,
                    now_ms: 1000,
                },
                500,
            )
            .unwrap();
        assert!(first.inserted_new);

        let second = db
            .insert_or_bump(
                &NewClip {
                    kind: ClipKind::Text,
                    mime_type: "text/plain",
                    content_hash: "h1",
                    preview_text: "hello world",
                    payload: b"hello world",
                    plain_fallback: None,
                    thumbnail_png: None,
                    meta_info: None,
                    now_ms: 2000,
                },
                500,
            )
            .unwrap();
        assert!(!second.inserted_new);
        assert_eq!(first.id, second.id);

        let list = db.list_all_summaries().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].last_used_at, 2000);
    }

    #[test]
    fn encrypted_storage_hides_plaintext_on_disk_and_decrypts_payload() {
        let dir = std::env::temp_dir().join(format!("klippy_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let db_path = dir.join("clips.db");
        let _ = std::fs::remove_file(&db_path);

        let crypto = Arc::new(CryptoService::from_raw_key([22u8; 32]));
        let db = ClipDb::open(&db_path, crypto).unwrap();
        let secret = "TopSecretPassword!987654";
        let out = db
            .insert_or_bump(
                &NewClip {
                    kind: ClipKind::Rich,
                    mime_type: "text/html",
                    content_hash: "h_secret",
                    preview_text: secret,
                    payload: b"<b>TopSecretPassword!987654</b>",
                    plain_fallback: Some(secret.as_bytes()),
                    thumbnail_png: None,
                    meta_info: None,
                    now_ms: 5000,
                },
                500,
            )
            .unwrap();

        let decrypted = db.get_payload(out.id).unwrap();
        assert_eq!(decrypted.payload.as_slice(), b"<b>TopSecretPassword!987654</b>");
        assert_eq!(
            decrypted.plain_fallback.as_ref().unwrap().as_slice(),
            secret.as_bytes()
        );

        drop(db);
        let raw_bytes = std::fs::read(&db_path).unwrap();
        let raw_lossy = String::from_utf8_lossy(&raw_bytes);
        assert!(
            !raw_lossy.contains("TopSecretPassword!987654"),
            "plaintext leaked into sqlite database file!"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pruning_keeps_favorites_and_evicts_oldest_non_favorites() {
        let db = test_db();
        let a = db
            .insert_or_bump(
                &NewClip {
                    kind: ClipKind::Text,
                    mime_type: "text/plain",
                    content_hash: "ha",
                    preview_text: "a",
                    payload: b"a",
                    plain_fallback: None,
                    thumbnail_png: None,
                    meta_info: None,
                    now_ms: 100,
                },
                2,
            )
            .unwrap();
        db.toggle_favorite(a.id).unwrap();

        let _b = db
            .insert_or_bump(
                &NewClip {
                    kind: ClipKind::Text,
                    mime_type: "text/plain",
                    content_hash: "hb",
                    preview_text: "b",
                    payload: b"b",
                    plain_fallback: None,
                    thumbnail_png: None,
                    meta_info: None,
                    now_ms: 200,
                },
                2,
            )
            .unwrap();
        let _c = db
            .insert_or_bump(
                &NewClip {
                    kind: ClipKind::Text,
                    mime_type: "text/plain",
                    content_hash: "hc",
                    preview_text: "c",
                    payload: b"c",
                    plain_fallback: None,
                    thumbnail_png: None,
                    meta_info: None,
                    now_ms: 300,
                },
                2,
            )
            .unwrap();
        let _d = db
            .insert_or_bump(
                &NewClip {
                    kind: ClipKind::Text,
                    mime_type: "text/plain",
                    content_hash: "hd",
                    preview_text: "d",
                    payload: b"d",
                    plain_fallback: None,
                    thumbnail_png: None,
                    meta_info: None,
                    now_ms: 400,
                },
                2,
            )
            .unwrap();

        let list = db.list_all_summaries().unwrap();
        let hashes: Vec<&str> = list.iter().map(|c| c.content_hash.as_str()).collect();
        assert!(hashes.contains(&"ha"), "favorite must survive pruning");
        assert!(!hashes.contains(&"hb"), "oldest non-favorite must be pruned");
        assert!(hashes.contains(&"hc"));
        assert!(hashes.contains(&"hd"));
    }
}

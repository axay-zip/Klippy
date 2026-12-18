use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

use crate::db::ClipSummary;

pub fn filter_and_rank(
    items: &[ClipSummary],
    query: &str,
    favorites_only: bool,
    limit: usize,
) -> Vec<ClipSummary> {
    let trimmed = query.trim();
    let filtered = items.iter().filter(|c| !favorites_only || c.is_favorite);

    if trimmed.is_empty() {
        let mut list: Vec<ClipSummary> = filtered.cloned().collect();
        list.sort_by(|a, b| b.last_used_at.cmp(&a.last_used_at).then(b.id.cmp(&a.id)));
        list.truncate(limit);
        return list;
    }

    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(trimmed, CaseMatching::Ignore, Normalization::Smart);
    let mut buf = Vec::new();
    let mut scored: Vec<(u32, ClipSummary)> = Vec::new();

    for clip in filtered {
        let haystack = Utf32Str::new(&clip.preview_text, &mut buf);
        let score = pattern.score(haystack, &mut matcher).or_else(|| {
            let meta = clip.meta_info.as_deref().unwrap_or("");
            let combined = format!("{} {}", clip.mime_type, meta);
            let h2 = Utf32Str::new(&combined, &mut buf);
            pattern.score(h2, &mut matcher)
        });

        if let Some(s) = score {
            scored.push((s, clip.clone()));
        }
    }

    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(b.1.last_used_at.cmp(&a.1.last_used_at))
            .then(b.1.id.cmp(&a.1.id))
    });
    scored.into_iter().take(limit).map(|(_, c)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::ClipKind;

    fn sample(id: i64, text: &str, fav: bool, last_used_at: i64) -> ClipSummary {
        ClipSummary {
            id,
            kind: ClipKind::Text,
            mime_type: "text/plain".into(),
            content_hash: format!("h{id}"),
            preview_text: text.into(),
            byte_size: text.len(),
            meta_info: None,
            has_thumbnail: false,
            is_favorite: fav,
            created_at: last_used_at,
            last_used_at,
        }
    }

    #[test]
    fn empty_query_filters_favorites_and_preserves_recency() {
        let items = vec![
            sample(1, "older fav", true, 100),
            sample(2, "newest normal", false, 300),
            sample(3, "newer fav", true, 200),
        ];

        let favs = filter_and_rank(&items, "", true, 50);
        assert_eq!(favs.iter().map(|c| c.id).collect::<Vec<_>>(), vec![3, 1]);

        let all = filter_and_rank(&items, "", false, 50);
        assert_eq!(all.iter().map(|c| c.id).collect::<Vec<_>>(), vec![2, 3, 1]);
    }

    #[test]
    fn fuzzy_query_matches_relevant_clips() {
        let items = vec![
            sample(1, "https://github.com/tauri-apps/tauri", false, 100),
            sample(2, "shopping list: milk, bread", false, 200),
        ];

        let results = filter_and_rank(&items, "tauri", false, 50);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, 1);
    }
}

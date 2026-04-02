use crate::models::{
    AudioResponse, AudioWithDetails, DinlemeIndexResponse, DinlemeLessonSection, DinlemeSubLessonItem, User,
};
use anyhow::Result;
use bson::doc;
use futures::stream::TryStreamExt;
use mongodb::options::FindOptions;
use mongodb::Database;

pub struct DinlemeUserService;

impl DinlemeUserService {
    pub fn audio_with_details_to_response(a: AudioWithDetails) -> AudioResponse {
        AudioResponse {
            id: a.id,
            user_sub_lesson_id: a.user_sub_lesson_id,
            sub_lesson_title: a.sub_lesson_title,
            judul: a.judul,
            sub_judul: a.sub_judul,
            dialog: a.dialog,
            kelimeler: a.kelimeler,
            audio_url: format!("/uploads/audio/{}", a.audio),
            created: a.created,
            updated: a.updated,
        }
    }

    /// Index seperti `listening.php`: lesson menurut paket user, lalu sub-lesson aktif.
    pub async fn build_index(db: &Database, user: &User) -> Result<DinlemeIndexResponse> {
        let lesson_ids = Self::allowed_lesson_ids(user, db).await?;
        let inactive_limit = user.role_id != 1 && user.status.eq_ignore_ascii_case("inactive");

        let mut lessons = Vec::new();

        for lid in lesson_ids {
            let lesson_coll = db.collection::<bson::Document>("user_lesson");
            let lesson_doc = lesson_coll.find_one(doc! {"_id": lid}, None).await?;
            let Some(lesson_doc) = lesson_doc else {
                continue;
            };
            let lesson_id = lesson_doc.get_i32("_id").unwrap_or(lid);
            let lesson_raw = lesson_doc.get_str("lesson").unwrap_or("").to_string();
            let lesson_label = lesson_raw.replace('_', " ");

            let sub_coll = db.collection::<bson::Document>("user_sub_lesson");
            let mut sub_filter = doc! {"lesson_id": lesson_id, "is_active": 1};
            let mut find_opts = FindOptions::builder().sort(doc! {"title": 1}).build();
            if inactive_limit {
                find_opts.limit = Some(5);
            }
            let mut cursor = sub_coll.find(sub_filter, find_opts).await?;
            let mut sub_rows: Vec<(i32, String)> = Vec::new();
            while let Some(d) = cursor.try_next().await? {
                let id = d.get_i32("_id").or_else(|_| d.get_i32("id")).unwrap_or(0);
                let title = d.get_str("title").unwrap_or("").to_string();
                if id != 0 {
                    sub_rows.push((id, title));
                }
            }

            let mut sub_lessons: Vec<DinlemeSubLessonItem> = sub_rows
                .into_iter()
                .map(|(id, title)| DinlemeSubLessonItem { id, title })
                .collect();
            sub_lessons.sort_by(|a, b| compare_dinleme_sub_titles(&a.title, &b.title));

            // Sama seperti listening.php: tampilkan judul level meski belum ada sub-lesson aktif.
            lessons.push(DinlemeLessonSection {
                id: lesson_id,
                lesson: lesson_label,
                sub_lessons,
            });
        }

        Ok(DinlemeIndexResponse { lessons })
    }

    pub async fn allowed_lesson_ids(user: &User, db: &Database) -> Result<Vec<i32>> {
        if user.role_id == 1 {
            let coll = db.collection::<bson::Document>("user_lesson");
            let opts = FindOptions::builder().sort(doc! {"_id": 1}).projection(doc! {"_id": 1}).build();
            let mut cursor = coll.find(doc! {}, opts).await?;
            let mut ids = Vec::new();
            while let Some(d) = cursor.try_next().await? {
                if let Ok(id) = d.get_i32("_id") {
                    ids.push(id);
                }
            }
            return Ok(ids);
        }

        log::info!(
            "Dinleme allowed_lesson_ids user_id={} role_id={} paket_a1={} paket_a2={} paket_b1={} paket_b2={} paket_mini_sinif={}",
            user.id,
            user.role_id,
            user.paket_a1,
            user.paket_a2,
            user.paket_b1,
            user.paket_b2,
            user.paket_mini_sinif
        );

        let mut v = Vec::new();
        if user.paket_a1 == 1 {
            v.push(1);
        }
        if user.paket_a2 == 1 {
            v.push(2);
        }
        if user.paket_b1 == 1 {
            v.push(3);
        }
        if user.paket_b2 == 1 {
            v.push(4);
        }
        if user.paket_mini_sinif == 1 {
            v.push(6);
        }

        if v.is_empty() {
            match user.role_id {
                2 => v.push(1),
                3 => v.push(2),
                4 => v.push(3),
                5 => v.push(4),
                6 => v.push(6),
                _ => {}
            }
        }

        Ok(v)
    }

    pub async fn user_can_access_sub_lesson(db: &Database, user: &User, sub_lesson_id: i32) -> Result<bool> {
        let sub_coll = db.collection::<bson::Document>("user_sub_lesson");
        let sub_doc = sub_coll.find_one(doc! {"_id": sub_lesson_id}, None).await?;
        let Some(sub_doc) = sub_doc else {
            return Ok(false);
        };
        let lid = sub_doc.get_i32("lesson_id").unwrap_or(0);
        if lid == 0 {
            return Ok(false);
        }

        let allowed = Self::allowed_lesson_ids(user, db).await?;
        Ok(allowed.contains(&lid))
    }

    pub async fn sub_lesson_title(db: &Database, sub_lesson_id: i32) -> Result<Option<String>> {
        let sub_coll = db.collection::<bson::Document>("user_sub_lesson");
        let doc_opt = sub_coll
            .find_one(doc! {"_id": sub_lesson_id, "is_active": 1}, None)
            .await?;
        Ok(doc_opt.and_then(|d| d.get_str("title").ok().map(|s| s.to_string())))
    }
}

/// Urutan tampilan: judul `01 - …` (nomor di awal) naik, lalu seri FiiL (nomor setelah `] -`), lalu lainnya.
fn compare_dinleme_sub_titles(a: &str, b: &str) -> std::cmp::Ordering {
    let (ta, na) = dinleme_title_sort_key(a);
    let (tb, nb) = dinleme_title_sort_key(b);
    ta.cmp(&tb)
        .then(na.cmp(&nb))
        .then(a.cmp(b))
}

/// (tier, sort_number): tier 0 = baris bernomor di depan, 2 = FiiL, 3 = lainnya.
fn dinleme_title_sort_key(title: &str) -> (i8, i32) {
    let t = title.trim();
    let lower = t.to_lowercase();
    if lower.contains("fiil") {
        return (2, fiil_series_number(t));
    }
    if let Some(n) = leading_number_before_dash(t) {
        return (0, n);
    }
    (3, 0)
}

fn leading_number_before_dash(s: &str) -> Option<i32> {
    let s = s.trim_start();
    let n_digits = s.chars().take_while(|c| c.is_ascii_digit()).count();
    if n_digits == 0 {
        return None;
    }
    let n: i32 = s[..n_digits].parse().ok()?;
    let rest = s[n_digits..].trim_start();
    if rest.starts_with('-') || rest.starts_with('–') {
        Some(n)
    } else {
        None
    }
}

fn fiil_series_number(s: &str) -> i32 {
    if let Some(rb) = s.find(']') {
        let after = s[rb + 1..].trim_start();
        if let Some((_, tail)) = after.split_once('-').or_else(|| after.split_once('–')) {
            let rest = tail.trim_start_matches('-').trim_start_matches('–').trim_start();
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(v) = digits.parse::<i32>() {
                if (1..=99).contains(&v) {
                    return v;
                }
            }
        }
    }
    999
}

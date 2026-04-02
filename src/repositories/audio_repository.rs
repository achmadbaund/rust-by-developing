use crate::models::{Audio, AudioWithDetails};
use anyhow::Result;
use bson::{doc, Document};
use futures::stream::TryStreamExt;
use mongodb::options::{FindOneOptions, FindOptions};
use mongodb::Database;

#[derive(Clone)]
pub struct AudioRepository {
    db: Database,
}

impl AudioRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, audio: &Audio) -> Result<AudioWithDetails> {
        let coll = self.db.collection::<Document>("listening");
        let next_id = self.next_int_id("listening").await?;

        let mut doc = bson::to_document(audio)?;
        doc.insert("_id", next_id);
        doc.insert("id", next_id);
        coll.insert_one(doc, None).await?;

        Ok(self.find_by_id(next_id).await?.unwrap())
    }

    pub async fn find_all(
        &self,
        sub_lesson_id: Option<i32>,
        keyword: Option<String>,
        page: u32,
        size: u32,
    ) -> Result<(Vec<AudioWithDetails>, u32)> {
        let page = page.max(1);
        let size = size.max(1);
        let skip = ((page - 1) * size) as u64;

        let mut filter = Document::new();
        if let Some(slid) = sub_lesson_id {
            filter.insert("user_sub_lesson_id", slid);
        }
        if let Some(kw) = keyword.filter(|s| !s.trim().is_empty()) {
            let re = doc! { "$regex": kw, "$options": "i" };
            filter.insert("$or", vec![doc! {"judul": re.clone()}, doc! {"sub_judul": re}]);
        }

        let coll = self.db.collection::<Audio>("listening");
        let total = coll.count_documents(filter.clone(), None).await? as u32;

        let opts = FindOptions::builder()
            .sort(doc! {"_id": -1})
            .skip(skip)
            .limit(size as i64)
            .build();

        let mut cursor = coll.find(filter, opts).await?;
        let mut out = Vec::new();
        while let Some(a) = cursor.try_next().await? {
            out.push(self.enrich_with_subtitle(a).await?);
        }

        Ok((out, total))
    }

    /// Semua audio satu sub-lesson, urut naik id (seperti halaman detail OBS).
    pub async fn find_by_sub_lesson_id(&self, sub_lesson_id: i32) -> Result<Vec<AudioWithDetails>> {
        let coll = self.db.collection::<Audio>("listening");
        let opts = FindOptions::builder().sort(doc! {"_id": 1}).build();
        let mut cursor = coll.find(doc! {"user_sub_lesson_id": sub_lesson_id}, opts).await?;
        let mut out = Vec::new();
        while let Some(a) = cursor.try_next().await? {
            out.push(self.enrich_with_subtitle(a).await?);
        }
        Ok(out)
    }

    pub async fn sub_lesson_lesson_id(&self, sub_lesson_id: i32) -> Result<Option<i32>> {
        let coll = self.db.collection::<Document>("user_sub_lesson");
        let doc_opt = coll
            .find_one(doc! {"_id": sub_lesson_id}, None)
            .await?;
        Ok(doc_opt.and_then(|d| d.get_i32("lesson_id").ok()))
    }

    pub async fn find_by_id(&self, id: i32) -> Result<Option<AudioWithDetails>> {
        let coll = self.db.collection::<Audio>("listening");
        let audio = coll.find_one(doc! {"_id": id}, None).await?;
        match audio {
            Some(a) => Ok(Some(self.enrich_with_subtitle(a).await?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, id: i32, audio: &Audio) -> Result<AudioWithDetails> {
        let coll = self.db.collection::<Document>("listening");
        let update = doc! {
            "$set": {
                "user_sub_lesson_id": &audio.user_sub_lesson_id,
                "judul": &audio.judul,
                "sub_judul": &audio.sub_judul,
                "dialog": &audio.dialog,
                "kelimeler": &audio.kelimeler,
                "audio": &audio.audio,
            }
        };
        coll.update_one(doc! {"_id": id}, update, None).await?;
        Ok(self.find_by_id(id).await?.unwrap())
    }

    pub async fn delete(&self, id: i32) -> Result<()> {
        let coll = self.db.collection::<Document>("listening");
        coll.delete_one(doc! {"_id": id}, None).await?;
        Ok(())
    }

    async fn enrich_with_subtitle(&self, a: Audio) -> Result<AudioWithDetails> {
        let title = match a.user_sub_lesson_id {
            Some(slid) => {
                let coll = self.db.collection::<Document>("user_sub_lesson");
                let opt = coll
                    .find_one(doc! {"_id": slid}, None)
                    .await?;
                opt.and_then(|d| d.get_str("title").ok().map(|s| s.to_string()))
            }
            None => None,
        };

        Ok(AudioWithDetails {
            id: a.id,
            user_sub_lesson_id: a.user_sub_lesson_id,
            sub_lesson_title: title,
            judul: a.judul,
            sub_judul: a.sub_judul,
            dialog: a.dialog,
            kelimeler: a.kelimeler,
            audio: a.audio,
            created: a.created,
            updated: a.updated,
        })
    }

    async fn next_int_id(&self, collection: &str) -> Result<i32> {
        let coll = self.db.collection::<Document>(collection);
        let opts = FindOneOptions::builder().sort(doc! {"_id": -1}).projection(doc! {"_id": 1}).build();
        let doc_opt = coll.find_one(doc! {}, opts).await?;
        let next = match doc_opt.and_then(|d| d.get_i32("_id").ok()) {
            Some(max_id) => max_id.saturating_add(1),
            None => 1,
        };
        Ok(next)
    }
}

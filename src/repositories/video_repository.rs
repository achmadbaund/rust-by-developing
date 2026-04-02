use crate::models::{Video, VideoWithDetails};
use anyhow::Result;
use bson::{doc, Document};
use futures::stream::TryStreamExt;
use mongodb::options::{FindOneOptions, FindOptions};
use mongodb::Database;

#[derive(Clone)]
pub struct VideoRepository {
    db: Database,
}

impl VideoRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, video: &Video) -> Result<VideoWithDetails> {
        let coll = self.db.collection::<Document>("video");
        let next_id = self.next_int_id("video").await?;

        let mut doc = bson::to_document(video)?;
        doc.insert("_id", next_id);
        doc.insert("id", next_id);
        // default aktif
        if !doc.contains_key("is_active") {
            doc.insert("is_active", 1);
        }
        coll.insert_one(doc, None).await?;

        Ok(self.find_by_id(next_id).await?.unwrap())
    }

    pub async fn find_all(
        &self,
        lesson_id: Option<i32>,
        topik: Option<String>,
        keyword: Option<String>,
        page: u32,
        size: u32,
    ) -> Result<(Vec<VideoWithDetails>, u32)> {
        let page = page.max(1);
        let size = size.max(1);
        let skip = ((page - 1) * size) as u64;

        let mut filter = Document::new();
        if let Some(lid) = lesson_id {
            filter.insert("lesson_id", lid);
        }
        if let Some(t) = topik.filter(|s| !s.trim().is_empty()) {
            filter.insert("topik", t);
        }
        if let Some(kw) = keyword.filter(|s| !s.trim().is_empty()) {
            let re = doc! { "$regex": kw, "$options": "i" };
            filter.insert("$or", vec![doc! {"title": re.clone()}, doc! {"description": re}]);
        }

        let coll = self.db.collection::<Video>("video");
        let total = coll.count_documents(filter.clone(), None).await? as u32;

        let opts = FindOptions::builder()
            .sort(doc! {"_id": -1})
            .skip(skip)
            .limit(size as i64)
            .build();

        let mut cursor = coll.find(filter, opts).await?;
        let mut out = Vec::new();
        while let Some(v) = cursor.try_next().await? {
            out.push(self.enrich_with_lesson(v).await?);
        }
        Ok((out, total))
    }

    pub async fn find_by_id(&self, id: i32) -> Result<Option<VideoWithDetails>> {
        let coll = self.db.collection::<Video>("video");
        let v = coll.find_one(doc! {"_id": id}, None).await?;
        match v {
            Some(v) => Ok(Some(self.enrich_with_lesson(v).await?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, id: i32, video: &Video) -> Result<VideoWithDetails> {
        let coll = self.db.collection::<Document>("video");
        let update = doc! {
            "$set": {
                "lesson_id": video.lesson_id,
                "topik": &video.topik,
                "title": &video.title,
                "description": &video.description,
                "link": &video.link,
            }
        };
        coll.update_one(doc! {"_id": id}, update, None).await?;
        Ok(self.find_by_id(id).await?.unwrap())
    }

    pub async fn delete(&self, id: i32) -> Result<()> {
        let coll = self.db.collection::<Document>("video");
        coll.delete_one(doc! {"_id": id}, None).await?;
        Ok(())
    }

    async fn enrich_with_lesson(&self, v: Video) -> Result<VideoWithDetails> {
        let coll = self.db.collection::<Document>("user_lesson");
        let lesson = coll.find_one(doc! {"_id": v.lesson_id}, None).await?;
        let lesson_name = lesson
            .and_then(|d| d.get_str("lesson").ok().map(|s| s.to_string()))
            .unwrap_or_else(|| "".to_string());

        Ok(VideoWithDetails {
            id: v.id,
            lesson_id: v.lesson_id,
            lesson_name,
            topik: v.topik,
            title: v.title,
            description: v.description,
            link: v.link,
            is_active: v.is_active,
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

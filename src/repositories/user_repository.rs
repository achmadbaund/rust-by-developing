use crate::models::User;
use anyhow::Result;
use bson::{doc, Document};
use mongodb::options::{FindOneOptions, FindOptions};
use mongodb::Database;
use futures::stream::TryStreamExt;

#[derive(Clone)]
pub struct UserRepository {
    db: Database,
}

impl UserRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Generate student number: MMYY0001 format
    pub async fn generate_student_number(&self) -> Result<String> {
        let now = chrono::Utc::now();
        let month = now.format("%m").to_string();
        let year = now.format("%y").to_string();

        let prefix = format!("{}{}", month, year);
        let coll = self.db.collection::<Document>("user");
        let filter = doc! {
            "no_siswa": { "$regex": format!("^{}", prefix) }
        };

        let mut cursor = coll
            .find(filter, None)
            .await?;

        let mut max_seq: u32 = 0;
        while let Some(doc) = cursor.try_next().await? {
            if let Some(no_siswa) = doc.get_str("no_siswa").ok() {
                if no_siswa.len() >= 8 && no_siswa.starts_with(&prefix) {
                    let seq = no_siswa[4..].parse::<u32>().unwrap_or(0);
                    if seq > max_seq {
                        max_seq = seq;
                    }
                }
            }
        }

        let next_num = max_seq + 1;

        Ok(format!("{}{}{:04}", month, year, next_num))
    }

    pub async fn create(&self, user: &User) -> Result<User> {
        let coll = self.db.collection::<Document>("user");

        let next_id = self.next_int_id("user").await?;
        let mut doc = bson::to_document(user)?;
        doc.insert("_id", next_id);
        doc.insert("id", next_id);
        coll.insert_one(doc, None).await?;

        Ok(self.find_by_id(next_id).await?.unwrap())
    }

    pub async fn find_all(
        &self,
        role_id: Option<i32>,
        keyword: Option<String>,
        page: u32,
        size: u32,
    ) -> Result<(Vec<User>, u32)> {
        let page = page.max(1);
        let size = size.max(1);
        let skip = ((page - 1) * size) as u64;

        let mut filter = Document::new();
        if let Some(rid) = role_id {
            filter.insert("role_id", rid);
        }

        if let Some(kw) = keyword.filter(|s| !s.trim().is_empty()) {
            let re = doc! { "$regex": kw, "$options": "i" };
            filter.insert("$or", vec![
                doc! {"email": re.clone()},
                doc! {"no_siswa": re},
            ]);
        }

        let coll = self.db.collection::<User>("user");
        let total = coll.count_documents(filter.clone(), None).await? as u32;

        let find_opts = FindOptions::builder()
            .sort(doc! {"_id": -1})
            .skip(skip)
            .limit(size as i64)
            .build();

        let mut cursor = coll.find(filter, find_opts).await?;
        let mut users = Vec::new();
        while let Some(u) = cursor.try_next().await? {
            users.push(u);
        }

        Ok((users, total))
    }

    pub async fn find_by_id(&self, id: i32) -> Result<Option<User>> {
        let coll = self.db.collection::<User>("user");
        let user = coll.find_one(doc! {"_id": id}, None).await?;
        Ok(user)
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        let coll = self.db.collection::<User>("user");
        let user = coll.find_one(doc! {"email": email}, None).await?;
        if user.is_some() {
            return Ok(user);
        }
        let user_by_name = coll.find_one(doc! {"fullname": email}, None).await?;
        Ok(user_by_name)
    }

    pub async fn update(&self, id: i32, user: &User) -> Result<User> {
        let coll = self.db.collection::<Document>("user");

        let update = doc! {
            "$set": {
                "fullname": &user.fullname,
                "email": &user.email,
                "city": &user.city,
                "phone_num": &user.phone_num,
                "end_date": &user.end_date,
                "role_id": user.role_id,
                "status": &user.status,
                "lesson_time": &user.lesson_time,
                "gender": &user.gender,
                "status_pembayaran": &user.status_pembayaran,
                "kekurangan": &user.kekurangan,
            }
        };

        coll.update_one(doc! {"_id": id}, update, None).await?;
        Ok(self.find_by_id(id).await?.unwrap())
    }

    pub async fn delete(&self, id: i32) -> Result<()> {
        let coll = self.db.collection::<Document>("user");
        coll.delete_one(doc! {"_id": id}, None).await?;
        Ok(())
    }

    pub async fn update_last_login(&self, id: i32) -> Result<()> {
        let coll = self.db.collection::<Document>("user");
        let now = chrono::Utc::now().naive_utc().to_string();
        coll.update_one(doc! {"_id": id}, doc! {"$set": {"last_login": now}}, None).await?;
        Ok(())
    }

    pub async fn set_password_by_fullname(&self, fullname: &str, password_hash: &str) -> Result<u64> {
        let coll = self.db.collection::<Document>("user");
        let res = coll
            .update_one(
                doc! {"fullname": fullname},
                doc! {"$set": {"password": password_hash}},
                None,
            )
            .await?;
        Ok(res.modified_count)
    }

    pub async fn find_basic_users(&self) -> Result<Vec<Document>> {
        let coll = self.db.collection::<Document>("user");
        let opts = FindOptions::builder().projection(doc! {"_id": 1, "fullname": 1, "email": 1, "no_siswa": 1}).build();
        let mut cursor = coll.find(doc! {}, opts).await?;
        let mut v = Vec::new();
        while let Some(doc) = cursor.try_next().await? {
            v.push(doc);
        }
        Ok(v)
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

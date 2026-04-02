use actix_web::{web, HttpResponse, Responder};
use crate::AppState;
use bcrypt::hash;
use bcrypt::DEFAULT_COST;
use bson::doc;
use futures::stream::TryStreamExt;

// Reset password for any user without authentication (for debug/setup)
pub async fn reset_user_password(state: web::Data<AppState>, fullname: web::Path<String>, req: web::Json<serde_json::Value>) -> impl Responder {
    let new_password = req.get("password").and_then(|v| v.as_str()).unwrap_or("merhaba123");
    let fullname = fullname.into_inner();

    // Hash new password
    let password_hash = match hash(new_password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Failed to hash password: {}", e)
            }));
        }
    };

    match state.user_repository.set_password_by_fullname(&fullname, &password_hash).await {
        Ok(modified) => {
            if modified == 0 {
                return HttpResponse::NotFound().json(serde_json::json!({
                    "error": "User not found"
                }));
            }

            HttpResponse::Ok().json(serde_json::json!({
                "message": "Password reset successful",
                "fullname": fullname,
                "new_password": new_password,
                "rows_affected": modified
            }))
        }
        Err(e) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            }))
        }
    }
}

// Show user password hash (for debug only - DO NOT USE IN PRODUCTION)
pub async fn show_user_hash(state: web::Data<AppState>, fullname: web::Path<String>) -> impl Responder {
    let fullname = fullname.into_inner();

    let coll = state.mongo_db.collection::<bson::Document>("user");
    let result = coll.find_one(doc! {"fullname": &fullname}, None).await;

    match result {
        Ok(Some(doc)) => {
            let user = doc.get_str("fullname").unwrap_or("").to_string();
            let pass = doc.get_str("password").unwrap_or("").to_string();
            HttpResponse::Ok().json(serde_json::json!({
                "fullname": user,
                "password_hash": pass,
                "note": "This is the actual password hash from database",
                "warning": "DO NOT expose this in production"
            }))
        }
        Ok(None) => {
            HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found"
            }))
        }
        Err(e) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            }))
        }
    }
}

// Create admin user without authentication (for initial setup)
pub async fn create_admin_user(state: web::Data<AppState>, req: web::Json<serde_json::Value>) -> impl Responder {
    let fullname = req.get("fullname").and_then(|v| v.as_str()).unwrap_or("mhb_admin");
    let password = req.get("password").and_then(|v| v.as_str()).unwrap_or("merhaba123");

    // Hash password
    let password_hash = match hash(password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Failed to hash password: {}", e)
            }));
        }
    };

    // Generate student number (for admin, we can use a special format)
    let no_siswa = format!("ADMIN001");

    let new_user = crate::models::User {
        id: 0,
        fullname: fullname.to_string(),
        email: format!("{}@merhaba.com", fullname.to_lowercase()),
        password: password_hash,
        no_siswa: Some(no_siswa.clone()),
        city: None,
        phone_num: None,
        start_date: None,
        end_date: None,
        role_id: 1,
        status: "Active".to_string(),
        lesson_time: None,
        gender: None,
        status_pembayaran: None,
        kekurangan: None,
        image: None,
        last_login: None,
        paket_a1: 1,
        paket_a2: 1,
        paket_b1: 1,
        paket_b2: 1,
        paket_mini_sinif: 1,
    };

    let result = state.user_repository.create(&new_user).await;

    match result {
        Ok(_) => {
            HttpResponse::Ok().json(serde_json::json!({
                "message": "Admin user created successfully",
                "fullname": fullname,
                "email": format!("{}@merhaba.com", fullname.to_lowercase()),
                "password": password,
                "no_siswa": no_siswa,
                "role": "Admin",
                "login": {
                    "fullname": fullname,
                    "password": password
                }
            }))
        }
        Err(e) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            }))
        }
    }
}

// Temporary debug endpoint to list users
pub async fn list_all_users(state: web::Data<AppState>) -> impl Responder {
    match state.user_repository.find_basic_users().await {
        Ok(users) => {
            let user_list: Vec<_> = users.into_iter().map(|d| {
                serde_json::json!({
                    "id": d.get_i32("_id").ok().or_else(|| d.get_i32("id").ok()).unwrap_or(0),
                    "fullname": d.get_str("fullname").ok().map(|s| s.to_string()),
                    "email": d.get_str("email").ok().map(|s| s.to_string()),
                    "no_siswa": d.get_str("no_siswa").ok().map(|s| s.to_string())
                })
            }).collect();
            HttpResponse::Ok().json(serde_json::json!({
                "users": user_list
            }))
        }
        Err(e) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            }))
        }
    }
}

// Find user by fullname - more specific search
pub async fn find_user_by_fullname(state: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let fullname = path.into_inner();

    let coll = state.mongo_db.collection::<bson::Document>("user");
    let result = coll.find_one(doc! {"fullname": &fullname}, None).await;

    match result {
        Ok(Some(d)) => {
            HttpResponse::Ok().json(serde_json::json!({
                "id": d.get_i32("_id").ok().or_else(|| d.get_i32("id").ok()).unwrap_or(0),
                "fullname": d.get_str("fullname").ok().map(|s| s.to_string()),
                "email": d.get_str("email").ok().map(|s| s.to_string()),
                "no_siswa": d.get_str("no_siswa").ok().map(|s| s.to_string()),
                "role_id": d.get_i32("role_id").ok().unwrap_or(0),
                "status": d.get_str("status").ok().map(|s| s.to_string())
            }))
        }
        Ok(None) => {
            HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found",
                "searched_for": fullname
            }))
        }
        Err(e) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            }))
        }
    }
}

// Search users by name pattern
pub async fn search_users(state: web::Data<AppState>, query: web::Query<std::collections::HashMap<String, String>>) -> impl Responder {
    let keyword = query.get("keyword").cloned().unwrap_or_default();

    let coll = state.mongo_db.collection::<bson::Document>("user");
    let re = doc! { "$regex": &keyword, "$options": "i" };
    let filter = doc! { "$or": [ { "fullname": re.clone() }, { "email": re } ] };
    let result = coll.find(filter, None).await;

    match result {
        Ok(mut cursor) => {
            let mut user_list = Vec::new();
            while let Some(d) = cursor.try_next().await.unwrap_or(None) {
                user_list.push(serde_json::json!({
                    "id": d.get_i32("_id").ok().or_else(|| d.get_i32("id").ok()).unwrap_or(0),
                    "fullname": d.get_str("fullname").ok().map(|s| s.to_string()),
                    "email": d.get_str("email").ok().map(|s| s.to_string()),
                    "no_siswa": d.get_str("no_siswa").ok().map(|s| s.to_string()),
                    "status": d.get_str("status").ok().map(|s| s.to_string())
                }));
            }
            HttpResponse::Ok().json(serde_json::json!({
                "keyword": keyword,
                "users": user_list
            }))
        }
        Err(e) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            }))
        }
    }
}

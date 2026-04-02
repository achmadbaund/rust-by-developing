use actix_web::web;
use actix_web::{dev::Payload, Error, FromRequest, HttpRequest};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::Deserialize;
use std::future::{Ready, ready};

use crate::services::Claims;

#[derive(Debug, Deserialize)]
pub struct AuthenticatedUser {
    pub user_id: i32,
    pub role_id: i32,
    pub fullname: String,
}

impl FromRequest for AuthenticatedUser {
    type Error = Error;
    type Future = Ready<Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        // AppState didaftarkan sebagai web::Data<AppState> — jangan pakai app_data::<AppState>()
        // atau jwt_secret selalu fallback dan token (yang ditandatangani JWT_SECRET .env) ditolak → 401.
        let jwt_secret = req
            .app_data::<web::Data<crate::AppState>>()
            .map(|state| state.jwt_secret.clone())
            .unwrap_or_else(|| "secret-key-change-in-production".to_string());

        // Extract Authorization header
        let auth_header = req.headers().get("Authorization");

        if let Some(auth_value) = auth_header {
            if let Ok(auth_str) = auth_value.to_str() {
                let auth_trim = auth_str.trim();
                let token_opt = if auth_trim.len() > 7 && auth_trim[..7].eq_ignore_ascii_case("bearer ") {
                    Some(auth_trim[7..].trim())
                } else {
                    None
                };
                if let Some(token) = token_opt {

                    match decode_token(token, &jwt_secret) {
                        Ok(claims) => {
                            return ready(Ok(AuthenticatedUser {
                                user_id: claims.user_id,
                                role_id: claims.role_id,
                                fullname: claims.sub,
                            }));
                        }
                        Err(_) => {
                            return ready(Err(actix_web::error::ErrorUnauthorized(
                                "Invalid or expired token"
                            )));
                        }
                    }
                }
            }
        }

        ready(Err(actix_web::error::ErrorUnauthorized(
            "Missing or invalid Authorization header"
        )))
    }
}

fn decode_token(token: &str, secret: &str) -> Result<Claims, Error> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| actix_web::error::ErrorUnauthorized("Invalid token"))
}

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{config::AppConfig, error::AppError, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminClaims {
    pub sub: u64,
    pub username: String,
    pub role: String,
    pub iat: usize,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct AdminUser {
    pub id: u64,
    #[allow(dead_code)]
    pub username: String,
}

pub fn hash_password(plain: &str) -> Result<String, AppError> {
    if plain.len() < 4 {
        return Err(AppError::bad_request(
            "WEAK_PASSWORD",
            "Mật khẩu phải có ít nhất 4 ký tự.",
        ));
    }
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(plain.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| AppError::internal("Không thể băm mật khẩu."))
}

pub fn verify_password(plain: &str, hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(plain.as_bytes(), &parsed_hash)
        .is_ok()
}

pub fn create_admin_jwt(
    admin_id: u64,
    username: &str,
    config: &AppConfig,
) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + Duration::hours(config.jwt_ttl_hours);
    let claims = AdminClaims {
        sub: admin_id,
        username: username.to_string(),
        role: "admin".to_string(),
        iat: now.timestamp() as usize,
        exp: exp.timestamp() as usize,
    };

    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|_| AppError::internal("Không thể tạo token đăng nhập."))
}

pub fn verify_admin_jwt(token: &str, config: &AppConfig) -> Result<AdminClaims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let token_data = decode::<AdminClaims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::unauthorized("INVALID_TOKEN", "Phiên đăng nhập không hợp lệ hoặc đã hết hạn."))?;

    if token_data.claims.role != "admin" {
        return Err(AppError::forbidden(
            "FORBIDDEN_ROLE",
            "Tài khoản không có quyền quản trị.",
        ));
    }

    Ok(token_data.claims)
}

pub fn build_auth_cookie(token: String, config: &AppConfig) -> Cookie<'static> {
    Cookie::build((config.cookie_name.clone(), token))
        .http_only(true)
        .secure(config.cookie_secure)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(time::Duration::hours(config.jwt_ttl_hours))
        .build()
}

pub fn build_clear_cookie(config: &AppConfig) -> Cookie<'static> {
    Cookie::build((config.cookie_name.clone(), ""))
        .http_only(true)
        .secure(config.cookie_secure)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(time::Duration::seconds(0))
        .build()
}

impl FromRequestParts<Arc<AppState>> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::unauthorized("MISSING_TOKEN", "Thiếu thông tin xác thực."))?;

        let token = jar
            .get(&state.config.cookie_name)
            .map(|c| c.value().to_string())
            .or_else(|| {
                parts
                    .headers
                    .get(axum::http::header::AUTHORIZATION)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.strip_prefix("Bearer "))
                    .map(|s| s.to_string())
            })
            .ok_or_else(|| {
                AppError::unauthorized("UNAUTHENTICATED", "Vui lòng đăng nhập tài khoản BTC.")
            })?;

        let claims = verify_admin_jwt(&token, &state.config)?;

        let active: Option<(i8,)> =
            sqlx::query_as("SELECT is_active FROM admins WHERE id = ?")
                .bind(claims.sub)
                .fetch_optional(&state.pool)
                .await?;

        match active {
            Some((1,)) => Ok(AdminUser {
                id: claims.sub,
                username: claims.username,
            }),
            Some(_) => Err(AppError::forbidden(
                "ADMIN_DISABLED",
                "Tài khoản quản trị đã bị vô hiệu hóa.",
            )),
            None => Err(AppError::unauthorized(
                "INVALID_TOKEN",
                "Tài khoản quản trị không tồn tại.",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_config() -> AppConfig {
        AppConfig {
            host: "127.0.0.1".into(),
            port: 8002,
            database_url: "mysql://localhost/recursion".into(),
            db_max_connections: 5,
            jwt_secret: "unit_test_secret_at_least_32_characters_long".into(),
            jwt_ttl_hours: 12,
            cookie_name: "recursion_admin_token".into(),
            cookie_secure: false,
            upload_dir: PathBuf::from("/tmp/uploads"),
            max_upload_bytes: 5 * 1024 * 1024,
            cors_origin: None,
            seed_admin_username: None,
            seed_admin_password: None,
            seed_admin_full_name: "Admin".into(),
        }
    }

    #[test]
    fn argon2_hash_and_verify() {
        let hash = hash_password("Secret@2026").expect("should hash password");
        assert!(hash.starts_with("$argon2"));
        assert!(verify_password("Secret@2026", &hash));
        assert!(!verify_password("wrong", &hash));
    }

    #[test]
    fn jwt_sign_and_verify_admin_role() {
        let cfg = test_config();
        let token = create_admin_jwt(42, "btc_root", &cfg).expect("should sign jwt");
        let claims = verify_admin_jwt(&token, &cfg).expect("should verify jwt");
        assert_eq!(claims.sub, 42);
        assert_eq!(claims.username, "btc_root");
        assert_eq!(claims.role, "admin");
    }
}

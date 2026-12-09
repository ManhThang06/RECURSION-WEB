use std::sync::Arc;

use argon2::{
    password_hash::{PasswordHash, PasswordVerifier},
    Argon2,
};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::{config::AppConfig, error::AppError, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentClaims {
    pub sub: u64,
    pub mssv: String,
    pub team_id: u64,
    pub role: String,
    pub iat: usize,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct StudentUser {
    pub id: u64,
    pub mssv: String,
    pub team_id: u64,
}

pub fn verify_password(plain: &str, hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(plain.as_bytes(), &parsed_hash)
        .is_ok()
}

pub fn create_student_jwt(
    student_id: u64,
    mssv: &str,
    team_id: u64,
    config: &AppConfig,
) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + Duration::hours(config.jwt_ttl_hours);
    let claims = StudentClaims {
        sub: student_id,
        mssv: mssv.to_string(),
        team_id,
        role: "student".to_string(),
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

pub fn verify_student_jwt(token: &str, config: &AppConfig) -> Result<StudentClaims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let token_data = decode::<StudentClaims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| {
        AppError::unauthorized(
            "INVALID_TOKEN",
            "Phiên đăng nhập không hợp lệ hoặc đã hết hạn.",
        )
    })?;

    if token_data.claims.role != "student" {
        return Err(AppError::forbidden(
            "FORBIDDEN_ROLE",
            "Tài khoản không thuộc nhóm sinh viên dự thi.",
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

impl FromRequestParts<Arc<AppState>> for StudentUser {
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
                AppError::unauthorized("UNAUTHENTICATED", "Vui lòng đăng nhập bằng MSSV.")
            })?;

        let claims = verify_student_jwt(&token, &state.config)?;

        let row: Option<(i8, u64, String)> =
            sqlx::query_as("SELECT is_active, team_id, mssv FROM students WHERE id = ?")
                .bind(claims.sub)
                .fetch_optional(&state.pool)
                .await?;

        match row {
            Some((1, team_id, mssv)) => Ok(StudentUser {
                id: claims.sub,
                mssv,
                team_id,
            }),
            Some(_) => Err(AppError::forbidden(
                "STUDENT_DISABLED",
                "Tài khoản sinh viên đã bị khóa.",
            )),
            None => Err(AppError::unauthorized(
                "INVALID_TOKEN",
                "Tài khoản sinh viên không tồn tại.",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::{
        password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
        Argon2,
    };

    fn test_config() -> AppConfig {
        AppConfig {
            host: "127.0.0.1".into(),
            port: 8001,
            database_url: "mysql://localhost/recursion".into(),
            db_max_connections: 8,
            jwt_secret: "student_unit_test_secret_at_least_32_chars".into(),
            jwt_ttl_hours: 12,
            cookie_name: "recursion_student_token".into(),
            cookie_secure: false,
            cors_origin: None,
        }
    }

    #[test]
    fn student_jwt_sign_and_verify() {
        let cfg = test_config();
        let token = create_student_jwt(7, "52400036", 3, &cfg).expect("sign jwt");
        let claims = verify_student_jwt(&token, &cfg).expect("verify jwt");
        assert_eq!(claims.sub, 7);
        assert_eq!(claims.mssv, "52400036");
        assert_eq!(claims.team_id, 3);
        assert_eq!(claims.role, "student");
    }

    #[test]
    fn verify_argon2_password() {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(b"Student@123", &salt)
            .expect("hash")
            .to_string();
        assert!(verify_password("Student@123", &hash));
        assert!(!verify_password("wrong", &hash));
    }
}

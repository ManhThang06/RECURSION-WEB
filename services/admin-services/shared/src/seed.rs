use sqlx::MySqlPool;

use crate::{config::AppConfig, security::hash_password};

/// Tự động tạo tài khoản admin ban đầu bằng Argon2 nếu có biến môi trường SEED_ADMIN_*
/// và username đó chưa tồn tại trong bảng `admins`.
pub async fn seed_initial_admin(pool: &MySqlPool, config: &AppConfig) {
    let (Some(username), Some(password)) = (
        config.seed_admin_username.as_deref(),
        config.seed_admin_password.as_deref(),
    ) else {
        return;
    };

    let existing: Result<Option<(u64,)>, sqlx::Error> =
        sqlx::query_as("SELECT id FROM admins WHERE username = ?")
            .bind(username)
            .fetch_optional(pool)
            .await;

    match existing {
        Ok(Some(_)) => {
            tracing::info!(username = %username, "Seed admin already exists; skipping.");
        }
        Ok(None) => match hash_password(password) {
            Ok(password_hash) => {
                let res = sqlx::query(
                    "INSERT INTO admins (username, password_hash, full_name, is_active) VALUES (?, ?, ?, 1)",
                )
                .bind(username)
                .bind(password_hash)
                .bind(&config.seed_admin_full_name)
                .execute(pool)
                .await;

                match res {
                    Ok(_) => tracing::info!(username = %username, "Seeded initial admin account."),
                    Err(err) => tracing::error!(error = %err, "Failed to insert seed admin account."),
                }
            }
            Err(err) => {
                tracing::error!(error = %err, "Failed to hash seed admin password.");
            }
        },
        Err(err) => {
            tracing::error!(error = %err, "Failed to check existing seed admin.");
        }
    }
}


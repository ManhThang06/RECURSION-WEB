pub mod config;
pub mod error;
pub mod response;
pub mod security;
pub mod seed;

use chrono::{DateTime, NaiveDateTime, Utc};
use sqlx::MySqlPool;

use crate::config::AppConfig;

pub struct AppState {
    pub pool: MySqlPool,
    pub config: AppConfig,
}

pub fn to_utc(dt: NaiveDateTime) -> DateTime<Utc> {
    DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)
}

pub fn opt_to_utc(dt: Option<NaiveDateTime>) -> Option<DateTime<Utc>> {
    dt.map(to_utc)
}

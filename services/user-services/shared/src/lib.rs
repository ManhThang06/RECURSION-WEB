pub mod config;
pub mod error;
pub mod realtime;
pub mod response;
pub mod security;

use chrono::{DateTime, NaiveDateTime, Utc};
use sqlx::MySqlPool;

use crate::{config::AppConfig, realtime::RelayHub};

pub struct AppState {
    pub pool: MySqlPool,
    pub config: AppConfig,
    pub relay_hub: RelayHub,
}

pub fn to_utc(dt: NaiveDateTime) -> DateTime<Utc> {
    DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)
}

pub fn opt_to_utc(dt: Option<NaiveDateTime>) -> Option<DateTime<Utc>> {
    dt.map(to_utc)
}

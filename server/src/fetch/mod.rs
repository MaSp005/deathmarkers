pub use self::encode::transform_to_csv_analysis;
use self::encode::{transform_to_csv_normal, transform_to_csv_platformer};
use crate::{
    data::{SubmissionDeath, SubmissionMetadata},
    params::{AnalysisParams, ListParams},
};
use ::memcache::MemcacheError;
use async_trait::async_trait;
use bytes::Bytes;

pub mod database;
mod encode;
pub mod memcache;

#[async_trait]
pub trait Fetcher {
    async fn fetch_list(&self, query: &ListParams) -> Result<Bytes, WrappedError>;
    async fn fetch_analysis(&self, query: &AnalysisParams) -> Result<Bytes, WrappedError>;
    async fn submit(
        &self,
        metadata: SubmissionMetadata<String>,
        deaths: Vec<SubmissionDeath>,
    ) -> Result<(), WrappedError>;
}

#[derive(Debug)]
pub enum WrappedError {
    #[allow(unused)]
    Database(sqlx::Error),
    #[allow(unused)]
    Memcached(MemcacheError),
}

pub fn transform_to_csv_list(query: &ListParams, data: Bytes) -> String {
    if query.platformer {
        transform_to_csv_platformer(data)
    } else {
        transform_to_csv_normal(data)
    }
}

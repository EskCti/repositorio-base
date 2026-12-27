use async_trait::async_trait;
use shared_kernel::DomainResult;

use super::entities::{ShowcaseEntry, ShowcasePage, ShowcaseQuery};
use super::value_objects::IdeaNumber;

#[async_trait]
pub trait ShowcaseGateway: Send + Sync {
    async fn list_showcase(&self, query: &ShowcaseQuery) -> DomainResult<ShowcasePage>;
    async fn get_showcase_entry(&self, idea: IdeaNumber) -> DomainResult<ShowcaseEntry>;
}

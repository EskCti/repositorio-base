use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};

use super::super::application::dto::{ShowcaseEntryOutDTO, ShowcasePageOutDTO};
use super::super::domain::{
    IdeaNumber, ShowcaseEntry, ShowcaseGateway, ShowcasePage, ShowcaseQuery,
};
use crate::services::api_client::ApiClient;

/// Adapter HTTP público da vitrine (nunca envia Authorization).
pub struct HttpShowcaseGateway {
    client: ApiClient,
}

impl HttpShowcaseGateway {
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl ShowcaseGateway for HttpShowcaseGateway {
    async fn list_showcase(&self, query: &ShowcaseQuery) -> DomainResult<ShowcasePage> {
        let mut params = vec![
            ("page", query.page.to_string()),
            ("per_page", query.per_page.to_string()),
        ];
        if let Some(release) = &query.release {
            params.push(("release", release.clone()));
        }
        if let Some(status) = &query.status {
            params.push(("status", status.clone()));
        }
        let response: ShowcasePageOutDTO = self
            .client
            .get_public_query("/api/showcase", &params)
            .await
            .map_err(DomainErrors::from)?;
        Ok(ShowcasePage::from(&response))
    }

    async fn get_showcase_entry(&self, idea: IdeaNumber) -> DomainResult<ShowcaseEntry> {
        let path = format!("/api/showcase/{}", idea.as_u8());
        let response: ShowcaseEntryOutDTO = self
            .client
            .get_public(&path)
            .await
            .map_err(DomainErrors::from)?;
        Ok(ShowcaseEntry::from(&response))
    }
}

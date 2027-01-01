//! Casos de uso de apresentação do Showcase (orquestram a porta HTTP).

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::showcase::application::ports::IShowcaseApi;
use crate::features::showcase::domain::{
    ShowcaseDetail, ShowcaseFilter, ShowcaseForm, ShowcasePage,
};

pub struct ListShowcaseUseCase {
    api: Arc<dyn IShowcaseApi>,
}

impl ListShowcaseUseCase {
    pub fn new(api: Arc<dyn IShowcaseApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, filter: ShowcaseFilter) -> DomainResult<ShowcasePage> {
        self.api.list(filter).await
    }
}

pub struct GetShowcaseEntryUseCase {
    api: Arc<dyn IShowcaseApi>,
}

impl GetShowcaseEntryUseCase {
    pub fn new(api: Arc<dyn IShowcaseApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, idea: u32) -> DomainResult<ShowcaseDetail> {
        self.api.get_entry(idea).await
    }
}

pub struct UpdateShowcaseEntryUseCase {
    api: Arc<dyn IShowcaseApi>,
}

impl UpdateShowcaseEntryUseCase {
    pub fn new(api: Arc<dyn IShowcaseApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        idea: u32,
        form: ShowcaseForm,
    ) -> DomainResult<ShowcaseDetail> {
        self.api.update_entry(token, idea, form).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::showcase::domain::{ShowcaseCard, ShowcaseDetail, ShowcaseStatus};

    fn sample_detail() -> ShowcaseDetail {
        ShowcaseDetail {
            id: "e-1".into(),
            idea_number: 1,
            title: "API Gateway".into(),
            summary: "summary".into(),
            status: "Done".into(),
            release: "R1".into(),
            track: "Portfolio".into(),
            demo_link: Some("https://demo.example.com".into()),
            readme_md: "# Why".into(),
            project_ref: None,
            details_md: "Detalhes".into(),
            repo_link: Some("https://github.com/acme/x".into()),
            demo_link_label: Some("Ver demo".into()),
            media: vec![crate::features::showcase::domain::MediaAsset::photo(
                "/p.webp", "Foto",
            )],
            cover_media_url: Some("/p.webp".into()),
            media_count: 1,
        }
    }

    fn two_errors() -> DomainErrors {
        DomainErrors::from(vec![
            DomainError::validation("status inválido"),
            DomainError::validation("demo link inválido"),
        ])
    }

    fn messages(errors: DomainErrors) -> Vec<String> {
        errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect()
    }

    struct FakeShowcaseApi {
        ok: bool,
    }

    #[async_trait]
    impl IShowcaseApi for FakeShowcaseApi {
        async fn list(&self, filter: ShowcaseFilter) -> DomainResult<ShowcasePage> {
            if self.ok {
                Ok(ShowcasePage {
                    items: vec![ShowcaseCard {
                        id: "e-1".into(),
                        idea_number: 1,
                        title: "API Gateway".into(),
                        summary: "summary".into(),
                        status: "Planned".into(),
                        release: "R1".into(),
                        track: "Portfolio".into(),
                        demo_link: None,
                        project_ref: None,
                        details_md: String::new(),
                        repo_link: None,
                        demo_link_label: None,
                        cover_media_url: None,
                        media_count: 0,
                    }],
                    page: filter.page,
                    per_page: filter.per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn get_entry(&self, _idea: u32) -> DomainResult<ShowcaseDetail> {
            if self.ok {
                Ok(sample_detail())
            } else {
                Err(two_errors())
            }
        }

        async fn update_entry(
            &self,
            _token: &str,
            _idea: u32,
            form: ShowcaseForm,
        ) -> DomainResult<ShowcaseDetail> {
            if self.ok {
                let mut detail = sample_detail();
                detail.status = form.status;
                detail.demo_link = Some(form.demo_link);
                detail.readme_md = form.readme_md;
                detail.details_md = form.details_md;
                detail.repo_link = Some(form.repo_link);
                detail.demo_link_label = Some(form.demo_link_label);
                detail.media = form.media;
                detail.media_count = detail.media.len() as u32;
                Ok(detail)
            } else {
                Err(two_errors())
            }
        }
    }

    fn api(ok: bool) -> Arc<dyn IShowcaseApi> {
        Arc::new(FakeShowcaseApi { ok })
    }

    #[tokio::test]
    async fn list_success_and_error() {
        let page = ListShowcaseUseCase::new(api(true))
            .execute(ShowcaseFilter {
                track: Some("Protheus".into()),
                page: 2,
                per_page: 10,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.items[0].idea_number, 1);
        assert_eq!(page.items[0].status_enum(), ShowcaseStatus::Planned);
        assert_eq!(page.items[0].track, "Portfolio");

        let errors = ListShowcaseUseCase::new(api(false))
            .execute(ShowcaseFilter::default())
            .await
            .unwrap_err();
        assert_eq!(
            messages(errors),
            vec!["status inválido", "demo link inválido"]
        );
    }

    #[tokio::test]
    async fn get_entry_success_and_error() {
        let detail = GetShowcaseEntryUseCase::new(api(true))
            .execute(1)
            .await
            .unwrap();
        assert_eq!(detail.idea_number, 1);
        assert_eq!(detail.readme_md, "# Why");

        assert_eq!(
            messages(
                GetShowcaseEntryUseCase::new(api(false))
                    .execute(1)
                    .await
                    .unwrap_err()
            ),
            vec!["status inválido", "demo link inválido"]
        );
    }

    #[tokio::test]
    async fn update_entry_success_and_error() {
        let detail = UpdateShowcaseEntryUseCase::new(api(true))
            .execute(
                "jwt",
                1,
                ShowcaseForm {
                    status: "Done".into(),
                    demo_link: "https://demo.example.com".into(),
                    readme_md: "# Why".into(),
                    details_md: "Detalhes".into(),
                    repo_link: "https://github.com/acme/x".into(),
                    demo_link_label: "Ver demo".into(),
                    media: vec![crate::features::showcase::domain::MediaAsset::photo(
                        "/p.webp", "Foto",
                    )],
                },
            )
            .await
            .unwrap();
        assert_eq!(detail.status, "Done");
        assert_eq!(
            detail.demo_link.as_deref(),
            Some("https://demo.example.com")
        );
        assert_eq!(detail.details_md, "Detalhes");
        assert_eq!(
            detail.repo_link.as_deref(),
            Some("https://github.com/acme/x")
        );
        assert_eq!(detail.demo_link_label.as_deref(), Some("Ver demo"));
        assert_eq!(detail.media_count, 1);

        let errors = UpdateShowcaseEntryUseCase::new(api(false))
            .execute("jwt", 1, ShowcaseForm::default())
            .await
            .unwrap_err();
        assert_eq!(
            messages(errors),
            vec!["status inválido", "demo link inválido"]
        );
    }
}

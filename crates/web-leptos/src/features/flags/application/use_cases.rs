//! Casos de uso de apresentação de Feature Flags (orquestram a porta HTTP).

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::flags::application::ports::IFlagsApi;
use crate::features::flags::domain::{
    CreateFlagForm, FeatureFlag, FeatureFlagPage, FlagAuditPage, FlagEvaluation, FlagFilter,
    UpdateFlagForm,
};

pub struct ListFlagsUseCase {
    api: Arc<dyn IFlagsApi>,
}

impl ListFlagsUseCase {
    pub fn new(api: Arc<dyn IFlagsApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, filter: FlagFilter) -> DomainResult<FeatureFlagPage> {
        self.api.list(token, filter).await
    }
}

pub struct GetFlagUseCase {
    api: Arc<dyn IFlagsApi>,
}

impl GetFlagUseCase {
    pub fn new(api: Arc<dyn IFlagsApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str) -> DomainResult<FeatureFlag> {
        self.api.get(token, id).await
    }
}

pub struct CreateFlagUseCase {
    api: Arc<dyn IFlagsApi>,
}

impl CreateFlagUseCase {
    pub fn new(api: Arc<dyn IFlagsApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: CreateFlagForm) -> DomainResult<FeatureFlag> {
        self.api.create(token, form).await
    }
}

pub struct UpdateFlagUseCase {
    api: Arc<dyn IFlagsApi>,
}

impl UpdateFlagUseCase {
    pub fn new(api: Arc<dyn IFlagsApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        id: &str,
        form: UpdateFlagForm,
    ) -> DomainResult<FeatureFlag> {
        self.api.update(token, id, form).await
    }
}

pub struct ArchiveFlagUseCase {
    api: Arc<dyn IFlagsApi>,
}

impl ArchiveFlagUseCase {
    pub fn new(api: Arc<dyn IFlagsApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str) -> DomainResult<FeatureFlag> {
        self.api.archive(token, id).await
    }
}

pub struct ListFlagHistoryUseCase {
    api: Arc<dyn IFlagsApi>,
}

impl ListFlagHistoryUseCase {
    pub fn new(api: Arc<dyn IFlagsApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        id: &str,
        page: u32,
        per_page: u32,
    ) -> DomainResult<FlagAuditPage> {
        self.api.history(token, id, page, per_page).await
    }
}

pub struct EvaluateFlagUseCase {
    api: Arc<dyn IFlagsApi>,
}

impl EvaluateFlagUseCase {
    pub fn new(api: Arc<dyn IFlagsApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        environment: &str,
        key: &str,
        subject: Option<String>,
    ) -> DomainResult<FlagEvaluation> {
        self.api.evaluate(token, environment, key, subject).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::flags::domain::FlagAuditEntry;

    fn sample_flag() -> FeatureFlag {
        FeatureFlag {
            id: "f-1".into(),
            key: "checkout-v2".into(),
            environment: "production".into(),
            name: "Checkout V2".into(),
            description: Some("Nova".into()),
            enabled: true,
            rollout_percentage: 50,
            target_subjects: vec!["Alice".into()],
            status: "active".into(),
            created_by: "u-1".into(),
            updated_by: "u-1".into(),
            created_at: "2026-12-20T10:00:00Z".into(),
            updated_at: "2026-12-20T10:00:00Z".into(),
        }
    }

    fn two_errors() -> DomainErrors {
        DomainErrors::from(vec![
            DomainError::validation("primeiro erro"),
            DomainError::validation("segundo erro"),
        ])
    }

    fn messages(errors: DomainErrors) -> Vec<String> {
        errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect()
    }

    struct FakeFlagsApi {
        ok: bool,
    }

    #[async_trait]
    impl IFlagsApi for FakeFlagsApi {
        async fn list(&self, _token: &str, filter: FlagFilter) -> DomainResult<FeatureFlagPage> {
            if self.ok {
                Ok(FeatureFlagPage {
                    items: vec![sample_flag()],
                    page: filter.page,
                    per_page: filter.per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn get(&self, _token: &str, _id: &str) -> DomainResult<FeatureFlag> {
            if self.ok {
                Ok(sample_flag())
            } else {
                Err(two_errors())
            }
        }

        async fn create(&self, _token: &str, form: CreateFlagForm) -> DomainResult<FeatureFlag> {
            if self.ok {
                let mut flag = sample_flag();
                flag.key = form.key;
                flag.name = form.name;
                Ok(flag)
            } else {
                Err(two_errors())
            }
        }

        async fn update(
            &self,
            _token: &str,
            _id: &str,
            form: UpdateFlagForm,
        ) -> DomainResult<FeatureFlag> {
            if self.ok {
                let mut flag = sample_flag();
                if let Some(name) = form.name {
                    flag.name = name;
                }
                if let Some(enabled) = form.enabled {
                    flag.enabled = enabled;
                }
                Ok(flag)
            } else {
                Err(two_errors())
            }
        }

        async fn archive(&self, _token: &str, _id: &str) -> DomainResult<FeatureFlag> {
            if self.ok {
                let mut flag = sample_flag();
                flag.status = "archived".into();
                Ok(flag)
            } else {
                Err(two_errors())
            }
        }

        async fn history(
            &self,
            _token: &str,
            _id: &str,
            page: u32,
            per_page: u32,
        ) -> DomainResult<FlagAuditPage> {
            if self.ok {
                Ok(FlagAuditPage {
                    items: vec![FlagAuditEntry {
                        id: 1,
                        action: "created".into(),
                        actor_id: "u-1".into(),
                        changed_at: "2026-12-20T10:00:00Z".into(),
                        snapshot: serde_json::json!({"key": "checkout-v2"}),
                    }],
                    page,
                    per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn evaluate(
            &self,
            _token: &str,
            environment: &str,
            key: &str,
            subject: Option<String>,
        ) -> DomainResult<FlagEvaluation> {
            if self.ok {
                Ok(FlagEvaluation {
                    key: key.into(),
                    environment: environment.into(),
                    enabled: subject.is_some(),
                    reason: if subject.is_some() {
                        "TargetMatch".into()
                    } else {
                        "SubjectRequired".into()
                    },
                })
            } else {
                Err(two_errors())
            }
        }
    }

    fn api(ok: bool) -> Arc<dyn IFlagsApi> {
        Arc::new(FakeFlagsApi { ok })
    }

    #[tokio::test]
    async fn list_and_get_success_and_error() {
        let page = ListFlagsUseCase::new(api(true))
            .execute("jwt", FlagFilter::new(None, None, None, 2, 10))
            .await
            .unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.items[0].key, "checkout-v2");

        let flag = GetFlagUseCase::new(api(true))
            .execute("jwt", "f-1")
            .await
            .unwrap();
        assert_eq!(flag.name, "Checkout V2");

        let errors = ListFlagsUseCase::new(api(false))
            .execute("jwt", FlagFilter::default())
            .await
            .unwrap_err();
        assert_eq!(messages(errors), vec!["primeiro erro", "segundo erro"]);
        assert!(GetFlagUseCase::new(api(false))
            .execute("jwt", "f-1")
            .await
            .is_err());
    }

    #[tokio::test]
    async fn create_update_and_archive_success_and_error() {
        let created = CreateFlagUseCase::new(api(true))
            .execute(
                "jwt",
                CreateFlagForm {
                    key: "nova-flag".into(),
                    environment: "production".into(),
                    name: "Nova Flag".into(),
                    description: None,
                    enabled: true,
                    rollout_percentage: 25,
                    target_subjects: vec![],
                },
            )
            .await
            .unwrap();
        assert_eq!(created.key, "nova-flag");
        assert_eq!(created.name, "Nova Flag");

        let updated = UpdateFlagUseCase::new(api(true))
            .execute(
                "jwt",
                "f-1",
                UpdateFlagForm {
                    name: Some("Renomeada".into()),
                    enabled: Some(false),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(updated.name, "Renomeada");
        assert!(!updated.enabled);

        let archived = ArchiveFlagUseCase::new(api(true))
            .execute("jwt", "f-1")
            .await
            .unwrap();
        assert_eq!(archived.status, "archived");

        assert!(CreateFlagUseCase::new(api(false))
            .execute("jwt", CreateFlagForm::default())
            .await
            .is_err());
        assert!(UpdateFlagUseCase::new(api(false))
            .execute("jwt", "f-1", UpdateFlagForm::default())
            .await
            .is_err());
        assert!(ArchiveFlagUseCase::new(api(false))
            .execute("jwt", "f-1")
            .await
            .is_err());
    }

    #[tokio::test]
    async fn history_and_evaluate_success_and_error() {
        let history = ListFlagHistoryUseCase::new(api(true))
            .execute("jwt", "f-1", 1, 5)
            .await
            .unwrap();
        assert_eq!(history.page, 1);
        assert_eq!(history.items[0].action, "created");

        let evaluation = EvaluateFlagUseCase::new(api(true))
            .execute("jwt", "production", "checkout-v2", Some("alice".into()))
            .await
            .unwrap();
        assert!(evaluation.enabled);
        assert_eq!(evaluation.reason, "TargetMatch");
        assert_eq!(evaluation.reason_label(), "Alvo na allowlist");

        let no_subject = EvaluateFlagUseCase::new(api(true))
            .execute("jwt", "production", "checkout-v2", None)
            .await
            .unwrap();
        assert!(!no_subject.enabled);
        assert_eq!(no_subject.reason, "SubjectRequired");

        assert!(ListFlagHistoryUseCase::new(api(false))
            .execute("jwt", "f-1", 1, 20)
            .await
            .is_err());
        assert!(EvaluateFlagUseCase::new(api(false))
            .execute("jwt", "production", "checkout-v2", None)
            .await
            .is_err());
    }
}

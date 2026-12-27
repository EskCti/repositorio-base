use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use super::super::domain::ports::ProjectGateway;
use super::super::domain::value_objects::{normalize_status_filter, ProjectDraft};
use super::super::domain::{Project, ProjectPage};

/// Lista projetos com filtro de status e paginação.
pub struct ListProjectsUseCase {
    gateway: Arc<dyn ProjectGateway>,
}

impl ListProjectsUseCase {
    pub fn new(gateway: Arc<dyn ProjectGateway>) -> Self {
        Self { gateway }
    }

    pub async fn execute(
        &self,
        status: Option<&str>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<ProjectPage> {
        let status = normalize_status_filter(status);
        let page = page.max(1);
        let per_page = per_page.clamp(1, 100);
        self.gateway
            .list_projects(status.as_deref(), page, per_page)
            .await
    }
}

/// Carrega um projeto por id.
pub struct LoadProjectUseCase {
    gateway: Arc<dyn ProjectGateway>,
}

impl LoadProjectUseCase {
    pub fn new(gateway: Arc<dyn ProjectGateway>) -> Self {
        Self { gateway }
    }

    pub async fn execute(&self, id: &str) -> DomainResult<Project> {
        let id = id.trim();
        if id.is_empty() {
            return Err(DomainErrors::single("Projeto inválido."));
        }
        self.gateway.load_project(id).await
    }
}

/// Cria ou atualiza um projeto (bloqueia edição de arquivado e status inalterado).
pub struct SaveProjectUseCase {
    gateway: Arc<dyn ProjectGateway>,
}

impl SaveProjectUseCase {
    pub fn new(gateway: Arc<dyn ProjectGateway>) -> Self {
        Self { gateway }
    }

    pub async fn execute(&self, id: Option<&str>, draft: ProjectDraft) -> DomainResult<Project> {
        let Some(raw_id) = id else {
            return self.gateway.create_project(&draft).await;
        };

        let id = raw_id.trim();
        if id.is_empty() {
            return Err(DomainErrors::single("Projeto inválido."));
        }

        let original = self.gateway.load_project(id).await?;
        if original.is_archived() {
            return Err(DomainErrors::single(
                "Projeto arquivado não pode ser editado.",
            ));
        }

        let status_change = draft
            .status()
            .filter(|status| !status.eq_ignore_ascii_case(&original.status));
        self.gateway.update_project(id, &draft, status_change).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::catalog::application::test_support::{
        arc_projects, errors, sample_draft, sample_project, sample_project_page, FakeProjectGateway,
    };

    #[tokio::test]
    async fn list_normalizes_filter_and_clamps_pagination() {
        let gateway = Arc::new(FakeProjectGateway::new());
        let use_case = ListProjectsUseCase::new(arc_projects(gateway.clone()));

        let page = use_case
            .execute(Some("in_progress"), 0, 1000)
            .await
            .unwrap();
        assert_eq!(page, sample_project_page());
        assert_eq!(
            gateway.last_list(),
            Some((Some("InProgress".to_string()), 1, 100))
        );

        use_case.execute(Some(" "), 2, 20).await.unwrap();
        assert_eq!(gateway.last_list(), Some((None, 2, 20)));
    }

    #[tokio::test]
    async fn list_propagates_gateway_errors() {
        let gateway = Arc::new(FakeProjectGateway::new());
        gateway.set_list_result(Err(errors(&["invalid status"])));
        let use_case = ListProjectsUseCase::new(arc_projects(gateway));
        let err = use_case.execute(None, 1, 20).await.unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "invalid status");
    }

    #[tokio::test]
    async fn load_rejects_blank_id_and_propagates_errors() {
        let gateway = Arc::new(FakeProjectGateway::new());
        let use_case = LoadProjectUseCase::new(arc_projects(gateway.clone()));

        assert_eq!(
            use_case.execute("  ").await.unwrap_err().as_slice()[0].message(),
            "Projeto inválido."
        );
        assert_eq!(gateway.load_calls(), 0);

        let project = use_case.execute(" p1 ").await.unwrap();
        assert_eq!(project, sample_project());
        assert_eq!(gateway.load_calls(), 1);

        gateway.set_load_result(Err(errors(&["project not found"])));
        assert_eq!(
            use_case.execute("missing").await.unwrap_err().as_slice()[0].message(),
            "project not found"
        );
    }

    #[tokio::test]
    async fn save_creates_project_when_id_is_absent() {
        let gateway = Arc::new(FakeProjectGateway::new());
        let use_case = SaveProjectUseCase::new(arc_projects(gateway.clone()));
        let draft = sample_draft();

        let project = use_case.execute(None, draft.clone()).await.unwrap();
        assert_eq!(project, sample_project());
        assert_eq!(gateway.created_drafts(), vec![draft]);
        assert_eq!(gateway.load_calls(), 0);
    }

    #[tokio::test]
    async fn save_create_propagates_errors() {
        let gateway = Arc::new(FakeProjectGateway::new());
        gateway.set_create_result(Err(errors(&["owner not found"])));
        let use_case = SaveProjectUseCase::new(arc_projects(gateway));
        let err = use_case.execute(None, sample_draft()).await.unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "owner not found");
    }

    #[tokio::test]
    async fn save_update_rejects_blank_id_and_archived_project() {
        let gateway = Arc::new(FakeProjectGateway::new());
        let use_case = SaveProjectUseCase::new(arc_projects(gateway.clone()));

        assert_eq!(
            use_case
                .execute(Some(" "), sample_draft())
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "Projeto inválido."
        );

        let mut archived = sample_project();
        archived.status = "Archived".into();
        gateway.set_load_result(Ok(archived));
        let err = use_case
            .execute(Some("p1"), sample_draft())
            .await
            .unwrap_err();
        assert_eq!(
            err.as_slice()[0].message(),
            "Projeto arquivado não pode ser editado."
        );
        assert!(gateway.updates().is_empty());
    }

    #[tokio::test]
    async fn save_update_sends_status_only_when_changed() {
        let gateway = Arc::new(FakeProjectGateway::new());
        let use_case = SaveProjectUseCase::new(arc_projects(gateway.clone()));

        let draft = sample_draft();
        use_case.execute(Some("p1"), draft.clone()).await.unwrap();
        assert_eq!(gateway.updates()[0].2, None);

        let draft_changed =
            ProjectDraft::try_new("Atlas", "desc", "", "", "u1", Some("Completed")).unwrap();
        use_case
            .execute(Some("p1"), draft_changed.clone())
            .await
            .unwrap();
        assert_eq!(
            gateway.updates()[1],
            ("p1".to_string(), draft_changed, Some("Completed".into()))
        );
    }

    #[tokio::test]
    async fn save_update_propagates_load_and_update_errors() {
        let gateway = Arc::new(FakeProjectGateway::new());
        let use_case = SaveProjectUseCase::new(arc_projects(gateway.clone()));

        gateway.set_load_result(Err(errors(&["project not found"])));
        let err = use_case
            .execute(Some("missing"), sample_draft())
            .await
            .unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "project not found");

        gateway.set_load_result(Ok(sample_project()));
        gateway.set_update_result(Err(errors(&["invalid transition"])));
        let err = use_case
            .execute(Some("p1"), sample_draft())
            .await
            .unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "invalid transition");
    }
}

use std::path::Path;
use std::sync::Arc;

use chrono::Utc;
use sha2::{Digest, Sha256};
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use crate::modules::bulk::domain::ports::BulkJobRepository;
use crate::modules::bulk::domain::{BulkJob, FileFormat, FileHash, FileName, JobId};

use super::dto::BulkJobCreatedOutDTO;
use super::{accumulate, database_error, file_too_large};

/// Dados brutos recebidos no multipart do upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateBulkJobInput {
    pub file_name: String,
    pub content: Vec<u8>,
}

/// Cria (ou recupera) um job a partir de um arquivo CSV/XML idempotente.
pub struct CreateBulkJobUseCase {
    jobs: Arc<dyn BulkJobRepository>,
    max_file_bytes: usize,
}

impl CreateBulkJobUseCase {
    pub fn new(jobs: Arc<dyn BulkJobRepository>, max_file_bytes: usize) -> Self {
        Self {
            jobs,
            max_file_bytes,
        }
    }

    pub async fn execute(
        &self,
        uploaded_by: Uuid,
        input: CreateBulkJobInput,
    ) -> DomainResult<BulkJobCreatedOutDTO> {
        if input.content.len() > self.max_file_bytes {
            return Err(file_too_large(self.max_file_bytes));
        }

        let mut errors = DomainErrors::new();
        let file_name = accumulate(FileName::try_new(&input.file_name), &mut errors);

        if input.content.is_empty() {
            errors.extend(DomainErrors::single("file must not be empty"));
        } else if std::str::from_utf8(&input.content).is_err() {
            errors.extend(DomainErrors::single("file content must be UTF-8"));
        }

        let format = match (&file_name, input.content.is_empty()) {
            (Some(name), false) => accumulate(
                detect_matching_format(name.as_str(), &input.content),
                &mut errors,
            ),
            _ => None,
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        let file_name = file_name.expect("validated file name");
        let format = format.expect("validated format");
        let file_sha256 = FileHash::try_new(&sha256_hex(&input.content))?;
        let file_size_bytes = i64::try_from(input.content.len())
            .map_err(|_| DomainErrors::single("file size exceeds supported range"))?;
        let job = BulkJob::new(
            JobId::new_v4(),
            uploaded_by,
            file_name,
            format,
            file_sha256,
            file_size_bytes,
            input.content,
            Utc::now(),
        )?;

        if self.jobs.insert_if_absent(&job).await? {
            return Ok(BulkJobCreatedOutDTO::from_job(&job, false));
        }

        let existing = self
            .jobs
            .find_by_uploader_and_hash(uploaded_by, job.file_sha256())
            .await?
            .ok_or_else(database_error)?;
        Ok(BulkJobCreatedOutDTO::from_job(&existing, true))
    }
}

fn detect_matching_format(file_name: &str, content: &[u8]) -> DomainResult<FileFormat> {
    let extension = Path::new(file_name)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("");
    let declared = FileFormat::parse(extension)?;
    let sniffed = sniff_format(content)
        .ok_or_else(|| DomainErrors::single("file content must contain a non-blank character"))?;
    if declared != sniffed {
        return Err(DomainErrors::single(
            "file extension does not match file content format",
        ));
    }
    Ok(declared)
}

fn sniff_format(content: &[u8]) -> Option<FileFormat> {
    let body = content.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(content);
    body.iter()
        .copied()
        .find(|byte| !byte.is_ascii_whitespace())
        .map(|byte| {
            if byte == b'<' {
                FileFormat::Xml
            } else {
                FileFormat::Csv
            }
        })
}

fn sha256_hex(content: &[u8]) -> String {
    let digest = Sha256::digest(content);
    let mut output = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::bulk::application::test_support::{job_repository, FakeBulkJobRepository};
    use crate::modules::bulk::application::FILE_TOO_LARGE_PREFIX;

    const CSV: &[u8] = b"numero,filial,cliente,loja,data_emissao,status,produto,descricao,quantidade,preco_unitario\nC1,01,0001,01,2026-12-01,Aprovado,PA1,Plano,1,10.50\n";

    fn input(name: &str, content: &[u8]) -> CreateBulkJobInput {
        CreateBulkJobInput {
            file_name: name.into(),
            content: content.to_vec(),
        }
    }

    #[tokio::test]
    async fn creates_csv_job_pending_with_sha256() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        let use_case = CreateBulkJobUseCase::new(job_repository(repo.clone()), 10_000);
        let uploader = Uuid::new_v4();

        let created = use_case
            .execute(uploader, input(" pedidos.csv ", CSV))
            .await
            .unwrap();
        assert!(!created.deduplicated);
        assert_eq!(created.job.status, "Pending");
        assert_eq!(created.job.format, "csv");
        assert_eq!(created.job.file_name, "pedidos.csv");
        assert_eq!(created.job.file_size_bytes, CSV.len() as i64);
        assert_eq!(created.job.uploaded_by, uploader.to_string());
        assert!(created.job.started_at.is_none());
        assert!(created.job.finished_at.is_none());
        assert_eq!(repo.count(), 1);
        assert_eq!(repo.last().unwrap().file_sha256().as_str(), sha256_hex(CSV));
    }

    #[tokio::test]
    async fn same_uploader_and_content_is_deduplicated() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        let use_case = CreateBulkJobUseCase::new(job_repository(repo.clone()), 10_000);
        let uploader = Uuid::new_v4();

        let first = use_case
            .execute(uploader, input("a.csv", CSV))
            .await
            .unwrap();
        let second = use_case
            .execute(uploader, input("renamed.csv", CSV))
            .await
            .unwrap();
        assert!(!first.deduplicated);
        assert!(second.deduplicated);
        assert_eq!(second.job.id, first.job.id);
        assert_eq!(second.job.file_name, "a.csv");
        assert_eq!(repo.count(), 1);

        let other = use_case
            .execute(Uuid::new_v4(), input("a.csv", CSV))
            .await
            .unwrap();
        assert!(!other.deduplicated);
        assert_ne!(other.job.id, first.job.id);
        assert_eq!(repo.count(), 2);
    }

    #[tokio::test]
    async fn accepts_xml_with_bom_and_semicolon_csv() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        let use_case = CreateBulkJobUseCase::new(job_repository(repo.clone()), 10_000);
        let uploader = Uuid::new_v4();
        let xml = b"\xEF\xBB\xBF<pedidos/>";
        let created = use_case
            .execute(uploader, input("a.xml", xml))
            .await
            .unwrap();
        assert_eq!(created.job.format, "xml");

        let csv = b"numero;filial\nC1;01\n";
        let created = use_case
            .execute(uploader, input("a.csv", csv))
            .await
            .unwrap();
        assert_eq!(created.job.format, "csv");
    }

    #[tokio::test]
    async fn rejects_file_above_limit_before_persisting() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        let use_case = CreateBulkJobUseCase::new(job_repository(repo.clone()), 4);
        let errors = use_case
            .execute(Uuid::new_v4(), input("a.csv", b"12345"))
            .await
            .unwrap_err();
        assert!(errors.as_slice()[0]
            .message()
            .starts_with(FILE_TOO_LARGE_PREFIX));
        assert_eq!(repo.count(), 0);

        assert!(use_case
            .execute(Uuid::new_v4(), input("a.csv", b"1234"))
            .await
            .is_ok());
    }

    #[tokio::test]
    async fn accumulates_file_validation_errors() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        let use_case = CreateBulkJobUseCase::new(job_repository(repo.clone()), 10_000);

        let errors = use_case
            .execute(Uuid::new_v4(), input(" ", b""))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
        assert_eq!(
            errors.as_slice()[0].message(),
            "file name must not be blank"
        );
        assert_eq!(errors.as_slice()[1].message(), "file must not be empty");

        let errors = use_case
            .execute(Uuid::new_v4(), input("a.json", CSV))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "unsupported file format");

        let errors = use_case
            .execute(Uuid::new_v4(), input("a.csv", b"<pedidos/>"))
            .await
            .unwrap_err();
        assert_eq!(
            errors.as_slice()[0].message(),
            "file extension does not match file content format"
        );

        let errors = use_case
            .execute(Uuid::new_v4(), input("a.csv", &[0xff, 0xfe]))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "file content must be UTF-8");

        let errors = use_case
            .execute(Uuid::new_v4(), input("a.csv", b"  \n\t "))
            .await
            .unwrap_err();
        assert_eq!(
            errors.as_slice()[0].message(),
            "file content must contain a non-blank character"
        );
        assert_eq!(repo.count(), 0);
    }

    #[tokio::test]
    async fn propagates_repository_failures() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        repo.fail_next_insert();
        let use_case = CreateBulkJobUseCase::new(job_repository(repo.clone()), 10_000);
        let errors = use_case
            .execute(Uuid::new_v4(), input("a.csv", CSV))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");

        let repo = Arc::new(FakeBulkJobRepository::new());
        repo.fail_find();
        let use_case = CreateBulkJobUseCase::new(job_repository(repo), 10_000);
        // Dedup fallback is only observed when insert reports a conflict without a row.
        assert!(use_case
            .execute(Uuid::new_v4(), input("a.csv", CSV))
            .await
            .is_ok());
    }
}

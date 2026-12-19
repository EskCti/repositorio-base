use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};
use tokio::sync::Semaphore;

use crate::config::BulkSettings;
use crate::modules::bulk::application::process_bulk_job::BulkJobProcessor;
use crate::modules::bulk::domain::ports::BulkJobRepository;
use crate::modules::bulk::domain::JobId;

/// Runner in-process de jobs de bulk, limitado por `worker_concurrency`.
#[derive(Clone)]
pub struct TokioBulkJobRunner {
    processor: Arc<dyn BulkJobProcessor>,
    jobs: Arc<dyn BulkJobRepository>,
    semaphore: Arc<Semaphore>,
    sync_processing: bool,
}

impl TokioBulkJobRunner {
    pub fn new(
        processor: Arc<dyn BulkJobProcessor>,
        jobs: Arc<dyn BulkJobRepository>,
        settings: BulkSettings,
    ) -> Self {
        Self {
            processor,
            jobs,
            semaphore: Arc::new(Semaphore::new(settings.worker_concurrency)),
            sync_processing: settings.sync_processing,
        }
    }

    /// Enfileira o job. Em modo síncrono aguarda o processamento antes de retornar.
    pub async fn enqueue(&self, job_id: JobId) -> DomainResult<()> {
        if self.sync_processing {
            let permit = self
                .semaphore
                .clone()
                .acquire_owned()
                .await
                .map_err(|_| DomainErrors::single("bulk worker semaphore closed"))?;
            let result = self.processor.process(job_id).await;
            drop(permit);
            return result;
        }

        let processor = self.processor.clone();
        let semaphore = self.semaphore.clone();
        tokio::spawn(async move {
            let Ok(_permit) = semaphore.acquire_owned().await else {
                tracing::error!(job_id = %job_id, "bulk worker semaphore closed");
                return;
            };
            if let Err(errors) = processor.process(job_id).await {
                tracing::error!(job_id = %job_id, ?errors, "bulk job processing failed");
            }
        });
        Ok(())
    }

    /// Recupera jobs interrompidos no boot: `Processing` volta a `Pending` e
    /// todos os jobs `Pending`/`Processing` são reenfileirados.
    pub async fn recover_interrupted(&self) -> DomainResult<usize> {
        self.jobs.reset_interrupted().await?;
        let unfinished = self.jobs.list_unfinished().await?;
        let count = unfinished.len();
        for job in unfinished {
            self.enqueue(*job.id()).await?;
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use async_trait::async_trait;
    use shared_kernel::DomainResult;

    use super::*;
    use crate::modules::bulk::application::test_support::{
        sample_job, FakeBulkJobProcessor, FakeBulkJobRepository,
    };

    fn settings(concurrency: usize, sync_processing: bool) -> BulkSettings {
        BulkSettings {
            worker_concurrency: concurrency,
            sync_processing,
            ..BulkSettings::default()
        }
    }

    struct BlockingProcessor {
        active: Arc<AtomicUsize>,
        max_active: Arc<AtomicUsize>,
        completed: Arc<AtomicUsize>,
        calls: Arc<std::sync::Mutex<Vec<JobId>>>,
        delay: Duration,
        fail: bool,
    }

    impl BlockingProcessor {
        fn new(delay: Duration, fail: bool) -> Self {
            Self {
                active: Arc::new(AtomicUsize::new(0)),
                max_active: Arc::new(AtomicUsize::new(0)),
                completed: Arc::new(AtomicUsize::new(0)),
                calls: Arc::new(std::sync::Mutex::new(Vec::new())),
                delay,
                fail,
            }
        }
    }

    #[async_trait]
    impl BulkJobProcessor for BlockingProcessor {
        async fn process(&self, job_id: JobId) -> DomainResult<()> {
            self.calls.lock().expect("calls lock").push(job_id);
            let current = self.active.fetch_add(1, Ordering::SeqCst) + 1;
            self.max_active.fetch_max(current, Ordering::SeqCst);
            tokio::time::sleep(self.delay).await;
            self.active.fetch_sub(1, Ordering::SeqCst);
            self.completed.fetch_add(1, Ordering::SeqCst);
            if self.fail {
                Err(DomainErrors::single("processing failed"))
            } else {
                Ok(())
            }
        }
    }

    #[tokio::test]
    async fn sync_mode_processes_inline_and_propagates_errors() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(1, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let processor = Arc::new(FakeBulkJobProcessor::new());
        let runner = TokioBulkJobRunner::new(processor.clone(), jobs.clone(), settings(2, true));

        runner.enqueue(job_id).await.unwrap();
        assert_eq!(processor.called(), vec![job_id]);

        processor.fail();
        let errors = runner.enqueue(job_id).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");

        let failing = Arc::new(BlockingProcessor::new(Duration::ZERO, true));
        let runner = TokioBulkJobRunner::new(failing, jobs, settings(1, true));
        assert!(runner.enqueue(job_id).await.is_err());
    }

    #[tokio::test]
    async fn async_mode_spawns_and_limits_concurrency() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let ids: Vec<JobId> = (0..6)
            .map(|index| {
                let job = sample_job(index, "csv");
                let id = *job.id();
                jobs.insert(job);
                id
            })
            .collect();
        let processor = Arc::new(BlockingProcessor::new(Duration::from_millis(30), false));
        let runner = TokioBulkJobRunner::new(processor.clone(), jobs, settings(2, false));

        for id in &ids {
            runner.enqueue(*id).await.unwrap();
        }
        for _ in 0..100 {
            if processor.completed.load(Ordering::SeqCst) == ids.len() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(processor.completed.load(Ordering::SeqCst), ids.len());
        assert!(processor.max_active.load(Ordering::SeqCst) <= 2);
        assert!(processor.max_active.load(Ordering::SeqCst) >= 2);
        assert_eq!(processor.calls.lock().expect("calls lock").len(), ids.len());
    }

    #[tokio::test]
    async fn async_mode_logs_processor_error_without_failing_enqueue() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(1, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let processor = Arc::new(BlockingProcessor::new(Duration::ZERO, true));
        let runner = TokioBulkJobRunner::new(processor.clone(), jobs, settings(1, false));
        runner.enqueue(job_id).await.unwrap();
        for _ in 0..100 {
            if processor.completed.load(Ordering::SeqCst) == 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert_eq!(processor.completed.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn recovery_resets_processing_and_enqueues_unfinished() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let pending = sample_job(1, "csv");
        let pending_id = *pending.id();
        let mut processing = sample_job(2, "xml");
        let processing_id = *processing.id();
        processing.start(chrono::Utc::now()).unwrap();
        let completed = {
            let mut job = sample_job(3, "csv");
            job.start(chrono::Utc::now()).unwrap();
            job.record_progress(1, 1, 1, 0).unwrap();
            job.finish(
                crate::modules::bulk::domain::BulkJobStatus::Completed,
                chrono::Utc::now(),
            )
            .unwrap();
            job
        };
        let completed_id = *completed.id();
        jobs.insert(pending);
        jobs.insert(processing);
        jobs.insert(completed);
        let processor = Arc::new(FakeBulkJobProcessor::new());
        let runner = TokioBulkJobRunner::new(processor.clone(), jobs.clone(), settings(1, true));

        let count = runner.recover_interrupted().await.unwrap();
        assert_eq!(count, 2);
        assert_eq!(
            jobs.get(&processing_id).unwrap().status(),
            crate::modules::bulk::domain::BulkJobStatus::Pending
        );
        assert_eq!(jobs.get(&processing_id).unwrap().started_at(), None);
        assert_eq!(
            jobs.get(&pending_id).unwrap().status(),
            crate::modules::bulk::domain::BulkJobStatus::Pending
        );
        assert_eq!(
            jobs.get(&completed_id).unwrap().status(),
            crate::modules::bulk::domain::BulkJobStatus::Completed
        );
        assert_eq!(processor.called(), vec![pending_id, processing_id]);
    }

    #[tokio::test]
    async fn recovery_propagates_repository_failures() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let processor = Arc::new(FakeBulkJobProcessor::new());
        let runner = TokioBulkJobRunner::new(processor, jobs.clone(), settings(1, true));
        jobs.fail_reset();
        assert!(runner.recover_interrupted().await.is_err());
        jobs.fail_unfinished();
        let jobs2 = Arc::new(FakeBulkJobRepository::new());
        jobs2.fail_unfinished();
        let runner2 = TokioBulkJobRunner::new(
            Arc::new(FakeBulkJobProcessor::new()),
            jobs2,
            settings(1, true),
        );
        assert!(runner2.recover_interrupted().await.is_err());
    }
}

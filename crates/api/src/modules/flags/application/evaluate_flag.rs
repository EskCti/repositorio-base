use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};
use tracing::Instrument;

use crate::modules::flags::domain::ports::{FeatureFlagRepository, FlagCachePort};
use crate::modules::flags::domain::{Evaluation, FeatureFlag, FlagEnvironment, FlagKey};
use crate::telemetry::metrics;
use crate::telemetry::spans;

use super::{accumulate, message_list};

/// Resultado da avaliação com metadados de cache e identificação normalizada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationOutcome {
    pub key: FlagKey,
    pub environment: FlagEnvironment,
    pub evaluation: Evaluation,
    pub cache_hit: bool,
}

/// Avalia uma flag de forma determinística, usando cache de definição.
pub struct EvaluateFlagUseCase {
    flags: Arc<dyn FeatureFlagRepository>,
    cache: Arc<dyn FlagCachePort>,
}

impl EvaluateFlagUseCase {
    pub fn new(flags: Arc<dyn FeatureFlagRepository>, cache: Arc<dyn FlagCachePort>) -> Self {
        Self { flags, cache }
    }

    pub async fn execute(
        &self,
        environment: &str,
        key: &str,
        subject: Option<&str>,
    ) -> DomainResult<EvaluationOutcome> {
        let mut errors = DomainErrors::new();
        let environment = accumulate(FlagEnvironment::parse(environment), &mut errors);
        let key = accumulate(FlagKey::try_new(key), &mut errors);
        let subject = match subject.map(str::trim).filter(|raw| !raw.is_empty()) {
            Some(raw) if raw.chars().count() > 100 => {
                errors.extend(DomainErrors::single(
                    "subject must be at most 100 characters",
                ));
                None
            }
            Some(raw) => Some(raw.to_string()),
            None => None,
        };
        if !errors.is_empty() {
            return Err(errors);
        }
        let environment = environment.expect("validated environment");
        let key = key.expect("validated key");

        let span = tracing::info_span!(
            "flag_evaluate",
            key = %key.as_str(),
            environment = %environment.as_str(),
            subject = ?subject,
            error = tracing::field::Empty
        );
        let result = async move {
            let cached = match self.cache.get(environment, &key).await {
                Ok(value) => value,
                Err(found) => {
                    tracing::warn!(?found, "flag cache read error; treating as miss");
                    None
                }
            };
            let (flag, cache_hit) = match cached {
                Some(flag) => (Some(flag), true),
                None => {
                    let flag: Option<FeatureFlag> =
                        self.flags.find_by_key(environment, &key).await?;
                    if let Some(flag) = &flag {
                        if let Err(found) = self.cache.set(flag).await {
                            tracing::warn!(
                                ?found,
                                "flag cache write error; continuing without cache"
                            );
                        }
                    }
                    (flag, false)
                }
            };

            let evaluation = match flag {
                Some(flag) => flag.evaluate(subject.as_deref()),
                None => Evaluation::not_found(),
            };
            metrics::record_flag_evaluation(if evaluation.enabled {
                "enabled"
            } else {
                "disabled"
            });
            Ok(EvaluationOutcome {
                key,
                environment,
                evaluation,
                cache_hit,
            })
        }
        .instrument(span.clone())
        .await;
        if let Err(errors) = &result {
            spans::record_error(&span, message_list(errors).join("; "));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::modules::flags::application::test_support::{
        cache_port, flags_repository, sample_actor, sample_flag, FakeFeatureFlagRepository,
        FakeFlagCache,
    };
    use crate::modules::flags::domain::{EvaluationReason, UpdateFlagParams};
    use crate::modules::flags::infrastructure::InMemoryFlagCache;

    fn use_case(
        flags: Arc<FakeFeatureFlagRepository>,
        cache: Arc<FakeFlagCache>,
    ) -> EvaluateFlagUseCase {
        EvaluateFlagUseCase::new(flags_repository(flags), cache_port(cache))
    }

    #[tokio::test]
    async fn validates_environment_key_and_subject_accumulating_errors() {
        let use_case = use_case(
            Arc::new(FakeFeatureFlagRepository::new()),
            Arc::new(FakeFlagCache::new()),
        );
        let errors = use_case
            .execute("qa", "Invalid Key!", Some(&"s".repeat(101)))
            .await
            .unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert_eq!(messages.len(), 3);
        assert!(messages.contains(&"invalid flag environment"));
        assert!(messages.iter().any(|msg| msg.contains("flag key")));
        assert!(messages.iter().any(|msg| msg.contains("subject")));
    }

    #[tokio::test]
    async fn cache_hit_skips_repository() {
        let flag = sample_flag("production", "checkout-v2");
        let cache = Arc::new(FakeFlagCache::new());
        cache.seed(flag);
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        repo.fail_find();

        let outcome = use_case(repo.clone(), cache.clone())
            .execute("production", "checkout-v2", Some(" alice "))
            .await
            .unwrap();
        assert!(outcome.cache_hit);
        assert_eq!(outcome.environment, FlagEnvironment::Production);
        assert_eq!(outcome.key.as_str(), "checkout-v2");
        assert!(outcome.evaluation.enabled);
        assert_eq!(outcome.evaluation.reason, EvaluationReason::TargetMatch);
        assert_eq!(repo.find_by_key_calls(), 0);
        assert_eq!(cache.get_calls(), 1);
    }

    #[tokio::test]
    async fn miss_reads_repository_sets_cache_and_next_call_hits() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        repo.insert(sample_flag("production", "checkout-v2"));
        let cache = Arc::new(FakeFlagCache::new());
        let use_case = use_case(repo.clone(), cache.clone());

        let first = use_case
            .execute("production", "checkout-v2", Some("alice"))
            .await
            .unwrap();
        assert!(!first.cache_hit);
        assert!(first.evaluation.enabled);
        assert_eq!(first.evaluation.reason, EvaluationReason::TargetMatch);
        assert_eq!(repo.find_by_key_calls(), 1);
        assert_eq!(cache.set_calls(), 1);
        assert!(cache.contains(
            FlagEnvironment::Production,
            &FlagKey::try_new("checkout-v2").unwrap()
        ));

        repo.fail_find();
        let second = use_case
            .execute("production", "checkout-v2", Some("alice"))
            .await
            .unwrap();
        assert!(second.cache_hit);
        assert_eq!(repo.find_by_key_calls(), 1);
    }

    #[tokio::test]
    async fn missing_flag_returns_not_found_without_caching() {
        let cache = Arc::new(FakeFlagCache::new());
        let outcome = use_case(Arc::new(FakeFeatureFlagRepository::new()), cache.clone())
            .execute("production", "missing-flag", None)
            .await
            .unwrap();
        assert!(!outcome.cache_hit);
        assert!(!outcome.evaluation.enabled);
        assert_eq!(outcome.evaluation.reason, EvaluationReason::FlagNotFound);
        assert_eq!(cache.set_calls(), 0);
        assert!(!cache.contains(
            FlagEnvironment::Production,
            &FlagKey::try_new("missing-flag").unwrap()
        ));
    }

    #[tokio::test]
    async fn cache_errors_are_treated_as_miss_and_never_block() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        repo.insert(sample_flag("production", "checkout-v2"));
        let cache = Arc::new(FakeFlagCache::new());
        cache.fail_get();
        cache.fail_set();

        let outcome = use_case(repo, cache.clone())
            .execute("production", "checkout-v2", None)
            .await
            .unwrap();
        assert!(!outcome.cache_hit);
        assert_eq!(outcome.evaluation.reason, EvaluationReason::SubjectRequired);
        assert_eq!(cache.get_calls(), 1);
        assert_eq!(cache.set_calls(), 1);
    }

    #[tokio::test]
    async fn disabled_and_archived_flags_are_evaluated_correctly() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        let mut disabled = sample_flag("production", "checkout-v2");
        disabled
            .update(
                UpdateFlagParams {
                    enabled: Some(false),
                    ..Default::default()
                },
                sample_actor(),
                chrono::Utc::now(),
            )
            .unwrap();
        repo.insert(disabled);

        let mut archived = sample_flag("production", "old-checkout");
        archived
            .archive(sample_actor(), chrono::Utc::now())
            .unwrap();
        repo.insert(archived);

        let use_case = use_case(repo, Arc::new(FakeFlagCache::new()));
        let disabled_outcome = use_case
            .execute("production", "checkout-v2", Some("alice"))
            .await
            .unwrap();
        assert!(!disabled_outcome.evaluation.enabled);
        assert_eq!(
            disabled_outcome.evaluation.reason,
            EvaluationReason::FlagDisabled
        );

        let archived_outcome = use_case
            .execute("production", "old-checkout", Some("alice"))
            .await
            .unwrap();
        assert!(!archived_outcome.evaluation.enabled);
        assert_eq!(
            archived_outcome.evaluation.reason,
            EvaluationReason::FlagArchived
        );
    }

    #[tokio::test]
    async fn ttl_zero_cache_always_misses() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        repo.insert(sample_flag("production", "checkout-v2"));
        let cache: Arc<dyn FlagCachePort> = Arc::new(InMemoryFlagCache::new(0));
        let use_case = EvaluateFlagUseCase::new(flags_repository(repo.clone()), cache);

        let first = use_case
            .execute("production", "checkout-v2", None)
            .await
            .unwrap();
        let second = use_case
            .execute("production", "checkout-v2", None)
            .await
            .unwrap();
        assert!(!first.cache_hit);
        assert!(!second.cache_hit);
        assert_eq!(repo.find_by_key_calls(), 2);
    }

    #[tokio::test]
    async fn repository_errors_propagate() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        repo.fail_find();
        let errors = use_case(repo, Arc::new(FakeFlagCache::new()))
            .execute("production", "checkout-v2", None)
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}

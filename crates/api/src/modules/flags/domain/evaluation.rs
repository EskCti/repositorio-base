use sha2::{Digest, Sha256};

use super::value_objects::{FlagStatus, TargetSubjects};

/// Motivo observável da decisão de avaliação de uma flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationReason {
    FlagNotFound,
    FlagArchived,
    FlagDisabled,
    TargetMatch,
    RolloutIncluded,
    RolloutExcluded,
    SubjectRequired,
}

impl EvaluationReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FlagNotFound => "FlagNotFound",
            Self::FlagArchived => "FlagArchived",
            Self::FlagDisabled => "FlagDisabled",
            Self::TargetMatch => "TargetMatch",
            Self::RolloutIncluded => "RolloutIncluded",
            Self::RolloutExcluded => "RolloutExcluded",
            Self::SubjectRequired => "SubjectRequired",
        }
    }
}

/// Resultado puro da avaliação de uma flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evaluation {
    pub enabled: bool,
    pub reason: EvaluationReason,
}

impl Evaluation {
    pub fn not_found() -> Self {
        Self {
            enabled: false,
            reason: EvaluationReason::FlagNotFound,
        }
    }
}

/// Bucket determinístico 0..=99 para o par `(environment, key, subject)`.
///
/// Usa os 8 primeiros bytes (big-endian) do SHA-256 de
/// `"{environment}:{key}:{normalized_subject}"` módulo 100.
pub fn rollout_bucket(environment: &str, key: &str, normalized_subject: &str) -> u8 {
    let mut hasher = Sha256::new();
    hasher.update(format!("{environment}:{key}:{normalized_subject}").as_bytes());
    let digest = hasher.finalize();
    let mut first = [0u8; 8];
    first.copy_from_slice(&digest[..8]);
    (u64::from_be_bytes(first) % 100) as u8
}

/// Normaliza um subject opcional (trim + lowercase) para allowlist e bucket.
pub fn normalize_subject(subject: Option<&str>) -> Option<String> {
    subject
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
        .map(str::to_lowercase)
}

/// Avalia a flag para um subject opcional, seguindo a ordem documentada no design.
pub fn evaluate_flag(
    status: FlagStatus,
    enabled: bool,
    rollout_percentage: u8,
    environment: &str,
    key: &str,
    target_subjects: &TargetSubjects,
    subject: Option<&str>,
) -> Evaluation {
    if status.is_archived() {
        return Evaluation {
            enabled: false,
            reason: EvaluationReason::FlagArchived,
        };
    }
    if !enabled {
        return Evaluation {
            enabled: false,
            reason: EvaluationReason::FlagDisabled,
        };
    }

    let normalized = normalize_subject(subject);
    if let Some(subject) = normalized.as_deref() {
        if target_subjects.contains(subject) {
            return Evaluation {
                enabled: true,
                reason: EvaluationReason::TargetMatch,
            };
        }
        let bucket = rollout_bucket(environment, key, subject);
        if bucket < rollout_percentage {
            return Evaluation {
                enabled: true,
                reason: EvaluationReason::RolloutIncluded,
            };
        }
        return Evaluation {
            enabled: false,
            reason: EvaluationReason::RolloutExcluded,
        };
    }

    match rollout_percentage {
        100 => Evaluation {
            enabled: true,
            reason: EvaluationReason::RolloutIncluded,
        },
        0 => Evaluation {
            enabled: false,
            reason: EvaluationReason::RolloutExcluded,
        },
        _ => Evaluation {
            enabled: false,
            reason: EvaluationReason::SubjectRequired,
        },
    }
}

/// Helper de teste para obter o bucket de um par conhecido sem duplicar SHA-256.
#[cfg(test)]
pub(crate) fn bucket_for(environment: &str, key: &str, subject: &str) -> u8 {
    rollout_bucket(environment, key, &subject.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluate(
        status: FlagStatus,
        enabled: bool,
        rollout: u8,
        targets: &[&str],
        subject: Option<&str>,
    ) -> Evaluation {
        let targets: Vec<String> = targets.iter().map(|item| item.to_string()).collect();
        let targets = TargetSubjects::try_new(&targets).expect("valid targets");
        evaluate_flag(
            status,
            enabled,
            rollout,
            "production",
            "checkout-v2",
            &targets,
            subject,
        )
    }

    #[test]
    fn reason_names_match_contract() {
        assert_eq!(EvaluationReason::FlagNotFound.as_str(), "FlagNotFound");
        assert_eq!(EvaluationReason::FlagArchived.as_str(), "FlagArchived");
        assert_eq!(EvaluationReason::FlagDisabled.as_str(), "FlagDisabled");
        assert_eq!(EvaluationReason::TargetMatch.as_str(), "TargetMatch");
        assert_eq!(
            EvaluationReason::RolloutIncluded.as_str(),
            "RolloutIncluded"
        );
        assert_eq!(
            EvaluationReason::RolloutExcluded.as_str(),
            "RolloutExcluded"
        );
        assert_eq!(
            EvaluationReason::SubjectRequired.as_str(),
            "SubjectRequired"
        );
        assert_eq!(
            Evaluation::not_found(),
            Evaluation {
                enabled: false,
                reason: EvaluationReason::FlagNotFound
            }
        );
    }

    #[test]
    fn rollout_bucket_has_fixed_vectors_and_is_deterministic() {
        assert_eq!(bucket_for("production", "checkout-v2", "alice"), 68);
        assert_eq!(bucket_for("production", "checkout-v2", "bob"), 38);
        assert_eq!(bucket_for("production", "checkout-v2", "user-1"), 31);
        assert_eq!(bucket_for("staging", "dark-mode", "alice"), 45);
        assert_eq!(
            rollout_bucket("production", "checkout-v2", "alice"),
            rollout_bucket("production", "checkout-v2", "alice")
        );
    }

    #[test]
    fn archived_and_disabled_take_precedence_over_targets() {
        let archived = evaluate(FlagStatus::Archived, true, 100, &["alice"], Some("alice"));
        assert_eq!(
            archived,
            Evaluation {
                enabled: false,
                reason: EvaluationReason::FlagArchived
            }
        );

        let disabled = evaluate(FlagStatus::Active, false, 100, &["alice"], Some("alice"));
        assert_eq!(
            disabled,
            Evaluation {
                enabled: false,
                reason: EvaluationReason::FlagDisabled
            }
        );
    }

    #[test]
    fn target_allowlist_matches_case_insensitively_and_trims() {
        let result = evaluate(FlagStatus::Active, true, 0, &["Alice"], Some("  ALICE "));
        assert_eq!(
            result,
            Evaluation {
                enabled: true,
                reason: EvaluationReason::TargetMatch
            }
        );

        let outsider = evaluate(FlagStatus::Active, true, 0, &["Alice"], Some("bob"));
        assert_eq!(
            outsider,
            Evaluation {
                enabled: false,
                reason: EvaluationReason::RolloutExcluded
            }
        );
    }

    #[test]
    fn rollout_with_subject_uses_bucket_threshold() {
        // alice = 68, bob = 38, user-1 = 31 em production/checkout-v2.
        let included = evaluate(FlagStatus::Active, true, 50, &[], Some("bob"));
        assert_eq!(
            included,
            Evaluation {
                enabled: true,
                reason: EvaluationReason::RolloutIncluded
            }
        );

        let excluded = evaluate(FlagStatus::Active, true, 50, &[], Some("alice"));
        assert_eq!(
            excluded,
            Evaluation {
                enabled: false,
                reason: EvaluationReason::RolloutExcluded
            }
        );

        let boundary_excluded = evaluate(FlagStatus::Active, true, 38, &[], Some("bob"));
        assert_eq!(
            boundary_excluded,
            Evaluation {
                enabled: false,
                reason: EvaluationReason::RolloutExcluded
            }
        );

        let boundary_included = evaluate(FlagStatus::Active, true, 39, &[], Some("bob"));
        assert_eq!(
            boundary_included,
            Evaluation {
                enabled: true,
                reason: EvaluationReason::RolloutIncluded
            }
        );
    }

    #[test]
    fn rollout_zero_and_hundred_with_subject_are_total() {
        let none = evaluate(FlagStatus::Active, true, 0, &[], Some("bob"));
        assert!(!none.enabled);
        assert_eq!(none.reason, EvaluationReason::RolloutExcluded);

        let all = evaluate(FlagStatus::Active, true, 100, &[], Some("alice"));
        assert!(all.enabled);
        assert_eq!(all.reason, EvaluationReason::RolloutIncluded);
    }

    #[test]
    fn without_subject_uses_toggle_and_rollout_totals() {
        let full = evaluate(FlagStatus::Active, true, 100, &[], None);
        assert_eq!(
            full,
            Evaluation {
                enabled: true,
                reason: EvaluationReason::RolloutIncluded
            }
        );

        let zero = evaluate(FlagStatus::Active, true, 0, &[], None);
        assert_eq!(
            zero,
            Evaluation {
                enabled: false,
                reason: EvaluationReason::RolloutExcluded
            }
        );

        let intermediate = evaluate(FlagStatus::Active, true, 50, &[], None);
        assert_eq!(
            intermediate,
            Evaluation {
                enabled: false,
                reason: EvaluationReason::SubjectRequired
            }
        );

        let blank = evaluate(FlagStatus::Active, true, 100, &[], Some("   "));
        assert_eq!(
            blank,
            Evaluation {
                enabled: true,
                reason: EvaluationReason::RolloutIncluded
            }
        );
    }
}

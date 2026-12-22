-- 0008_feature_flags
-- EP-103 Feature Flags (R1): definições de flags por ambiente e trilha de auditoria.
-- Schema próprio do módulo; ator/criador/atualizador referenciam Identity apenas por ID (sem FK cross-BC).

CREATE TABLE feature_flags (
    id UUID PRIMARY KEY,
    flag_key TEXT NOT NULL,
    environment TEXT NOT NULL CHECK (environment IN ('development', 'staging', 'production')),
    name TEXT NOT NULL,
    description TEXT,
    enabled BOOLEAN NOT NULL DEFAULT true,
    rollout_percentage SMALLINT NOT NULL DEFAULT 0 CHECK (rollout_percentage BETWEEN 0 AND 100),
    target_subjects JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'archived')),
    created_by UUID NOT NULL,
    updated_by UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    CONSTRAINT uq_feature_flags_environment_key UNIQUE (environment, flag_key)
);

CREATE INDEX ix_feature_flags_environment_status ON feature_flags (environment, status);
CREATE INDEX ix_feature_flags_updated_at ON feature_flags (updated_at DESC);

CREATE TABLE feature_flag_audit (
    id BIGSERIAL PRIMARY KEY,
    flag_id UUID NOT NULL REFERENCES feature_flags (id) ON DELETE CASCADE,
    action TEXT NOT NULL CHECK (action IN ('created', 'updated', 'archived')),
    actor_id UUID NOT NULL,
    changed_at TIMESTAMPTZ NOT NULL,
    snapshot JSONB NOT NULL
);

CREATE INDEX ix_feature_flag_audit_flag_changed ON feature_flag_audit (flag_id, changed_at DESC, id DESC);

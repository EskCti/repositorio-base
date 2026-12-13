-- 0003_catalog_projects
-- BC-01 Catalog (EP-002): agregado Project e vínculos N:N.
-- FKs lógicas por id (sem FK física cross-módulo) — DEC-001.
-- Pares (project_id, team_id/tech_id) são PK para garantir idempotência.

CREATE TABLE projects (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL CHECK (
        status IN ('Planned', 'InProgress', 'Completed', 'Cancelled', 'Archived')
    ),
    start_date DATE,
    end_date DATE,
    owner_id UUID NOT NULL,
    archived_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ck_projects_period CHECK (
        (start_date IS NULL AND end_date IS NULL)
        OR (start_date IS NOT NULL AND end_date IS NOT NULL AND start_date <= end_date)
    )
);

CREATE INDEX ix_projects_status ON projects (status);
CREATE INDEX ix_projects_owner_id ON projects (owner_id);

CREATE TABLE project_teams (
    project_id UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    team_id UUID NOT NULL,
    PRIMARY KEY (project_id, team_id)
);

CREATE TABLE project_techs (
    project_id UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    tech_id UUID NOT NULL,
    PRIMARY KEY (project_id, tech_id)
);

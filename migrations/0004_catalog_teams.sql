-- 0004_catalog_teams
-- BC-01 Catalog (EP-002): equipes e membros internos.
-- Membro é único por e-mail normalizado dentro da equipe (RN-004/DEC-012);
-- a mesma pessoa pode participar de N equipes.

CREATE TABLE teams (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE members (
    id UUID PRIMARY KEY,
    team_id UUID NOT NULL REFERENCES teams (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    email TEXT NOT NULL,
    role TEXT NOT NULL CHECK (
        role IN ('Leader', 'Developer', 'QA', 'ProductOwner', 'Designer', 'Other')
    ),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX ux_members_team_email ON members (team_id, lower(email));
CREATE INDEX ix_members_team_id ON members (team_id);

-- 0006_showcase_entries
-- BC-02 Showcase (EP-003): entradas das 20 ideias da vitrine.
-- idea_number único 1..20; invariante DEC-014 (Done exige README + demo link).

CREATE TABLE showcase_entries (
    id UUID PRIMARY KEY,
    idea_number SMALLINT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    summary TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL CHECK (status IN ('Planned', 'InProgress', 'Done')),
    release TEXT NOT NULL CHECK (release IN ('Mvp', 'R1', 'R2', 'R3', 'R4')),
    demo_link TEXT,
    readme_md TEXT NOT NULL DEFAULT '',
    project_ref UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ck_showcase_idea_number CHECK (idea_number BETWEEN 1 AND 20),
    CONSTRAINT ck_showcase_title_length CHECK (char_length(title) BETWEEN 2 AND 120),
    CONSTRAINT ck_showcase_summary_length CHECK (char_length(summary) <= 500),
    CONSTRAINT ck_showcase_done_requires_readme_demo CHECK (
        status <> 'Done'
        OR (char_length(btrim(readme_md)) > 0 AND demo_link IS NOT NULL)
    )
);

CREATE INDEX ix_showcase_entries_release ON showcase_entries (release);
CREATE INDEX ix_showcase_entries_status ON showcase_entries (status);

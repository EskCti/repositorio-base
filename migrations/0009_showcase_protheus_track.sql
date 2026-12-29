-- 0009_showcase_protheus_track
-- EP-106: trilha Portfolio/Protheus no Showcase (20 ideias + 4 passos Protheus).
-- Aditiva: as 20 entradas existentes recebem Portfolio pelo default.

ALTER TABLE showcase_entries
    ADD COLUMN track TEXT NOT NULL DEFAULT 'Portfolio'
    CHECK (track IN ('Portfolio', 'Protheus'));

ALTER TABLE showcase_entries
    DROP CONSTRAINT ck_showcase_idea_number;

ALTER TABLE showcase_entries
    ADD CONSTRAINT ck_showcase_idea_number CHECK (idea_number BETWEEN 1 AND 24);

ALTER TABLE showcase_entries
    ADD CONSTRAINT ck_showcase_track_matches_idea CHECK (
        (track = 'Portfolio' AND idea_number BETWEEN 1 AND 20)
        OR (track = 'Protheus' AND idea_number BETWEEN 21 AND 24)
    );

CREATE INDEX ix_showcase_entries_track ON showcase_entries (track);

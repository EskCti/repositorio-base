-- 0005_catalog_technologies
-- BC-01 Catalog (EP-002): catálogo global de tecnologias normalizadas.
-- Tag normalizada (trim/lowercase/colapso) com unicidade global (RN-005/DEC-016).

CREATE TABLE technologies (
    id UUID PRIMARY KEY,
    tag TEXT NOT NULL,
    category TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ck_technologies_category CHECK (
        category IS NULL
        OR category IN ('Language', 'Framework', 'Database', 'Cloud', 'Tool', 'Other')
    ),
    CONSTRAINT ck_technologies_tag_length CHECK (char_length(tag) BETWEEN 1 AND 40)
);

CREATE UNIQUE INDEX ux_technologies_tag ON technologies (lower(tag));
CREATE INDEX ix_technologies_category ON technologies (category);

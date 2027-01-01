-- 0011_showcase_media
-- EP-108: Showcase imersivo — descrição detalhada, links rotulados e galeria de mídias.

ALTER TABLE showcase_entries
    ADD COLUMN details_md TEXT NOT NULL DEFAULT '',
    ADD COLUMN repo_link TEXT,
    ADD COLUMN demo_link_label TEXT;

ALTER TABLE showcase_entries
    ADD CONSTRAINT ck_showcase_details_length CHECK (char_length(details_md) <= 10000);

ALTER TABLE showcase_entries
    ADD CONSTRAINT ck_showcase_repo_link_not_blank CHECK (
        repo_link IS NULL OR char_length(btrim(repo_link)) > 0
    );

ALTER TABLE showcase_entries
    ADD CONSTRAINT ck_showcase_demo_link_label_length CHECK (
        demo_link_label IS NULL OR char_length(btrim(demo_link_label)) BETWEEN 1 AND 120
    );

CREATE TABLE showcase_entry_media (
    id UUID PRIMARY KEY,
    idea_number SMALLINT NOT NULL REFERENCES showcase_entries (idea_number) ON DELETE CASCADE,
    position SMALLINT NOT NULL CHECK (position >= 0),
    kind TEXT NOT NULL CHECK (kind IN ('Photo', 'Video')),
    url TEXT NOT NULL CHECK (char_length(btrim(url)) > 0),
    thumbnail_url TEXT,
    alt_text TEXT NOT NULL,
    caption TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_showcase_entry_media_idea_position UNIQUE (idea_number, position),
    CONSTRAINT ck_showcase_media_alt_text CHECK (char_length(btrim(alt_text)) BETWEEN 1 AND 200),
    CONSTRAINT ck_showcase_media_caption CHECK (caption IS NULL OR char_length(caption) <= 300),
    CONSTRAINT ck_showcase_media_thumbnail_not_blank CHECK (
        thumbnail_url IS NULL OR char_length(btrim(thumbnail_url)) > 0
    ),
    CONSTRAINT ck_showcase_media_video_requires_thumbnail CHECK (
        kind <> 'Video' OR thumbnail_url IS NOT NULL
    )
);

CREATE INDEX ix_showcase_entry_media_idea_position
    ON showcase_entry_media (idea_number, position);

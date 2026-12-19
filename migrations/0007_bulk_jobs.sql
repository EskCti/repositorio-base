-- 0007_bulk_jobs
-- EP-102 Bulk Process (R1): jobs de ingestão, pedidos/itens válidos e erros por linha.
-- Schema próprio do módulo; `uploaded_by` referencia Identity apenas por ID (sem FK cross-BC).

CREATE TABLE bulk_jobs (
    id UUID PRIMARY KEY,
    uploaded_by UUID NOT NULL,
    file_name TEXT NOT NULL,
    format TEXT NOT NULL CHECK (format IN ('csv', 'xml')),
    file_sha256 TEXT NOT NULL,
    file_size_bytes BIGINT NOT NULL CHECK (file_size_bytes >= 0),
    content BYTEA,
    status TEXT NOT NULL CHECK (
        status IN ('Pending', 'Processing', 'Completed', 'CompletedWithErrors', 'Failed')
    ),
    total_rows BIGINT NOT NULL DEFAULT 0 CHECK (total_rows >= 0),
    processed_rows BIGINT NOT NULL DEFAULT 0 CHECK (processed_rows >= 0),
    success_rows BIGINT NOT NULL DEFAULT 0 CHECK (success_rows >= 0),
    error_rows BIGINT NOT NULL DEFAULT 0 CHECK (error_rows >= 0),
    failure_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    started_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    CONSTRAINT uq_bulk_jobs_uploader_sha UNIQUE (uploaded_by, file_sha256)
);

CREATE INDEX ix_bulk_jobs_status_created ON bulk_jobs (status, created_at DESC);

CREATE TABLE bulk_orders (
    id UUID PRIMARY KEY,
    job_id UUID NOT NULL REFERENCES bulk_jobs (id) ON DELETE CASCADE,
    order_number TEXT NOT NULL,
    branch TEXT NOT NULL,
    customer_code TEXT NOT NULL,
    store_code TEXT NOT NULL,
    issue_date DATE NOT NULL,
    order_status TEXT NOT NULL,
    total_value NUMERIC(18, 2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_bulk_orders_job_number_branch UNIQUE (job_id, order_number, branch)
);

CREATE INDEX ix_bulk_orders_job ON bulk_orders (job_id);

CREATE TABLE bulk_order_items (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL REFERENCES bulk_orders (id) ON DELETE CASCADE,
    product_code TEXT NOT NULL,
    description TEXT NOT NULL,
    quantity NUMERIC(18, 4) NOT NULL,
    unit_price NUMERIC(18, 2) NOT NULL
);

CREATE INDEX ix_bulk_order_items_order ON bulk_order_items (order_id);

CREATE TABLE bulk_row_errors (
    id BIGSERIAL PRIMARY KEY,
    job_id UUID NOT NULL REFERENCES bulk_jobs (id) ON DELETE CASCADE,
    row_number BIGINT NOT NULL,
    field TEXT,
    message TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX ix_bulk_row_errors_job_row ON bulk_row_errors (job_id, row_number, id);

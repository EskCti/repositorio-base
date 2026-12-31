-- BC-04 ml-pricing (EP-107): schema próprio do precificador, sem FK/join cross-BC (DEC-029).
CREATE TABLE IF NOT EXISTS ml_pricing_offers (
    id UUID PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    supplier_cost_cents BIGINT NOT NULL CHECK (supplier_cost_cents >= 0),
    fee_percent_bps INTEGER NOT NULL CHECK (fee_percent_bps BETWEEN 0 AND 10000),
    fee_fixed_cents BIGINT NOT NULL CHECK (fee_fixed_cents >= 0),
    shipping_cost_cents BIGINT NOT NULL CHECK (shipping_cost_cents >= 0),
    current_price_cents BIGINT NOT NULL CHECK (current_price_cents > 0),
    target_margin_bps INTEGER NOT NULL CHECK (target_margin_bps BETWEEN 0 AND 10000),
    ncm TEXT NULL,
    ean TEXT NULL,
    csosn TEXT NULL,
    status TEXT NOT NULL DEFAULT 'Active' CHECK (status IN ('Active', 'Inactive')),
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_ml_pricing_offers_status
    ON ml_pricing_offers (status);
CREATE INDEX IF NOT EXISTS ix_ml_pricing_offers_updated_at
    ON ml_pricing_offers (updated_at DESC);

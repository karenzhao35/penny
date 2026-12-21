ALTER TABLE transaction
    ALTER COLUMN id SET DEFAULT gen_random_uuid(),
    ALTER COLUMN occurred_at SET DEFAULT now(),
    ADD COLUMN created_at TIMESTAMPTZ NOT NULL DEFAULT now();

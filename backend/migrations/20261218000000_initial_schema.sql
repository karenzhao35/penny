CREATE TYPE IF NOT EXISTS transaction_type AS ENUM (
    'income',
    'expense',
    'transfer'
);

CREATE TYPE IF NOT EXISTS transaction_source AS ENUM (
    'manual',
    'apple_pay',
    'bank_notification',
    'recurring_transaction'
);

CREATE TYPE IF NOT EXISTS budget_bucket AS ENUM (
    'needs',
    'lifestyle',
    'family',
    'financial_goals'
);

CREATE TYPE IF NOT EXISTS recurrence_frequency AS ENUM (
    'daily',
    'weekly',
    'biweekly',
    'monthly',
    'yearly'
);

CREATE TYPE IF NOT EXISTS transaction_category AS ENUM (
    'housing',
    'utilities',
    'health',
    'grocery',
    'transportation',
    'debt_repayment',
    
    'dining',
    'cafe',
    'entertainment',
    'shopping',
    'hobby',
    'other',
    
    'pet',
    'family',
    'gift',
    
    'investment',

	'income'
);

CREATE EXTENSION IF NOT EXISTS btree_gist;

CREATE TABLE IF NOT EXISTS budget (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES auth.users(id),
    start_month DATE NOT NULL,
    end_month DATE,
    budget_income_cents BIGINT NOT NULL
        CHECK (budget_income_cents >= 0),

    CHECK (
        end_month IS NULL OR end_month > start_month
    ),

    CONSTRAINT no_overlapping_budgets
        EXCLUDE USING gist (
            user_id WITH =,
            daterange(start_month, end_month, '[)') WITH &&
        )
);

CREATE TABLE IF NOT EXISTS split (
    budget_id UUID NOT NULL REFERENCES budget(id)
        ON DELETE CASCADE,
    bucket budget_bucket NOT NULL,
    percent INT NOT NULL
        CHECK (percent BETWEEN 0 AND 100),

    PRIMARY KEY (budget_id, bucket)
);

CREATE TABLE IF NOT EXISTS transaction_rule (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES auth.users(id),
    name TEXT NOT NULL,
    amount_cents BIGINT NOT NULL
        CHECK (amount_cents > 0),
    type transaction_type NOT NULL,
    category transaction_category NOT NULL,
    frequency recurrence_frequency NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE,

    UNIQUE (id, user_id),

    CHECK (
        end_date IS NULL OR end_date >= start_date
    )
);

CREATE TABLE IF NOT EXISTS transaction (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES auth.users(id),
    rule_id UUID,
    name TEXT NOT NULL,
    amount_cents BIGINT NOT NULL
        CHECK (amount_cents > 0),
    type transaction_type NOT NULL,
    category transaction_category NOT NULL ,
    source transaction_source NOT NULL,
    occurred_at TIMESTAMPTZ NOT NULL,

    FOREIGN KEY (rule_id, user_id)
        REFERENCES transaction_rule(id, user_id)
);
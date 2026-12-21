INSERT INTO transaction (
    id,
    user_id,
    rule_id,
    name,
    amount_cents,
    type,
    category,
    source,
    occurred_at
)
SELECT
    gen_random_uuid(),
    '64c91ab7-ba6d-4321-84d3-6f39c828e064'::uuid,
    NULL,
    name,
    amount_cents,
    type::transaction_type,
    category::transaction_category,
    source::transaction_source,
    occurred_at::timestamptz
FROM (
    VALUES
        ('Monthly Salary', 550000, 'income', 'income', 'manual', '2026-12-01 09:00:00-08'),
        ('Rent', 220000, 'expense', 'housing', 'manual', '2026-12-01 10:00:00-08'),
        ('Costco', 12543, 'expense', 'grocery', 'apple_pay', '2026-12-02 14:30:00-08'),
        ('Starbucks', 675, 'expense', 'cafe', 'apple_pay', '2026-12-03 08:15:00-08'),
        ('Compass Card', 4500, 'expense', 'transportation', 'manual', '2026-12-04 12:00:00-08'),
        ('Netflix', 1699, 'expense', 'entertainment', 'bank_notification', '2026-12-05 00:00:00-08'),
        ('BC Hydro', 6500, 'expense', 'utilities', 'bank_notification', '2026-12-06 10:00:00-08'),
        ('Uniqlo', 8999, 'expense', 'shopping', 'apple_pay', '2026-12-07 15:00:00-08'),
        ('Sushi Dinner', 3200, 'expense', 'dining', 'apple_pay', '2026-12-08 19:30:00-08'),
        ('Camera Accessories', 7500, 'expense', 'hobby', 'manual', '2026-12-09 16:00:00-08'),
        ('TFSA Contribution', 50000, 'transfer', 'investment', 'manual', '2026-12-10 09:00:00-08'),
        ('Prescription', 4500, 'expense', 'health', 'apple_pay', '2026-12-11 13:00:00-08'),
        ('Christmas Gift', 6000, 'expense', 'gift', 'manual', '2026-12-12 17:00:00-08'),
        ('T&T Supermarket', 5842, 'expense', 'grocery', 'apple_pay', '2026-12-13 14:00:00-08'),
        ('Matcha Latte', 725, 'expense', 'cafe', 'apple_pay', '2026-12-14 11:00:00-08'),
        ('Freelance Payment', 35000, 'income', 'income', 'bank_notification', '2026-12-15 09:00:00-08')
) AS data(name, amount_cents, type, category, source, occurred_at);
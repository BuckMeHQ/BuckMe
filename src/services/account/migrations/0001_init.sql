CREATE TABLE IF NOT EXISTS accounts (
    id          VARCHAR(26) COLLATE "C" PRIMARY KEY,
    customer_id VARCHAR(26) COLLATE "C" NOT NULL,
    kind        TEXT          NOT NULL CHECK (kind IN ('checking', 'savings')),
    balance     NUMERIC(19, 2) NOT NULL DEFAULT 0 CHECK (balance >= 0)
);

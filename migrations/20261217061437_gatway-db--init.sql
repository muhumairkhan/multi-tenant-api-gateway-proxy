-- Add migration script here
CREATE TABLE IF NOT EXISTS tenants (
    id SERIAL PRIMARY KEY,
    name text NOT NULL UNIQUE,
    api_key text NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS routes (
    id SERIAL PRIMARY KEY,
    path_prefix TEXT NOT NULL UNIQUE,
    upstream_url TEXT NOT NULL 
);

INSERT INTO tenants(name, api_key) 
VALUES('Fintech Group', 'gw_live_pro_tenant_key_12345'),
('Globex Pro Inc', 'gw_live_pro_tenant_key_67890');

INSERT INTO routes(path_prefix, upstream_url)
VALUES('/api/users', 'http://localhost:8081'),
('/api/orders', 'http://localhost:8082');
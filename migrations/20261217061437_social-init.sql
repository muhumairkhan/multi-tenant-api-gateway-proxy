-- Add migration script here
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    name text NOT NULL,
    email text NOT NULL UNIQUE 
);
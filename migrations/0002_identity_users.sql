-- 0002_identity_users
-- BC-03 Identity (EP-001): usuários, roles, status e hash de senha.
-- Ownership do schema `users` pertence ao módulo identity (DEC-001).
-- E-mail é persistido normalizado (trim + lowercase) e protegido por índice único.

CREATE TABLE users (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('Admin', 'Member')),
    status TEXT NOT NULL CHECK (status IN ('Active', 'Inactive')),
    created_at TIMESTAMPTZ NOT NULL
);

CREATE UNIQUE INDEX ux_users_email_lower ON users (lower(email));

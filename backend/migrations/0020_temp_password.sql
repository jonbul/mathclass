-- Cycle 47: when a password is a temporary one set by an administrator, the moment it stops
-- working (additive only). NULL = a normal password, which never expires.
ALTER TABLE users ADD COLUMN IF NOT EXISTS temp_password_expires_at TIMESTAMPTZ;

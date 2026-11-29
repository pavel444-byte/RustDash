CREATE TABLE IF NOT EXISTS registration_sessions (
    token TEXT PRIMARY KEY, ip TEXT NOT NULL, expires INTEGER NOT NULL
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS registration_sessions_ip ON registration_sessions(ip, expires);
CREATE INDEX IF NOT EXISTS registration_sessions_expiry ON registration_sessions(expires);
CREATE TABLE IF NOT EXISTS rust_follows (
    account INTEGER NOT NULL REFERENCES accounts(accountID) ON DELETE CASCADE,
    target INTEGER NOT NULL REFERENCES accounts(accountID) ON DELETE CASCADE,
    PRIMARY KEY(account, target)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS rust_mutes (
    account INTEGER NOT NULL REFERENCES accounts(accountID) ON DELETE CASCADE,
    target INTEGER NOT NULL REFERENCES accounts(accountID) ON DELETE CASCADE,
    PRIMARY KEY(account, target)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS rust_privacy (
    account INTEGER PRIMARY KEY REFERENCES accounts(accountID) ON DELETE CASCADE,
    threads INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS rust_content_reports (
    reporter INTEGER NOT NULL, kind INTEGER NOT NULL, item INTEGER NOT NULL,
    reason INTEGER NOT NULL, created INTEGER NOT NULL,
    PRIMARY KEY(reporter, kind, item)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS rust_ignored_requests (
    request INTEGER PRIMARY KEY REFERENCES friendreqs(ID) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS rust_votes (
    account INTEGER NOT NULL, kind INTEGER NOT NULL, item INTEGER NOT NULL, vote INTEGER NOT NULL,
    PRIMARY KEY(account, kind, item)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS rust_level_options (
    level INTEGER PRIMARY KEY REFERENCES levels(levelID) ON DELETE CASCADE,
    flags INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS rust_public_levels_version ON levels(gameVersion)
    WHERE isDeleted=0 AND unlisted=0 AND unlisted2=0;
CREATE INDEX IF NOT EXISTS rust_public_levels_recent ON levels(uploadDate DESC, levelID DESC)
    WHERE isDeleted=0 AND unlisted=0 AND unlisted2=0;

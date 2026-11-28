<?php

function gdpsDatabase(): PDO
{
    static $connection;
    if ($connection !== null) {
        return $connection;
    }

    $options = [
        PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
        PDO::ATTR_STRINGIFY_FETCHES => true,
    ];
    $driver = getenv('GDPS_DB_DRIVER') ?: 'sqlite';
    if ($driver === 'mysql') {
        $host = getenv('GDPS_DB_HOST') ?: '127.0.0.1';
        $port = (int) (getenv('GDPS_DB_PORT') ?: 3306);
        $database = getenv('GDPS_DB_NAME') ?: 'geometrydash';
        $connection = new PDO(
            "mysql:host=$host;port=$port;dbname=$database;charset=utf8mb4",
            getenv('GDPS_DB_USER') ?: 'geometrydash',
            getenv('GDPS_DB_PASSWORD') ?: '',
            $options + [PDO::ATTR_PERSISTENT => true]
        );
        return $connection;
    }

    if ($driver !== 'sqlite') {
        throw new RuntimeException('GDPS_DB_DRIVER must be sqlite or mysql');
    }
    $file = (getenv('GDPS_DATA_DIR') ?: __DIR__ . '/../../data') . '/gdps.sqlite';
    $sqlite = new GdpsSqliteConnection(
        'sqlite:' . $file,
        null,
        null,
        $options + [PDO::ATTR_PERSISTENT => true, PDO::ATTR_TIMEOUT => 5]
    );
    if ((int) $sqlite->query('PRAGMA cache_size')->fetchColumn() !== -1024) {
        $sqlite->exec('PRAGMA synchronous = NORMAL;
                       PRAGMA cache_size = -1024;
                       PRAGMA journal_size_limit = 4194304');
    }
    $sqlite->sqliteCreateFunction('INET6_ATON', static fn(string $ip) => inet_pton($ip) ?: null, 1, PDO::SQLITE_DETERMINISTIC);
    $sqlite->sqliteCreateFunction('REGEXP', static fn(string $pattern, ?string $value) =>
        preg_match('~' . $pattern . '~D', $value ?? ''), 2, PDO::SQLITE_DETERMINISTIC);
    $sqlite->sqliteCreateFunction('FLOOR', 'floor', 1, PDO::SQLITE_DETERMINISTIC);
    $connection = $sqlite;

    return $connection;
}

function gdpsUsesSqlite(): bool
{
    return (getenv('GDPS_DB_DRIVER') ?: 'sqlite') === 'sqlite';
}

final class GdpsSqliteConnection extends PDO
{
    private bool $writeOpen = false;

    public function beginWrite(): void
    {
        $this->exec('BEGIN IMMEDIATE');
        $this->writeOpen = true;
        // PDO 8.3 does not track transactions started with raw SQL.
        register_shutdown_function(function (): void {
            if ($this->writeOpen) $this->exec('ROLLBACK');
        });
    }

    public function commitWrite(): void
    {
        $this->exec('COMMIT');
        $this->writeOpen = false;
    }
}

/** Group a read and its dependent writes under a reserved SQLite write lock. */
function gdpsBeginWrite(PDO $db): void
{
    if ($db instanceof GdpsSqliteConnection) {
        $db->beginWrite();
    } else {
        $db->beginTransaction();
    }
}

function gdpsCommitWrite(PDO $db): void
{
    if ($db instanceof GdpsSqliteConnection) {
        $db->commitWrite();
    } else {
        $db->commit();
    }
}

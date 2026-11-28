<?php

if (getenv('GDPS_DB_DRIVER') === 'mysql') {
    exit;
}

require '/srv/gdps/incl/lib/database.php';
$db = gdpsDatabase();
$db->exec('PRAGMA journal_mode = WAL');
$db->exec('BEGIN IMMEDIATE');
$version = (int) $db->query('PRAGMA user_version')->fetchColumn();
if ($version === 0) {
    $db->exec(file_get_contents('/srv/gdps/sqlite.sql'));
} elseif ($version !== 1) {
    throw new RuntimeException("Unsupported SQLite schema version $version");
}
$db->exec('COMMIT');

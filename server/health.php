<?php

require_once __DIR__ . '/incl/lib/database.php';

gdpsDatabase()->query('SELECT accountID FROM accounts LIMIT 1');
header('Content-Type: text/plain; charset=utf-8');
echo "ok\n";

<?php

require_once __DIR__ . '/database.php';

if (!headers_sent()) {
    header('Content-Type: text/html; charset=utf-8');
}
$db = gdpsDatabase();

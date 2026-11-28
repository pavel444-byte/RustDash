<?php

$url = getenv('GDPS_PUBLIC_URL');
if ($url) {
    echo rtrim($url, '/');
    exit;
}

$secure = (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off') || $_SERVER['SERVER_PORT'] == 443;
$base = str_starts_with($_SERVER['REQUEST_URI'], '/database/') ? '/database' : '';
echo ($secure ? 'https://' : 'http://') . $_SERVER['HTTP_HOST'] . $base;

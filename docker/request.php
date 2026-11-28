<?php

$script = $_SERVER['SCRIPT_NAME'] ?? '';
if (preg_match('~^/tools/(?:cron/|cleanup/|(?:levelReupload|linkAcc|levelToGD)\.php$|bot/songAddBot\.php$)~', $script)) {
    $password = getenv('GDPS_OPERATOR_PASSWORD');
    if (!$password || !hash_equals($password, $_SERVER['PHP_AUTH_PW'] ?? '')) {
        http_response_code(401);
        header('WWW-Authenticate: Basic realm="GDPS operator"');
        exit;
    }
}

if (str_starts_with($script, '/tools/bot/discord')) {
    $token = getenv('GDPS_DISCORD_SECRET');
    if (getenv('GDPS_DISCORD_ENABLED') !== '1' || !$token) {
        http_response_code(404);
        exit;
    }
    if (!is_string($_GET['secret'] ?? null) || !hash_equals($token, $_GET['secret'])) {
        http_response_code(403);
        exit;
    }
}

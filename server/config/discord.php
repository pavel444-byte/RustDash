<?php

$discordEnabled = getenv('GDPS_DISCORD_ENABLED') === '1';
$secret = getenv('GDPS_DISCORD_SECRET') ?: '';
$bottoken = getenv('GDPS_DISCORD_BOT_TOKEN') ?: '';

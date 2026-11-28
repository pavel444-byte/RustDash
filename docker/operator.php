<?php

require '/srv/gdps/incl/lib/database.php';

$db = gdpsDatabase();
$command = $argv[1] ?? '';
if ($command === 'admin' && count($argv) === 3) {
    $account = $db->prepare('SELECT accountID FROM accounts WHERE userName = :name');
    $account->execute([':name' => $argv[2]]);
    $id = $account->fetchColumn();
    if ($id === false) {
        fwrite(STDERR, "Register the account first.\n");
        exit(1);
    }
    $db->prepare('UPDATE accounts SET isAdmin = 1 WHERE accountID = :id')->execute([':id' => $id]);
    echo "Granted server administrator access to {$argv[2]}.\n";
    exit;
}

if ($command === 'schedule' && count($argv) === 5) {
    $type = ['daily' => 0, 'weekly' => 1, 'event' => 2][$argv[2]] ?? null;
    $id = filter_var($argv[3], FILTER_VALIDATE_INT, ['options' => ['min_range' => 1]]);
    $timestamp = strtotime($argv[4]);
    if ($type !== null && $id !== false && $timestamp !== false) {
        $level = $db->prepare('SELECT levelID FROM levels WHERE levelID = :id');
        $level->execute([':id' => $id]);
        if ($level->fetchColumn() === false) {
            fwrite(STDERR, "Level $id does not exist.\n");
            exit(1);
        }
        $db->prepare('INSERT INTO dailyfeatures(levelID, timestamp, type) VALUES (:id, :time, :type)')
           ->execute([':id' => $id, ':time' => $timestamp, ':type' => $type]);
        echo "Scheduled {$argv[2]} level $id for " . gmdate('c', $timestamp) . ".\n";
        exit;
    }
}

fwrite(STDERR, "Usage: php /opt/gdps/operator.php admin USERNAME\n"
    . "       php /opt/gdps/operator.php schedule daily|weekly|event LEVEL_ID 'YYYY-MM-DD HH:MM UTC'\n");
exit(2);

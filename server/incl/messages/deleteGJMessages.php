<?php
//TODO: unify the queries
//TODO: does real geometry dash only delete messages for one person? if so, implement this
chdir(dirname(__FILE__));
include "../lib/connection.php";
require_once "../lib/GJPCheck.php";
require_once "../lib/exploitPatch.php";
if(isset($_POST['messageID'])){$messageID = ExploitPatch::remove($_POST["messageID"]);}
$accountID = GJPCheck::getAccountIDOrDie();
if(isset($_POST['messages'])){
    $ids = preg_split('/,+/', ExploitPatch::numbercolon($_POST["messages"]), -1, PREG_SPLIT_NO_EMPTY);
    if (!$ids) exit("1");
    $messages = implode(',', array_map('intval', $ids));
    foreach (['accID', 'toAccountID'] as $owner) {
        $where = "messageID IN ($messages) AND $owner = :accountID";
        $sql = gdpsUsesSqlite()
            ? "DELETE FROM messages WHERE messageID IN (SELECT messageID FROM messages WHERE $where ORDER BY messageID LIMIT 10)"
            : "DELETE FROM messages WHERE $where LIMIT 10";
        $db->prepare($sql)->execute([':accountID' => $accountID]);
    }
	echo "1";
} else {
	$query = $db->prepare("DELETE FROM messages WHERE messageID=:messageID AND accID=:accountID");
	$query->execute([':messageID' => $messageID, ':accountID' => $accountID]);
	$query = $db->prepare("DELETE FROM messages WHERE messageID=:messageID AND toAccountID=:accountID");
	$query->execute([':messageID' => $messageID, ':accountID' => $accountID]);
	echo "1";
}
?>

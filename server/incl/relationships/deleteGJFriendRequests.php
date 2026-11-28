<?php
chdir(dirname(__FILE__));
include "../lib/connection.php";
require_once "../lib/GJPCheck.php";
require_once "../lib/exploitPatch.php";
if(empty($_POST["targetAccountID"])){
	exit("-1");
}
$accountID = GJPCheck::getAccountIDOrDie();
$targetAccountID = ExploitPatch::remove($_POST["targetAccountID"]);
//REMOVING THE REQUEST
$filter = ($_POST['isSender'] ?? 0) == 1
    ? 'accountID = :accountID AND toAccountID = :targetAccountID'
    : 'toAccountID = :accountID AND accountID = :targetAccountID';
$sql = gdpsUsesSqlite()
    ? "DELETE FROM friendreqs WHERE ID = (SELECT ID FROM friendreqs WHERE $filter ORDER BY ID LIMIT 1)"
    : "DELETE FROM friendreqs WHERE $filter LIMIT 1";
$query = $db->prepare($sql);
$query->execute([':accountID' => $accountID, ':targetAccountID' => $targetAccountID]);
echo "1";
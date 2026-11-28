<?php
chdir(dirname(__FILE__));
include "../lib/connection.php";
require "../lib/GJPCheck.php";
require_once "../lib/exploitPatch.php";
if(empty($_POST["requestID"])){
	exit("-1");
}
$accountID = GJPCheck::getAccountIDOrDie();
$requestID = ExploitPatch::remove($_POST["requestID"]);

gdpsBeginWrite($db);
$sql = "SELECT accountID, toAccountID FROM friendreqs WHERE ID = :requestID";
$query = $db->prepare($sql . (gdpsUsesSqlite() ? '' : ' FOR UPDATE'));
$query->execute([':requestID' => $requestID]);
$request = $query->fetch();
if (!$request) exit("-1");
$reqAccountID = $request["accountID"];
$toAccountID = $request["toAccountID"];
if($toAccountID != $accountID OR $reqAccountID == $accountID){
	exit("-1");
}
$query = $db->prepare("INSERT INTO friendships (person1, person2, isNew1, isNew2)
VALUES (:accountID, :targetAccountID, 1, 1)");

$query->execute([':accountID' => $reqAccountID, ':targetAccountID' => $toAccountID]);
//REMOVING THE REQUEST
$query = $db->prepare("DELETE from friendreqs WHERE ID=:requestID");
$query->execute([':requestID' => $requestID]);
gdpsCommitWrite($db);
echo "1";
?>
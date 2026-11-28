<?php
include "../incl/lib/connection.php";
require "../incl/lib/generatePass.php";
require_once "../incl/lib/exploitPatch.php";
require_once "../incl/lib/mainLib.php";
$gs = new mainLib();
//here im getting all the data
$ip = $gs->getIP();
$udid = ExploitPatch::remove($_POST["udid"]);
$userName = ExploitPatch::remove($_POST["userName"]);
//registering
$query = $db->prepare("SELECT accountID, userName FROM accounts WHERE userName = :userName");
$query->execute([':userName' => $userName]);
$account = $query->fetch();
if (!$account) exit("-1");

$id = $account['accountID'];
$userName = $account['userName'];
$pass = 0;
if (!empty($_POST['password'])) $pass = GeneratePass::isValid($id, $_POST['password']);
elseif (!empty($_POST['gjp2'])) $pass = GeneratePass::isGJP2Valid($id, $_POST['gjp2']);
if ($pass == 1) {
    $userID = $gs->getUserID($id, $userName);
    //logging
	$query6 = $db->prepare("INSERT INTO actions (type, value, timestamp, value2) VALUES 
												('2',:username,:time,:ip)");
	$query6->execute([':username' => $userName, ':time' => time(), ':ip' => $ip]);
	//result
	echo $id.",".$userID;
	if(!is_numeric($udid)){
		$query2 = $db->prepare("SELECT userID FROM users WHERE extID = :udid");
		$query2->execute([':udid' => $udid]);
		$usrid2 = $query2->fetchColumn();
		$query2 = $db->prepare("UPDATE levels SET userID = :userID, extID = :extID WHERE userID = :usrid2");
		$query2->execute([':userID' => $userID, ':extID' => $id, ':usrid2' => $usrid2]);	
	}
}elseif ($pass == -1){ //failure
	echo -12;
}else{
	echo -1;
}
?>
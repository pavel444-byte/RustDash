<?php
chdir(dirname(__FILE__));
if(function_exists("set_time_limit")) set_time_limit(0);
ini_set("memory_limit","128M");
ini_set("post_max_size","50M");
ini_set("upload_max_filesize","50M");
include "../config/security.php";
include "../incl/lib/connection.php";
require "../incl/lib/generatePass.php";
require_once "../incl/lib/exploitPatch.php";
/*include_once "../incl/lib/defuse-crypto.phar";
use Defuse\Crypto\KeyProtectedByPassword;
use Defuse\Crypto\Crypto;
use Defuse\Crypto\Key;*/
//here im getting all the data
$userName = ExploitPatch::remove($_POST["userName"] ?? "");
$password = !empty($_POST["password"]) ? $_POST["password"] : "";
$saveData = ExploitPatch::remove($_POST["saveData"]);

if(empty($_POST["accountID"])) {
	$query = $db->prepare("SELECT accountID FROM accounts WHERE userName = :userName");
	$query->execute([':userName' => $userName]);
	$accountID = $query->fetchColumn();
} else {
	$accountID = ExploitPatch::remove($_POST["accountID"]);
}

if(!is_numeric($accountID)){
	exit("-1");
}

$pass = 0;
if(!empty($_POST["password"])) $pass = GeneratePass::isValid($accountID, $_POST["password"]);
elseif(!empty($_POST["gjp2"])) $pass = GeneratePass::isGJP2Valid($accountID, $_POST["gjp2"]);
if ($pass !== 1) exit("-1");

$parts = explode(';', $saveData, 2);
if (count($parts) !== 2) exit("-1");
$compressed = base64_decode(strtr($parts[0], '-_', '+/'), true);
if ($compressed === false) exit("-1");
$gameSave = @gzdecode($compressed, 32 * 1024 * 1024);
if ($gameSave === false) exit("-1");

preg_match('~</s><k>14</k><s>([0-9]+)</s>~', $gameSave, $orbs);
$stats = explode('<k>GS_value</k>', $gameSave, 2)[1] ?? '';
preg_match('~</s><k>4</k><s>([0-9]+)</s>~', $stats, $levels);

if ($password !== '') {
    $sanitized = str_replace("<k>GJA_002</k><s>$password</s>", "<k>GJA_002</k><s>password</s>", $gameSave);
    if ($gameSave !== $sanitized) {
        $parts[0] = strtr(base64_encode(gzencode($sanitized)), '+/', '-_');
    }
}
unset($gameSave, $sanitized, $compressed);

require_once '../incl/lib/storage.php';
gdpsWriteFile("../data/accounts/$accountID", implode(';', $parts));
if (is_file("../data/accounts/keys/$accountID")) unlink("../data/accounts/keys/$accountID");
$query = $db->prepare("UPDATE users SET orbs = COALESCE(:orbs, orbs), completedLvls = COALESCE(:levels, completedLvls)
                       WHERE extID = :accountID");
$query->execute([':orbs' => $orbs[1] ?? null, ':levels' => $levels[1] ?? null, ':accountID' => $accountID]);
echo "1";

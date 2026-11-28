<?php
chdir(dirname(__FILE__));
if(file_exists("../logs/fixfrndlog.txt")){
	$cptime = file_get_contents("../logs/fixfrndlog.txt");
	$newtime = time() - 30;
	if($cptime > $newtime){
		$remaintime = time() - $cptime;
		$remaintime = 30 - $remaintime;
		$remainmins = floor($remaintime / 60);
		$remainsecs = $remainmins * 60;
		$remainsecs = $remaintime - $remainsecs;
		exit("Please wait $remainmins minutes and $remainsecs seconds before running ". basename($_SERVER['SCRIPT_NAME'])." again");
	}
}
file_put_contents("../logs/fixfrndlog.txt",time());
if(function_exists("set_time_limit")) set_time_limit(0);
include "../../incl/lib/connection.php";
echo "Calculating the amount of friends everyone has";
$db->exec("UPDATE accounts SET friendsCount = (SELECT COUNT(*) FROM friendships WHERE person1 = accounts.accountID) + (SELECT COUNT(*) FROM friendships WHERE person2 = accounts.accountID)");
echo "<hr>";
?>

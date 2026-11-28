<?php
chdir(dirname(__FILE__));
if(function_exists("set_time_limit")) set_time_limit(0);
include "../../incl/lib/connection.php";
//var_dump($result);
//getting accounts
echo "Calculating levelsCount for songs";
$db->exec("UPDATE songs SET levelsCount = (SELECT COUNT(*) FROM levels WHERE levels.songID = songs.ID)");
echo "<hr>";
?>

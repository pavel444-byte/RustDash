<?php
$date = date("d-m");
if($date == "01-04"){
	exit();
}
chdir(dirname(__FILE__));
echo "Setting user names to account names<br>";
ob_flush();
flush();
if(function_exists("set_time_limit")) set_time_limit(0);
include "../../incl/lib/connection.php";
$db->exec("UPDATE users
    SET userName = (SELECT CASE WHEN LENGTH(userName) > 69 THEN 'Invalid Username' ELSE userName END
                    FROM accounts WHERE accounts.accountID = users.extID)
    WHERE extID REGEXP '^-?[0-9]+$' AND EXISTS (SELECT 1 FROM accounts WHERE accounts.accountID = users.extID)");
echo "Done<hr>";
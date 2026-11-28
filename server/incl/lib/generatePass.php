<?php
require_once dirname(__FILE__)."/mainLib.php";

class GeneratePass
{
	public static function GJP2fromPassword($pass) {
		return sha1($pass . "mI29fmAnxgTs");
	}

	public static function GJP2hash($pass) {
		return password_hash(self::GJP2fromPassword($pass), PASSWORD_DEFAULT);
	}

	public static function assignGJP2($accid, $pass) {
		include dirname(__FILE__)."/connection.php";

		$query = $db->prepare("UPDATE accounts SET gjp2 = :gjp2 WHERE accountID = :id");
		$query->execute(["gjp2" => self::GJP2hash($pass), ":id" => $accid]);
	}

	public static function attemptsFromIP() {
		include dirname(__FILE__)."/connection.php";
		$gs = new mainLib();
		$ip = $gs->getIP();
		$newtime = time() - (60*60);
		$query6 = $db->prepare("SELECT count(*) FROM actions WHERE type = '6' AND timestamp > :time AND value2 = :ip");
		$query6->execute([':time' => $newtime, ':ip' => $ip]);
		return $query6->fetchColumn();
	}

	public static function tooManyAttemptsFromIP() {
		return self::attemptsFromIP() > 7;
	}

	public static function logInvalidAttemptFromIP($accid) {
		include dirname(__FILE__)."/connection.php";
		$gs = new mainLib();
		$ip = $gs->getIP();
		$query6 = $db->prepare("INSERT INTO actions (type, value, timestamp, value2) VALUES 
													('6',:accid,:time,:ip)");
		$query6->execute([':accid' => $accid, ':time' => time(), ':ip' => $ip]);
	}

	public static function assignModIPs($accountID, $ip) {
		//this system is most likely going to be removed altogether soon
		include dirname(__FILE__)."/connection.php";
		$gs = new mainLib();
		$modipCategory = $gs->getMaxValuePermission($accountID, "modipCategory");
		if($modipCategory > 0){ //modIPs
			$query4 = $db->prepare("SELECT count(*) FROM modips WHERE accountID = :id");
			$query4->execute([':id' => $accountID]);
			if ($query4->fetchColumn() > 0) {
				$query6 = $db->prepare("UPDATE modips SET IP=:hostname, modipCategory=:modipCategory WHERE accountID=:id");
			}else{
				$query6 = $db->prepare("INSERT INTO modips (IP, accountID, isMod, modipCategory) VALUES (:hostname,:id,'1',:modipCategory)");
			}
			$query6->execute([':hostname' => $ip, ':id' => $accountID, ':modipCategory' => $modipCategory]);
		}
	}

    private static function validateCredential($accountID, $credential, string $column)
    {
        $db = gdpsDatabase();
        $query = $db->prepare("SELECT password, gjp2, isActive FROM accounts WHERE accountID = :id");
        $query->execute([':id' => $accountID]);
        $account = $query->fetch();
        if (!$account) return 0;
        if (!$account[$column]) return -2;

        $ip = (new mainLib())->getIP();
        $cache = function_exists('apcu_enabled') && apcu_enabled() && getenv('GDPS_AUTH_CACHE') !== '0';
        $key = $cache ? 'auth:' . hash('sha256', serialize([$accountID, $column, $account[$column], $ip, $credential])) : '';
        if ($cache && apcu_exists($key)) {
            return $account['isActive'] ? 1 : -2;
        }
        if (self::tooManyAttemptsFromIP()) return -1;
        if (!is_string($credential) || !password_verify($credential, $account[$column])) {
            self::logInvalidAttemptFromIP($accountID);
            return 0;
        }
        if ($column === 'password' && !$account['gjp2']) {
            self::assignGJP2($accountID, $credential);
        }
        self::assignModIPs($accountID, $ip);
        if ($cache) apcu_store($key, true, 300);
        return $account['isActive'] ? 1 : -2;
    }

    private static function idByName($userName)
    {
        $query = gdpsDatabase()->prepare("SELECT accountID FROM accounts WHERE userName = :name");
        $query->execute([':name' => $userName]);
        return $query->fetchColumn();
    }

    public static function isGJP2Valid($accountID, $gjp2) {
        return self::validateCredential($accountID, $gjp2, 'gjp2');
    }

    public static function isGJP2ValidUsrname($userName, $gjp2) {
        $accountID = self::idByName($userName);
        return $accountID === false ? 0 : self::isGJP2Valid($accountID, $gjp2);
    }

    public static function isValid($accountID, $pass) {
        return self::validateCredential($accountID, $pass, 'password');
    }

    public static function isValidUsrname($userName, $pass) {
        $accountID = self::idByName($userName);
        return $accountID === false ? 0 : self::isValid($accountID, $pass);
    }
}

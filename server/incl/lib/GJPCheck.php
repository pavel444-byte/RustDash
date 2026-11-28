<?php
require_once dirname(__FILE__)."/XORCipher.php";
require_once dirname(__FILE__)."/generatePass.php";
include_once dirname(__FILE__)."/mainLib.php";

class GJPCheck {
	public static function check($gjp, $accountID) {
        $decoded = base64_decode(strtr($gjp, '-_', '+/'), true);
        if ($decoded === false) return 0;
        return GeneratePass::isValid($accountID, XORCipher::cipher($decoded, 37526));
	}

	public static function validateGJPOrDie($gjp, $accountID){
		if(self::check($gjp, $accountID) != 1)
			exit("-1");
	}

	public static function validateGJP2OrDie($gjp2, $accountID){
		if(GeneratePass::isGJP2Valid($accountID, $gjp2) != 1)
			exit("-1");
	}

	/**
	 * Gets accountID and from the POST parameters and validates if the provided GJP matches
	 *
	 * @return     The account id
	 */
	public static function getAccountIDOrDie(){
		require_once "../lib/exploitPatch.php";
		
		if(empty($_POST['accountID'])) exit("-1");

		// accountID is always numeric; restrict it to digits so a value like
		// "5 OR 1=1" cannot both pass the (integer-cast) auth check and be
		// returned for interpolation into non-prepared queries (SQL injection).
		$accountID = ExploitPatch::number($_POST["accountID"]);

		if(!empty($_POST['gjp'])) self::validateGJPOrDie($_POST['gjp'], $accountID);
		elseif(!empty($_POST['gjp2'])) self::validateGJP2OrDie($_POST['gjp2'], $accountID);
		else exit("-1");

		return $accountID;
	}
}
?>

#!/usr/bin/env python3
"""Exercise the game protocol on a fresh RustDash installation."""

import argparse
import base64
import gzip
import hashlib
import re
import secrets
import subprocess
import time
from urllib.error import HTTPError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("url", nargs="?", default="http://127.0.0.1:8080")
parser.add_argument("--modern", action="store_true", help="test 2.2091 protocol additions")
parser.add_argument("--restart", action="store_true", help="restart the current Compose project and verify saved data")
args = parser.parse_args()
root = args.url.rstrip("/")
database = root + "/database/"


def call(path, **params):
    request = Request(database + path, urlencode({"gameVersion": 22, "page": 0, **params}).encode())
    try:
        with urlopen(request, timeout=10) as response:
            return response.read().decode().strip()
    except HTTPError as error:
        raise AssertionError(f"{path} returned HTTP {error.code}") from error


def expect(path, expected, **params):
    value = call(path, **params)
    assert value == expected, (path, expected, value)
    return value


def has(path, expected, **params):
    value = call(path, **params)
    assert expected in value, (path, expected, value)
    return value


def inaccessible(path, expected):
    try:
        urlopen(root + path, timeout=5)
    except HTTPError as error:
        assert error.code == expected, (path, error.code)
    else:
        raise AssertionError(f"{path} was reachable")


def record(value):
    parts = value.split("#", 1)[0].split("|", 1)[0].split(":")
    return dict(zip(parts[::2], parts[1::2], strict=True))


def register():
    name = "Smoke" + secrets.token_hex(4)
    password = secrets.token_hex(16)
    gjp2 = hashlib.sha1((password + "mI29fmAnxgTs").encode()).hexdigest()
    params = dict(userName=name, password=password, email=f"{name}@example.test")
    if args.modern:
        params.update(binaryVersion=51, secret="Wmfv3899gc9")
        expect("accounts/registerGJAccount.php", "-1", **params)
        params["rsession"] = call("accounts/openedRegister.php", secret=params["secret"], binaryVersion=51)
        assert re.fullmatch("[0-9a-f]{32}", params["rsession"]), params["rsession"]
    expect("accounts/registerGJAccount.php", "1", **params)
    if args.modern:
        expect("accounts/registerGJAccount.php", "-1", **{**params, "userName": name + "2", "email": f"{name}2@example.test"})
    ids = call("accounts/loginGJAccount.php", userName=name, gjp2=gjp2, udid="SmokeDevice")
    assert re.fullmatch(r"[0-9]+,[0-9]+", ids), ids
    account_id, user_id = ids.split(",")
    return name, user_id, {"accountID": account_id, "gjp2": gjp2}


with urlopen(root + "/healthz", timeout=5) as response:
    assert response.read() == b"ok\n"
inaccessible("/data/gdps.sqlite", 404)
inaccessible("/database/config/connection.php", 404)
inaccessible("/tools/cron/cron.php", 401)
expect("getAccountURL.php", database.rstrip("/"))

name, user, auth = register()
other_name, _, other = register()
has("getGJUserInfo20.php", f"1:{name}:2:{user}:", targetAccountID=auth["accountID"])
expect("updateGJUserScore22.php", user, **auth, userName=name, secret="Wmfd2893gb7",
       stars=12, demons=1, icon=1, color1=0, color2=3, dinfo="1,2")
expect("updateGJUserScore22.php", "-1", **{**auth, "gjp2": "wrong"}, userName=name,
       secret="Wmfd2893gb7", stars=12, demons=1, icon=1, color1=0, color2=3)
has("getGJScores20.php", name, udid="SmokeDevice", type="top")
has("getGJScores20.php", name, **auth, type="relative", count=50)
has("getGJUsers20.php", name, str=name)

payload = base64.urlsafe_b64encode(gzip.compress(b"kS38,1;1,1,2,15,3,15;")).decode()
level_name = "Smoke " + name[-8:]
level = call("uploadGJLevel21.php", **auth, userName=name, levelName=level_name,
             levelID=0, levelDesc="", levelVersion=1, audioTrack=0, levelLength=0,
             levelString=payload, secret="Wmfd2893gb7")
assert level.isdecimal() and int(level) > 0, level
has("getGJLevels21.php", f"1:{level}:2:{level_name}:", type=0, str=level_name)
has("getGJLevels21.php", f"1:{level}:2:{level_name}:", type=4)
has("downloadGJLevel22.php", f":4:{payload}:", levelID=level, inc=1)
expect("likeGJItem211.php", "1", **auth, type=1, itemID=level, like=1)
expect("uploadGJComment21.php", "1", **auth, userName=name,
       levelID=level, comment="U21va2U=", percent=42)
has("getGJComments21.php", "U21va2U=", levelID=level, count=10)
report = call("reportGJLevel.php", levelID=level)
assert report.isdecimal() and int(report) > 0, report

list_id = call("uploadGJLevelList.php", **auth, secret="Wmfd2893gb7", listID=0,
               listName="Smoke List", listDesc="", listLevels=level, difficulty=2,
               listVersion=1, original=0, unlisted=0)
assert list_id.isdecimal() and int(list_id) > 0, list_id
has("getGJLevelLists.php", f"1:{list_id}:2:Smoke List:", type=0, str=list_id)
expect("deleteGJLevelList.php", "1", **auth, listID=list_id)

expect("uploadFriendRequest20.php", "1", **auth, toAccountID=other["accountID"], comment="")
requests = has("getGJFriendRequests20.php", name, **other, getSent=0)
request_id = record(requests)["32"]
expect("acceptGJFriendRequest20.php", "1", **other, requestID=request_id)
expect("acceptGJFriendRequest20.php", "-1", **other, requestID=request_id)
has("getGJUserList20.php", other_name, **auth, type=0)
expect("uploadGJMessage20.php", "1", **auth, toAccountID=other["accountID"],
       binaryVersion=45, secret="Wmfd2893gb7", subject="U21va2U=", body="Qm9keQ==")
messages = has("getGJMessages20.php", "U21va2U=", **other)
message_id = record(messages)["1"]
has("downloadGJMessage20.php", "Qm9keQ==", **other, messageID=message_id)
expect("deleteGJMessages20.php", "1", **other, messages=message_id)
expect("getGJMessages20.php", "-2", **other)

save = base64.urlsafe_b64encode(gzip.compress(b"<d><s>0</s><k>14</k><s>10</s></d>")).decode()
expect("accounts/backupGJAccountNew.php", "1", **auth, userName=name, saveData=save + ";" + save)
expect("accounts/syncGJAccountNew.php", f"{save};{save};21;30;a;a", **auth)
has("getGJRewards.php", "SaKuJ", **auth, chk="SaKuJ", udid="SmokeDevice", rewardType=0)
has("getGJChallenges.php", "SaKuJ", **auth, chk="SaKuJ", udid="SmokeDevice")
expect("getGJDailyLevel.php", "-1", type=0)
print("Accounts, scores, levels, likes, comments, lists, friends, messages, saves, rewards and quests passed.")

if args.modern:
    with urlopen(database + "tools/account/registerAccount.php", timeout=5) as response:
        assert b"<form" in response.read()
    version = dict(binaryVersion=51)
    updated = record(call("downloadGJLevel22.php", levelID=level, **version))
    assert updated["62"].isdecimal() and updated["63"].isdecimal(), updated
    assert updated["4"] == payload
    assert record(call("getGJLevelScores211.php", **auth, **version, levelID=level, percent=75, type=1))["3"] == "75"
    assert record(call("getGJLevelScoresPlat.php", **auth, **version, levelID=level, time=12345, points=42, mode=1, type=1))["3"] == "42"
    expect("followGJUser.php", "1", **auth, **version, targetAccountID=other["accountID"])
    expect("getGJFollowing.php", other["accountID"], **auth, **version)
    expect("unfollowGJUser.php", "1", **auth, **version, targetAccountID=other["accountID"])
    expect("getGJFollowing.php", "0", **auth, **version)
    expect("getGJNotifications.php", "#0:0:10", **auth, **version)
    expect("reportGJContent.php", "1", **auth, **version, type=1, targetID=level, reasons="0")
    status = call("getGJContentStatus.php", **version)
    assert re.fullmatch(r"(?:[0-9]+,){4}[0-9]+", status), status
    print("2.2091 registration sessions, timestamps, level leaderboards, follows, reports, and content status passed.")

if args.restart:
    subprocess.run(["docker", "compose", "restart", "gdps"], check=True)
    for delay in range(15):
        try:
            with urlopen(root + "/healthz", timeout=2) as response:
                if response.read() == b"ok\n":
                    break
        except OSError:
            time.sleep(1)
    else:
        raise AssertionError("Server did not restart")
    has("downloadGJLevel22.php", f":4:{payload}:", levelID=level)
    expect("accounts/syncGJAccountNew.php", f"{save};{save};21;30;a;a", **auth)
    print("Level and cloud save survived the Compose restart.")

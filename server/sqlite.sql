-- SQLite schema corresponding to Cvolton/GMDprivateServer database.sql.

PRAGMA user_version = 1;

CREATE TABLE `acccomments` (
    `userID` INTEGER NOT NULL,
    `userName` TEXT NOT NULL,
    `comment` TEXT NOT NULL,
    `secret` TEXT NOT NULL DEFAULT 'unused',
    `commentID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `timestamp` INTEGER NOT NULL,
    `likes` INTEGER NOT NULL DEFAULT '0',
    `isSpam` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `accounts` (
    `userName` TEXT COLLATE NOCASE NOT NULL,
    `password` TEXT NOT NULL,
    `gjp2` TEXT DEFAULT NULL,
    `email` TEXT NOT NULL,
    `accountID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `isAdmin` INTEGER NOT NULL DEFAULT '0',
    `mS` INTEGER NOT NULL DEFAULT '0',
    `frS` INTEGER NOT NULL DEFAULT '0',
    `cS` INTEGER NOT NULL DEFAULT '0',
    `youtubeurl` TEXT NOT NULL DEFAULT '',
    `twitter` TEXT NOT NULL DEFAULT '',
    `twitch` TEXT NOT NULL DEFAULT '',
    `discord` TEXT NOT NULL DEFAULT '',
    `instagram` TEXT NOT NULL DEFAULT '',
    `tiktok` TEXT NOT NULL DEFAULT '',
    `custom` TEXT NOT NULL DEFAULT '',
    `salt` TEXT NOT NULL DEFAULT '',
    `registerDate` INTEGER NOT NULL DEFAULT '0',
    `friendsCount` INTEGER NOT NULL DEFAULT '0',
    `discordID` INTEGER NOT NULL DEFAULT '0',
    `discordLinkReq` INTEGER NOT NULL DEFAULT '0',
    `isActive` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `actions` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `type` INTEGER NOT NULL DEFAULT '0',
    `value` TEXT NOT NULL DEFAULT '0',
    `timestamp` INTEGER NOT NULL DEFAULT '0',
    `value2` TEXT NOT NULL DEFAULT '0',
    `value3` INTEGER NOT NULL DEFAULT '0',
    `value4` INTEGER NOT NULL DEFAULT '0',
    `value5` INTEGER NOT NULL DEFAULT '0',
    `value6` INTEGER NOT NULL DEFAULT '0',
    `account` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `actions_downloads` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `levelID` INTEGER NOT NULL,
    `ip` BLOB NOT NULL,
    `uploadDate` TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE `actions_likes` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `itemID` INTEGER NOT NULL,
    `type` INTEGER NOT NULL,
    `isLike` INTEGER NOT NULL,
    `ip` BLOB NOT NULL,
    `uploadDate` TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE `bannedips` (
    `IP` TEXT NOT NULL DEFAULT '127.0.0.1',
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT
);

CREATE TABLE `blocks` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `person1` INTEGER NOT NULL,
    `person2` INTEGER NOT NULL
);

CREATE TABLE `comments` (
    `userID` INTEGER NOT NULL,
    `userName` TEXT NOT NULL,
    `comment` TEXT NOT NULL,
    `secret` TEXT NOT NULL DEFAULT 'none',
    `levelID` INTEGER NOT NULL,
    `commentID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `timestamp` INTEGER NOT NULL,
    `likes` INTEGER NOT NULL DEFAULT '0',
    `percent` INTEGER NOT NULL DEFAULT '0',
    `isSpam` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `cpshares` (
    `shareID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `levelID` INTEGER NOT NULL,
    `userID` INTEGER NOT NULL
);

CREATE TABLE `dailyfeatures` (
    `feaID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `levelID` INTEGER NOT NULL,
    `timestamp` INTEGER NOT NULL,
    `type` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `friendreqs` (
    `accountID` INTEGER NOT NULL,
    `toAccountID` INTEGER NOT NULL,
    `comment` TEXT NOT NULL,
    `uploadDate` INTEGER NOT NULL,
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `isNew` INTEGER NOT NULL DEFAULT '1'
);

CREATE TABLE `friendships` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `person1` INTEGER NOT NULL,
    `person2` INTEGER NOT NULL,
    `isNew1` INTEGER NOT NULL,
    `isNew2` INTEGER NOT NULL
);

CREATE TABLE `gauntlets` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `level1` INTEGER NOT NULL,
    `level2` INTEGER NOT NULL,
    `level3` INTEGER NOT NULL,
    `level4` INTEGER NOT NULL,
    `level5` INTEGER NOT NULL
);

CREATE TABLE `levels` (
    `gameVersion` INTEGER NOT NULL,
    `binaryVersion` INTEGER NOT NULL DEFAULT '0',
    `userName` TEXT NOT NULL,
    `levelID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `levelName` TEXT COLLATE NOCASE NOT NULL,
    `levelDesc` TEXT NOT NULL,
    `levelVersion` INTEGER NOT NULL,
    `levelLength` INTEGER NOT NULL DEFAULT '0',
    `audioTrack` INTEGER NOT NULL,
    `auto` INTEGER NOT NULL,
    `password` INTEGER NOT NULL,
    `original` INTEGER NOT NULL,
    `twoPlayer` INTEGER NOT NULL DEFAULT '0',
    `songID` INTEGER NOT NULL DEFAULT '0',
    `songIDs` TEXT DEFAULT '',
    `sfxIDs` TEXT DEFAULT '',
    `objects` INTEGER NOT NULL DEFAULT '0',
    `coins` INTEGER NOT NULL DEFAULT '0',
    `requestedStars` INTEGER NOT NULL DEFAULT '0',
    `extraString` TEXT NOT NULL,
    `levelString` TEXT,
    `levelInfo` TEXT NOT NULL,
    `secret` TEXT NOT NULL,
    `starDifficulty` INTEGER NOT NULL DEFAULT '0',
    `downloads` INTEGER NOT NULL DEFAULT '300',
    `likes` INTEGER NOT NULL DEFAULT '100',
    `starDemon` INTEGER NOT NULL DEFAULT '0',
    `starAuto` INTEGER NOT NULL DEFAULT '0',
    `starStars` INTEGER NOT NULL DEFAULT '0',
    `uploadDate` INTEGER NOT NULL,
    `updateDate` INTEGER NOT NULL,
    `rateDate` INTEGER NOT NULL DEFAULT '0',
    `starCoins` INTEGER NOT NULL DEFAULT '0',
    `starFeatured` INTEGER NOT NULL DEFAULT '0',
    `starHall` INTEGER NOT NULL DEFAULT '0',
    `starEpic` INTEGER NOT NULL DEFAULT '0',
    `starDemonDiff` INTEGER NOT NULL DEFAULT '0',
    `userID` INTEGER NOT NULL,
    `extID` TEXT NOT NULL,
    `unlisted` INTEGER NOT NULL,
    `originalReup` INTEGER NOT NULL DEFAULT '0',
    `hostname` TEXT NOT NULL,
    `isCPShared` INTEGER NOT NULL DEFAULT '0',
    `isDeleted` INTEGER NOT NULL DEFAULT '0',
    `isLDM` INTEGER NOT NULL DEFAULT '0',
    `unlisted2` INTEGER NOT NULL DEFAULT '0',
    `wt` INTEGER NOT NULL DEFAULT '0',
    `wt2` INTEGER NOT NULL DEFAULT '0',
    `ts` INTEGER NOT NULL DEFAULT '0',
    `settingsString` TEXT NOT NULL
);

CREATE TABLE `levelscores` (
    `scoreID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `accountID` INTEGER NOT NULL,
    `levelID` INTEGER NOT NULL,
    `percent` INTEGER NOT NULL,
    `uploadDate` INTEGER NOT NULL,
    `attempts` INTEGER NOT NULL DEFAULT '0',
    `coins` INTEGER NOT NULL DEFAULT '0',
    `clicks` INTEGER NOT NULL DEFAULT '0',
    `time` INTEGER NOT NULL DEFAULT '0',
    `progresses` TEXT NOT NULL,
    `dailyID` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `links` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `accountID` INTEGER NOT NULL,
    `targetAccountID` INTEGER NOT NULL,
    `server` TEXT NOT NULL,
    `timestamp` INTEGER NOT NULL,
    `userID` INTEGER NOT NULL,
    `targetUserID` INTEGER NOT NULL
);

CREATE TABLE `lists` (
    `listID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `listName` TEXT NOT NULL,
    `listDesc` TEXT NOT NULL,
    `listVersion` INTEGER NOT NULL DEFAULT '1',
    `accountID` INTEGER NOT NULL,
    `downloads` INTEGER NOT NULL DEFAULT '0',
    `starDifficulty` INTEGER NOT NULL,
    `likes` INTEGER NOT NULL DEFAULT '0',
    `starFeatured` INTEGER NOT NULL DEFAULT '0',
    `starStars` INTEGER NOT NULL DEFAULT '0',
    `listlevels` TEXT NOT NULL,
    `countForReward` INTEGER NOT NULL DEFAULT '0',
    `uploadDate` INTEGER NOT NULL DEFAULT '0',
    `updateDate` INTEGER NOT NULL DEFAULT '0',
    `original` INTEGER NOT NULL DEFAULT '0',
    `unlisted` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `mappacks` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `name` TEXT NOT NULL,
    `levels` TEXT NOT NULL,
    `stars` INTEGER NOT NULL,
    `coins` INTEGER NOT NULL,
    `difficulty` INTEGER NOT NULL,
    `rgbcolors` TEXT NOT NULL,
    `colors2` TEXT NOT NULL DEFAULT 'none'
);

CREATE TABLE `messages` (
    `userID` INTEGER NOT NULL,
    `userName` TEXT NOT NULL,
    `body` TEXT NOT NULL,
    `subject` TEXT NOT NULL,
    `accID` INTEGER NOT NULL,
    `messageID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `toAccountID` INTEGER NOT NULL,
    `timestamp` INTEGER NOT NULL,
    `secret` TEXT NOT NULL DEFAULT 'unused',
    `isNew` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `modactions` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `type` INTEGER NOT NULL DEFAULT '0',
    `value` TEXT NOT NULL DEFAULT '0',
    `timestamp` INTEGER NOT NULL DEFAULT '0',
    `value2` TEXT NOT NULL DEFAULT '0',
    `value3` INTEGER NOT NULL DEFAULT '0',
    `value4` TEXT NOT NULL DEFAULT '0',
    `value5` INTEGER NOT NULL DEFAULT '0',
    `value6` INTEGER NOT NULL DEFAULT '0',
    `account` INTEGER NOT NULL DEFAULT '0',
    `value7` TEXT NOT NULL DEFAULT '0'
);

CREATE TABLE `modipperms` (
    `categoryID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `actionFreeCopy` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `modips` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `IP` TEXT NOT NULL,
    `isMod` INTEGER NOT NULL,
    `accountID` INTEGER NOT NULL,
    `modipCategory` INTEGER NOT NULL
);

CREATE TABLE `platscores` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `accountID` INTEGER NOT NULL DEFAULT '0',
    `levelID` INTEGER NOT NULL DEFAULT '0',
    `time` INTEGER NOT NULL DEFAULT '0',
    `points` INTEGER NOT NULL DEFAULT '0',
    `timestamp` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `quests` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `type` INTEGER NOT NULL,
    `amount` INTEGER NOT NULL,
    `reward` INTEGER NOT NULL,
    `name` TEXT NOT NULL
);

CREATE TABLE `reports` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `levelID` INTEGER NOT NULL,
    `hostname` TEXT NOT NULL
);

CREATE TABLE `roleassign` (
    `assignID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `roleID` INTEGER NOT NULL,
    `accountID` INTEGER NOT NULL
);

CREATE TABLE `roles` (
    `roleID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `priority` INTEGER NOT NULL DEFAULT '0',
    `roleName` TEXT NOT NULL,
    `commandRate` INTEGER NOT NULL DEFAULT '0',
    `commandFeature` INTEGER NOT NULL DEFAULT '0',
    `commandEpic` INTEGER NOT NULL DEFAULT '0',
    `commandUnepic` INTEGER NOT NULL DEFAULT '0',
    `commandVerifycoins` INTEGER NOT NULL DEFAULT '0',
    `commandDaily` INTEGER NOT NULL DEFAULT '0',
    `commandWeekly` INTEGER NOT NULL DEFAULT '0',
    `commandDelete` INTEGER NOT NULL DEFAULT '0',
    `commandSetacc` INTEGER NOT NULL DEFAULT '0',
    `commandRenameOwn` INTEGER NOT NULL DEFAULT '1',
    `commandRenameAll` INTEGER NOT NULL DEFAULT '0',
    `commandPassOwn` INTEGER NOT NULL DEFAULT '1',
    `commandPassAll` INTEGER NOT NULL DEFAULT '0',
    `commandDescriptionOwn` INTEGER NOT NULL DEFAULT '1',
    `commandDescriptionAll` INTEGER NOT NULL DEFAULT '0',
    `commandPublicOwn` INTEGER NOT NULL DEFAULT '1',
    `commandPublicAll` INTEGER NOT NULL DEFAULT '0',
    `commandUnlistOwn` INTEGER NOT NULL DEFAULT '1',
    `commandUnlistAll` INTEGER NOT NULL DEFAULT '0',
    `commandSharecpOwn` INTEGER NOT NULL DEFAULT '1',
    `commandSharecpAll` INTEGER NOT NULL DEFAULT '0',
    `commandSongOwn` INTEGER NOT NULL DEFAULT '1',
    `commandSongAll` INTEGER NOT NULL DEFAULT '0',
    `profilecommandDiscord` INTEGER NOT NULL DEFAULT '1',
    `actionRateDemon` INTEGER NOT NULL DEFAULT '0',
    `actionRateStars` INTEGER NOT NULL DEFAULT '0',
    `actionRateDifficulty` INTEGER NOT NULL DEFAULT '0',
    `actionRequestMod` INTEGER NOT NULL DEFAULT '0',
    `actionSuggestRating` INTEGER NOT NULL DEFAULT '0',
    `actionDeleteComment` INTEGER NOT NULL DEFAULT '0',
    `toolLeaderboardsban` INTEGER NOT NULL DEFAULT '0',
    `toolPackcreate` INTEGER NOT NULL DEFAULT '0',
    `toolQuestsCreate` INTEGER NOT NULL DEFAULT '0',
    `toolModactions` INTEGER NOT NULL DEFAULT '0',
    `toolSuggestlist` INTEGER NOT NULL DEFAULT '0',
    `dashboardModTools` INTEGER NOT NULL DEFAULT '0',
    `modipCategory` INTEGER NOT NULL DEFAULT '0',
    `isDefault` INTEGER NOT NULL DEFAULT '0',
    `commentColor` TEXT NOT NULL DEFAULT '000,000,000',
    `modBadgeLevel` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `songs` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `name` TEXT COLLATE NOCASE NOT NULL,
    `authorID` INTEGER NOT NULL,
    `authorName` TEXT COLLATE NOCASE NOT NULL,
    `size` TEXT NOT NULL,
    `download` TEXT NOT NULL,
    `hash` TEXT NOT NULL DEFAULT '',
    `isDisabled` INTEGER NOT NULL DEFAULT '0',
    `levelsCount` INTEGER NOT NULL DEFAULT '0',
    `reuploadTime` INTEGER NOT NULL DEFAULT '0'
);

CREATE TABLE `suggest` (
    `ID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `suggestBy` INTEGER NOT NULL DEFAULT '0',
    `suggestLevelId` INTEGER NOT NULL DEFAULT '0',
    `suggestDifficulty` INTEGER NOT NULL DEFAULT '0',
    `suggestStars` INTEGER NOT NULL DEFAULT '0',
    `suggestFeatured` INTEGER NOT NULL DEFAULT '0',
    `suggestAuto` INTEGER NOT NULL DEFAULT '0',
    `suggestDemon` INTEGER NOT NULL DEFAULT '0',
    `timestamp` INTEGER NOT NULL
);

CREATE TABLE `users` (
    `isRegistered` INTEGER NOT NULL,
    `userID` INTEGER PRIMARY KEY AUTOINCREMENT,
    `extID` TEXT NOT NULL,
    `userName` TEXT COLLATE NOCASE NOT NULL DEFAULT 'undefined',
    `stars` INTEGER NOT NULL DEFAULT '0',
    `demons` INTEGER NOT NULL DEFAULT '0',
    `icon` INTEGER NOT NULL DEFAULT '0',
    `color1` INTEGER NOT NULL DEFAULT '0',
    `color2` INTEGER NOT NULL DEFAULT '3',
    `color3` INTEGER NOT NULL DEFAULT '0',
    `iconType` INTEGER NOT NULL DEFAULT '0',
    `coins` INTEGER NOT NULL DEFAULT '0',
    `userCoins` INTEGER NOT NULL DEFAULT '0',
    `special` INTEGER NOT NULL DEFAULT '0',
    `gameVersion` INTEGER NOT NULL DEFAULT '0',
    `secret` TEXT NOT NULL DEFAULT 'none',
    `accIcon` INTEGER NOT NULL DEFAULT '0',
    `accShip` INTEGER NOT NULL DEFAULT '0',
    `accBall` INTEGER NOT NULL DEFAULT '0',
    `accBird` INTEGER NOT NULL DEFAULT '0',
    `accDart` INTEGER NOT NULL DEFAULT '0',
    `accRobot` INTEGER DEFAULT '0',
    `accGlow` INTEGER NOT NULL DEFAULT '0',
    `accSwing` INTEGER NOT NULL DEFAULT '0',
    `accJetpack` INTEGER NOT NULL DEFAULT '0',
    `dinfo` TEXT DEFAULT '',
    `sinfo` TEXT DEFAULT '',
    `pinfo` TEXT DEFAULT '',
    `creatorPoints` REAL NOT NULL DEFAULT '0',
    `IP` TEXT NOT NULL DEFAULT '127.0.0.1',
    `lastPlayed` INTEGER NOT NULL DEFAULT '0',
    `diamonds` INTEGER NOT NULL DEFAULT '0',
    `moons` INTEGER NOT NULL DEFAULT '0',
    `orbs` INTEGER NOT NULL DEFAULT '0',
    `completedLvls` INTEGER NOT NULL DEFAULT '0',
    `accSpider` INTEGER NOT NULL DEFAULT '0',
    `accExplosion` INTEGER NOT NULL DEFAULT '0',
    `chest1time` INTEGER NOT NULL DEFAULT '0',
    `chest2time` INTEGER NOT NULL DEFAULT '0',
    `chest1count` INTEGER NOT NULL DEFAULT '0',
    `chest2count` INTEGER NOT NULL DEFAULT '0',
    `isBanned` INTEGER NOT NULL DEFAULT '0',
    `isCreatorBanned` INTEGER NOT NULL DEFAULT '0'
);

CREATE UNIQUE INDEX accounts_name ON accounts(userName);
CREATE UNIQUE INDEX users_external_id ON users(extID);
CREATE INDEX users_stars ON users(isBanned, stars DESC);
CREATE INDEX users_creator_points ON users(creatorPoints DESC);
CREATE INDEX levels_creator_name ON levels(userID, levelName);
CREATE INDEX levels_public_version ON levels(gameVersion) WHERE unlisted = 0;
CREATE INDEX levels_recent ON levels(uploadDate DESC) WHERE unlisted = 0;
CREATE INDEX levels_popular ON levels(likes DESC) WHERE unlisted = 0;
CREATE INDEX levels_downloads ON levels(downloads DESC) WHERE unlisted = 0;
CREATE INDEX levels_rated ON levels(rateDate DESC, uploadDate DESC) WHERE starStars <> 0 AND unlisted = 0;
CREATE INDEX levels_song ON levels(songID);
CREATE INDEX comments_level_recent ON comments(levelID, timestamp DESC);
CREATE INDEX comments_user_recent ON comments(userID, timestamp DESC);
CREATE INDEX acccomments_user_recent ON acccomments(userID, timestamp DESC);
CREATE INDEX actions_lookup ON actions(type, value2, timestamp);
CREATE INDEX actions_downloads_level_ip ON actions_downloads(levelID, ip);
CREATE INDEX actions_likes_item_ip ON actions_likes(itemID, type, ip);
CREATE INDEX scores_lookup ON levelscores(levelID, accountID);
CREATE INDEX platscores_lookup ON platscores(levelID, accountID);
CREATE INDEX schedule_lookup ON dailyfeatures(type, timestamp DESC);
CREATE INDEX messages_received ON messages(toAccountID, timestamp DESC);
CREATE INDEX messages_sent ON messages(accID, timestamp DESC);
CREATE INDEX requests_received ON friendreqs(toAccountID, accountID);
CREATE INDEX requests_sent ON friendreqs(accountID, toAccountID);
CREATE INDEX friendships_first ON friendships(person1, person2);
CREATE INDEX friendships_second ON friendships(person2, person1);
CREATE INDEX blocks_lookup ON blocks(person1, person2);
CREATE INDEX roleassign_account ON roleassign(accountID);
CREATE INDEX cpshares_level ON cpshares(levelID);
CREATE INDEX suggestions_level ON suggest(suggestLevelId);
CREATE INDEX reports_level ON reports(levelID);

INSERT INTO quests(type, amount, reward, name) VALUES
    (1, 200, 5, 'Collect Orbs'),
    (2, 2, 5, 'Collect User Coins'),
    (3, 5, 5, 'Collect Stars');

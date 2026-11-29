use crate::{
    App, Call, accounts, content,
    wire::{self, FAIL, Fields, LEVEL_SALT, Result},
};
use rusqlite::{
    Connection, OptionalExtension, Row, TransactionBehavior, named_params, params,
    params_from_iter, types::Value,
};
use std::{collections::BTreeMap, io::Write};

const DEFAULT_EXTRA: &str = "29_29_29_40_29_29_29_40_29_29_29_40_29_29_29_40";
const LEVEL_FIELDS: &[(i64, &str)] = &[
    (1, "levelID"),
    (2, "levelName"),
    (3, "levelDesc"),
    (5, "levelVersion"),
    (6, "userID"),
    (9, "starDifficulty"),
    (10, "downloads"),
    (12, "audioTrack"),
    (13, "gameVersion"),
    (14, "likes"),
    (15, "levelLength"),
    (17, "starDemon"),
    (18, "starStars"),
    (19, "starFeatured"),
    (25, "starAuto"),
    (30, "original"),
    (31, "twoPlayer"),
    (35, "songID"),
    (37, "coins"),
    (38, "starCoins"),
    (39, "requestedStars"),
    (40, "isLDM"),
    (42, "starEpic"),
    (43, "starDemonDiff"),
    (45, "objects"),
    (46, "wt"),
    (47, "wt2"),
    (48, "settingsString"),
    (52, "songIDs"),
    (53, "sfxIDs"),
    (57, "ts"),
];
const LEVEL_COLUMNS: &str = "l.levelID,l.levelName,l.levelDesc,l.levelVersion,l.userID,l.starDifficulty,l.downloads,
    l.audioTrack,l.gameVersion,l.likes,l.levelLength,l.starDemon,l.starStars,l.starFeatured,l.starAuto,l.original,
    l.twoPlayer,l.songID,l.coins,l.starCoins,l.requestedStars,l.isLDM,l.starEpic,l.starDemonDiff,l.objects,l.wt,l.wt2,
    l.settingsString,l.songIDs,l.sfxIDs,l.ts,l.extID,l.userName,l.uploadDate,l.updateDate";

fn level_fields(row: &Row<'_>, modern: bool) -> rusqlite::Result<Fields> {
    let fields = Fields::new(":").field(8, 10).row(row, LEVEL_FIELDS)?;
    if modern {
        Ok(fields
            .field(54, 0)
            .row(row, &[(62, "uploadDate"), (63, "updateDate")])?)
    } else {
        Ok(fields)
    }
}

macro_rules! upload_params {
    ($f:ident, $account:ident, $call:ident, $id:ident; $name:ident,$game:ident,$description:ident,$raw:ident,$now:ident,$user:ident,$ext:ident,$visibility:ident,$friends:ident) => {
        named_params! {
            ":id": $id, ":name": $name, ":game": $game, ":binary": $f.number("binaryVersion"), ":username": $account.name,
            ":desc": $description, ":version": $f.number("levelVersion").max(1), ":length": $f.number("levelLength").clamp(0,5),
            ":track": $f.number("audioTrack"), ":auto": $f.flag("auto") as i64, ":pass": $f.number("password").max(0),
            ":original": $f.number("original"), ":two": $f.flag("twoPlayer") as i64, ":song": $f.number("songID"),
            ":objects": $f.number("objects").max(0), ":coins": $f.number("coins").clamp(0,3), ":stars": $f.number("requestedStars").clamp(0,10),
            ":extra": if $f.get("extraString").is_empty() { DEFAULT_EXTRA.into() } else { wire::safe($f.get("extraString"), 8192) },
            ":data": $raw, ":info": wire::safe($f.get("levelInfo"), 16384), ":secret": wire::safe($f.get("secret"), 128),
            ":time": $now, ":user": $user, ":ext": $ext, ":visibility": $visibility, ":ip": $call.peer.to_string(),
            ":ldm": $f.flag("ldm") as i64, ":wt": $f.number("wt"), ":wt2": $f.number("wt2"), ":friends": $friends,
            ":settings": wire::safe($f.get("settingsString"), 8192), ":songs": wire::safe($f.get("songIDs"), 8192),
            ":sfx": wire::safe($f.get("sfxIDs"), 8192), ":ts": $f.number("ts"),
        }
    };
}

pub fn upload(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let account = accounts::authenticate(app, db, call)?;
    let raw = f.get("levelString");
    if raw.is_empty() || raw.contains([':', '#', '|', '\0', '\r', '\n']) {
        return Err(FAIL);
    }
    let game = f.game_version();
    let name = wire::safe(f.get("levelName"), 255);
    if name.trim().is_empty() {
        return Err(FAIL);
    }
    let description = if game < 20 {
        wire::encode(f.get("levelDesc"))
    } else {
        wire::safe(f.get("levelDesc"), 8192)
    };
    let ext = account.id.to_string();
    let visibility = (f.flag("unlisted") || f.flag("unlisted1") || f.flag("unlisted2")) as i64;
    let friends_only = f.flag("unlisted2") as i64;
    let level_id = f.number("levelID");
    let now = wire::timestamp();
    let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let user = accounts::ensure_user(&transaction, &account)?;
    let banned = transaction.query_row(
        "SELECT isCreatorBanned FROM users WHERE userID=?1",
        [user],
        |r| r.get::<_, i64>(0),
    )?;
    if banned != 0 {
        return Err(FAIL);
    }
    let id = if level_id > 0 {
        transaction.query_row(
           "UPDATE levels SET levelName=:name, gameVersion=:game, binaryVersion=:binary, userName=:username, levelDesc=:desc,
              levelVersion=:version,levelLength=:length,audioTrack=:track,auto=:auto,password=:pass,original=:original,
              twoPlayer=:two,songID=:song,objects=:objects,coins=:coins,requestedStars=:stars,
              extraString=:extra,levelString=:data,levelInfo=:info,secret=:secret,updateDate=:time,unlisted=:visibility,
              hostname=:ip,isLDM=:ldm,wt=:wt,wt2=:wt2,unlisted2=:friends,settingsString=:settings,songIDs=:songs,sfxIDs=:sfx,ts=:ts
             WHERE levelID=:id AND extID=:ext AND userID=:user RETURNING levelID",
           upload_params!(f, account, call, level_id; name,game,description,raw,now,user,ext,visibility,friends_only), |r| r.get::<_, i64>(0),
        ).optional()?.ok_or(FAIL)?
    } else {
        transaction.query_row(
           "INSERT INTO levels (levelName,gameVersion,binaryVersion,userName,levelDesc,levelVersion,levelLength,audioTrack,auto,
              password,original,twoPlayer,songID,objects,coins,requestedStars,extraString,levelString,levelInfo,secret,
              uploadDate,userID,extID,updateDate,unlisted,hostname,isLDM,wt,wt2,unlisted2,settingsString,songIDs,sfxIDs,ts,downloads,likes)
            SELECT :name,:game,:binary,:username,:desc,:version,:length,:track,:auto,:pass,:original,:two,:song,:objects,:coins,:stars,
              :extra,:data,:info,:secret,:time,:user,:ext,:time,:visibility,:ip,:ldm,:wt,:wt2,:friends,:settings,:songs,:sfx,:ts,0,0
            WHERE :id<=0 RETURNING levelID",
           upload_params!(f, account, call, level_id; name,game,description,raw,now,user,ext,visibility,friends_only), |r| r.get::<_, i64>(0),
        )?
    };
    transaction.commit()?;
    Ok(id.to_string())
}

pub fn friends(db: &Connection, account: i64, target: i64) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM friendships WHERE (person1=?1 AND person2=?2)
        OR (person1=?2 AND person2=?1))",
        params![account, target],
        |r| r.get(0),
    )
}

pub fn search(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let kind = f.number("type");
    let search = f.get("str").trim();
    let mut query_args: Vec<Value> = vec![f.game_version().into()];
    let mut filters = vec![
        "l.isDeleted=0".to_string(),
        "l.gameVersion<=?1".into(),
        "l.unlisted=0 AND l.unlisted2=0".into(),
    ];
    let mut from = "FROM levels l".to_string();
    let mut order = "l.uploadDate DESC,l.levelID DESC";
    let mut timely = "0".to_string();
    let mut limit = 10;
    match kind {
        0 | 15 => {
            order = "l.likes DESC,l.levelID DESC";
            if let Ok(id) = search.parse::<i32>() {
                let viewer = accounts::authenticate(app, db, call).ok().map_or(0, |a| a.id);
                filters[2] = format!("(l.unlisted2=0 AND l.unlisted<2 OR l.extID='{viewer}' OR EXISTS(SELECT 1 FROM friendships
                   WHERE (person1={viewer} AND CAST(person2 AS TEXT)=l.extID) OR (person2={viewer} AND CAST(person1 AS TEXT)=l.extID)))");
                query_args.push(i64::from(id).into());
                filters.push(format!("l.levelID=?{}", query_args.len()));
            } else if !search.is_empty() {
                let escaped = search.chars().take(120).collect::<String>().replace('\\',"\\\\").replace('%',"\\%").replace('_',"\\_");
                query_args.push(format!("%{escaped}%").into());
                filters.push(format!("l.levelName LIKE ?{} ESCAPE '\\'", query_args.len()));
            }
        }
        1 => order = "l.downloads DESC,l.levelID DESC",
        2 => order = "l.likes DESC,l.levelID DESC",
        3 => {
            filters.push(format!("l.uploadDate>{}", wire::timestamp()-604800));
            order="l.likes DESC,l.levelID DESC";
        }
        5 => {
            let user = search.parse::<i32>().unwrap_or(0);
            filters.push(format!("l.userID={user}"));
            if f.flag("local") {
                let account = accounts::authenticate(app,db,call)?;
                filters[2] = format!("l.extID='{}'", account.id);
            }
        }
        6 | 17 => { filters.push("(l.starFeatured<>0 OR l.starEpic<>0)".into()); order="l.rateDate DESC,l.levelID DESC"; }
        7 => filters.push("l.objects>9999".into()),
        8 | 27 => {
            let admin = accounts::authenticate(app,db,call)?;
            if !accounts::permission(db,&admin,"actionSuggestRating")? { return Err(FAIL); }
            filters.push("EXISTS (SELECT 1 FROM suggest WHERE suggestLevelId=l.levelID)".into());
        }
        10 | 19 | 26 => {
            if kind == 26 { limit=100; }
            filters.push(format!("l.levelID IN ({})", wire::id_list(&wire::ids(search,100))));
        }
        11 => { filters.push("l.starStars<>0".into()); order="l.rateDate DESC,l.levelID DESC"; }
        12 => {
            if f.modern() {
                let account = accounts::authenticate(app,db,call)?;
                filters.push(format!("l.extID IN (SELECT CAST(target AS TEXT) FROM rust_follows WHERE account={})",account.id));
            } else {
                let followed=wire::ids(f.get("followed"),1000).into_iter().map(|id|format!("'{id}'")).collect::<Vec<_>>();
                filters.push(if followed.is_empty() {"0".into()} else {format!("l.extID IN ({})",followed.join(","))});
            }
        }
        13 => {
            let viewer = accounts::authenticate(app,db,call)?.id;
            filters.push(format!("EXISTS(SELECT 1 FROM friendships WHERE (person1={viewer} AND CAST(person2 AS TEXT)=l.extID)
                OR (person2={viewer} AND CAST(person1 AS TEXT)=l.extID))"));
        }
        16 => { filters.push("l.starEpic<>0".into()); order="l.rateDate DESC,l.levelID DESC"; }
        21..=23 | 32..=34 => {
            let feature_kind = if kind >=32 {kind-32} else {kind-21};
            let now = wire::timestamp();
            from.push_str(" INNER JOIN dailyfeatures d ON d.levelID=l.levelID");
            filters.push(format!("d.type={feature_kind} AND d.timestamp<={now}"));
            if kind >=32 {
                filters.push(format!("d.feaID<>(SELECT feaID FROM dailyfeatures WHERE type={feature_kind} AND timestamp<={now} ORDER BY timestamp DESC, feaID DESC LIMIT 1)"));
                timely = format!("(d.feaID+{})", feature_kind*100000);
            }
            order="d.timestamp DESC,d.feaID DESC";
        }
        24 => {
            if !accounts::authenticate(app,db,call)?.admin { return Err(FAIL); }
            filters.push("EXISTS (SELECT 1 FROM reports WHERE reports.levelID=l.levelID)".into());
        }
        25 => {
            let id=search.parse::<i32>().unwrap_or(0);
            let levels: String = db.query_row("SELECT listlevels FROM lists WHERE listID=?1", [id], |r|r.get(0)).optional()?.ok_or(FAIL)?;
            filters.push(format!("l.levelID IN ({})",wire::id_list(&wire::ids(&levels,100))));
        }
        31 => filters.push("EXISTS(SELECT 1 FROM rust_level_options opt WHERE opt.level=l.levelID AND (opt.flags & 1)=1)".into()),
        4 => {}
        _ => return Err(FAIL),
    }
    if f.flag("original") {
        filters.push("l.original=0".into());
    }
    if f.flag("coins") {
        filters.push("l.starCoins<>0 AND l.coins<>0".into());
    }
    if f.flag("twoPlayer") {
        filters.push("l.twoPlayer<>0".into());
    }
    if f.flag("star") {
        filters.push("l.starStars<>0".into());
    }
    if f.flag("noStar") {
        filters.push("l.starStars=0".into());
    }
    if f.flag("uncompleted") || f.flag("onlyCompleted") {
        let completed = wire::id_list(&wire::ids(
            f.get("completedLevels").trim_matches(['(', ')']),
            2000,
        ));
        let not = if f.flag("uncompleted") { "NOT " } else { "" };
        filters.push(format!("l.levelID {not}IN ({completed})"));
    }
    let lengths = f
        .get("len")
        .split(',')
        .filter_map(|s| s.parse::<u8>().ok())
        .filter(|n| *n <= 5)
        .map(i64::from)
        .collect::<Vec<_>>();
    if !lengths.is_empty() {
        filters.push(format!("l.levelLength IN ({})", wire::id_list(&lengths)));
    }
    let difficulty = f.get("diff");
    match difficulty {
        "-1" => filters.push("l.starDifficulty=0 AND l.starAuto=0 AND l.starDemon=0".into()),
        "-2" => {
            filters.push("l.starDemon<>0".into());
            if let Some(demon) = demon_difficulty(f.number("demonFilter")) {
                filters.push(format!("l.starDemonDiff={demon}"));
            }
        }
        "-3" => filters.push("l.starAuto<>0".into()),
        _ => {
            let normal = wire::ids(difficulty, 5)
                .into_iter()
                .filter(|n| *n <= 5)
                .map(|n| n * 10)
                .collect::<Vec<_>>();
            if !normal.is_empty() {
                filters.push(format!(
                    "l.starDifficulty IN ({}) AND l.starDemon=0 AND l.starAuto=0",
                    wire::id_list(&normal)
                ));
            }
        }
    }
    let mut awards = Vec::new();
    for (param, condition) in [
        ("featured", "l.starFeatured<>0"),
        ("epic", "l.starEpic=1"),
        ("legendary", "l.starEpic=2"),
        ("mythic", "l.starEpic=3"),
    ] {
        if f.flag(param) {
            awards.push(condition);
        }
    }
    if !awards.is_empty() {
        filters.push(format!("({})", awards.join(" OR ")));
    }
    if f.has("song") && (f.flag("song") || f.flag("customSong")) {
        let song = f.number("song");
        filters.push(if f.flag("customSong") {
            format!("l.songID={song}")
        } else {
            format!("l.audioTrack={} AND l.songID=0", song - 1)
        });
    }
    let gauntlet = f.number("gauntlet");
    if gauntlet > 0 {
        let g = db
            .query_row(
                "SELECT level1,level2,level3,level4,level5 FROM gauntlets WHERE ID=?1",
                [gauntlet],
                |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?]),
            )
            .optional()?
            .ok_or(FAIL)?;
        filters.push(format!("l.levelID IN ({})", wire::id_list(&g)));
        order = "l.starStars ASC,l.levelID ASC";
    }
    let offset = f.offset(limit);
    let where_clause = filters.join(" AND ");
    let count: i64 = db.query_row(
        &format!("SELECT count(*) {from} WHERE {where_clause}"),
        params_from_iter(query_args.iter()),
        |r| r.get(0),
    )?;
    let sql = format!(
        "SELECT {LEVEL_COLUMNS},{timely} AS timelyID {from} WHERE {where_clause} ORDER BY {order} LIMIT {limit} OFFSET {offset}"
    );
    let mut stmt = db.prepare_cached(&sql)?;
    let mut rows = stmt.query(params_from_iter(query_args.iter()))?;
    let mut results = Vec::new();
    let mut creators = BTreeMap::new();
    let mut songs = BTreeMap::new();
    let mut hash = String::new();
    while let Some(row) = rows.next()? {
        let mut record = level_fields(row, f.modern())?;
        if gauntlet > 0 {
            record = record.field(44, gauntlet);
        }
        let time_id = row.get::<_, i64>("timelyID")?;
        if time_id > 0 {
            record = record.field(65, time_id);
        }
        results.push(record.finish());
        let creator: i64 = row.get("userID")?;
        if let std::collections::btree_map::Entry::Vacant(entry) = creators.entry(creator) {
            entry.insert(format!(
                "{creator}:{}:{}",
                wire::safe(&wire::text(row, "userName")?, 69),
                wire::text(row, "extID")?.parse::<i32>().unwrap_or(0)
            ));
        }
        let song: i64 = row.get("songID")?;
        if song > 0
            && !songs.contains_key(&song)
            && let Some(result) = content::song_by_id(db, song)?
        {
            songs.insert(song, result);
        }
        hash.push_str(&hash_chunk(
            row.get("levelID")?,
            row.get("starStars")?,
            row.get("starCoins")?,
        ));
    }
    let level_text = results.join("|");
    let creator_text = creators.into_values().collect::<Vec<_>>().join("|");
    let song_text = songs.into_values().collect::<Vec<_>>().join("~:~");
    let hash = wire::sha1(format!("{hash}{LEVEL_SALT}"));
    if f.game_version() <= 18 {
        Ok(format!(
            "{level_text}#{creator_text}#{count}:{offset}:{limit}#{hash}"
        ))
    } else {
        Ok(format!(
            "{level_text}#{creator_text}#{song_text}#{count}:{offset}:{limit}#{hash}"
        ))
    }
}

pub fn hash_chunk(id: i64, stars: i64, coins: i64) -> String {
    let id = id.to_string();
    format!(
        "{}{last}{stars}{coins}",
        id.as_bytes()[0] as char,
        last = id.as_bytes()[id.len() - 1] as char
    )
}
fn hash_payload(data: &str) -> String {
    let bytes = data.as_bytes();
    let mut value = Vec::new();
    if bytes.len() < 41 {
        value.extend_from_slice(bytes);
    } else {
        let step = bytes.len() / 40;
        value.extend((0..40).map(|i| bytes[i * step]));
    }
    value.extend_from_slice(LEVEL_SALT.as_bytes());
    wire::sha1(value)
}

fn ip_bytes(ip: std::net::IpAddr) -> Vec<u8> {
    match ip {
        std::net::IpAddr::V4(ip) => ip.octets().to_vec(),
        std::net::IpAddr::V6(ip) => ip.octets().to_vec(),
    }
}

pub fn download(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let mut id = f.number("levelID");
    let mut feature = 0;
    if (-3..=-1).contains(&id) {
        let kind = -id - 1;
        let row = current_feature(db, kind)?.ok_or(FAIL)?;
        id = row.1;
        feature = feature_number(row.0, kind, f.modern());
    }
    if id <= 0 {
        return Err(FAIL);
    }
    let (
        mut fields,
        mut payload,
        owner,
        user_id,
        user_name,
        restriction,
        pass,
        verification,
        notes,
    ) = {
        let mut stmt=db.prepare_cached(&format!("SELECT {LEVEL_COLUMNS},l.levelString,l.unlisted,l.unlisted2,l.password,l.extraString,l.levelInfo
             FROM levels l WHERE l.levelID=?1 AND l.isDeleted=0"))?;
        let mut rows = stmt.query([id])?;
        let row = rows.next()?.ok_or(FAIL)?;
        let flags =
            i64::from(row.get::<_, i64>("unlisted")? > 1 || row.get::<_, i64>("unlisted2")? != 0);
        let fields = level_fields(row, f.modern())?
            .field(11, 1)
            .field(28, wire::date(row.get("uploadDate")?))
            .field(29, wire::date(row.get("updateDate")?))
            .row(row, &[(36, "extraString")])?;
        (
            fields,
            wire::text(row, "levelString")?,
            wire::text(row, "extID")?.parse::<i64>().unwrap_or(0),
            row.get::<_, i64>("userID")?,
            wire::text(row, "userName")?,
            flags,
            row.get::<_, i64>("password")?,
            format!(
                "{},{},{id},{},{}",
                wire::text(row, "starStars")?,
                wire::text(row, "starDemon")?,
                wire::text(row, "starCoins")?,
                wire::text(row, "starFeatured")?
            ),
            wire::text(row, "levelInfo")?,
        )
    };
    if restriction != 0 {
        let viewer = accounts::authenticate(app, db, call)?;
        if viewer.id != owner && !friends(db, viewer.id, owner)? {
            return Err(FAIL);
        }
    }
    if payload.is_empty() {
        payload = match std::fs::read_to_string(app.data.join("levels").join(id.to_string())) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(FAIL),
            Err(e) => return Err(e.into()),
        };
    }
    if f.game_version() > 18 && payload.starts_with("kS1") {
        let mut zipper = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        zipper.write_all(payload.as_bytes())?;
        payload = wire::encode(zipper.finish()?);
    }
    if f.flag("inc") {
        let ip = ip_bytes(call.peer);
        let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n: i64 = transaction.query_row(
            "SELECT count(*) FROM actions_downloads WHERE levelID=?1 AND CAST(ip AS BLOB)=?2",
            params![id, ip],
            |r| r.get(0),
        )?;
        if n < 2 {
            transaction.execute(
                "UPDATE levels SET downloads=downloads+1 WHERE levelID=?1",
                [id],
            )?;
            transaction.execute(
                "INSERT INTO actions_downloads(levelID,ip) VALUES(?1,?2)",
                params![id, ip],
            )?;
        }
        transaction.commit()?;
    }
    let password = if f.game_version() > 19 && pass != 0 {
        wire::encode(wire::xor(pass.to_string().as_bytes(), b"26364"))
    } else {
        pass.to_string()
    };
    fields = fields.field(4, &payload).field(27, password);
    if feature > 0 {
        fields = fields.field(41, feature);
    }
    if f.flag("extras") {
        fields = fields.field(26, notes);
    }
    let verification = format!("{user_id},{verification},{pass},{feature}");
    let output = format!(
        "{}#{}#{}",
        fields.finish(),
        hash_payload(&payload),
        wire::sha1(format!("{verification}{LEVEL_SALT}"))
    );
    if feature > 0 {
        Ok(format!(
            "{output}#{user_id}:{}:{owner}",
            wire::safe(&user_name, 69)
        ))
    } else if f.number("binaryVersion") == 30 {
        Ok(format!("{output}#{verification}"))
    } else {
        Ok(output)
    }
}

fn feature_number(id: i64, kind: i64, modern: bool) -> i64 {
    if kind == 0 {
        id
    } else {
        id + kind * 100000 + i64::from(!modern)
    }
}
fn current_feature(db: &Connection, kind: i64) -> Result<Option<(i64, i64)>> {
    Ok(db.query_row("SELECT d.feaID,d.levelID FROM dailyfeatures d JOIN levels l ON l.levelID=d.levelID
        WHERE d.type=?1 AND d.timestamp<=?2 AND l.isDeleted=0 ORDER BY d.timestamp DESC,d.feaID DESC LIMIT 1",
        params![kind,wire::timestamp()],|r|Ok((r.get(0)?,r.get(1)?))).optional()?)
}
pub fn timely(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let kind = if f.has("type") {
        f.number("type")
    } else {
        f.number("weekly")
    };
    let (id, _) = current_feature(db, kind)?.ok_or(FAIL)?;
    let now = wire::timestamp();
    let day = now / 86400;
    let days = if kind == 1 { 7 - (day + 3) % 7 } else { 1 };
    Ok(format!(
        "{}|{}",
        feature_number(id, kind, f.modern()),
        (day + days) * 86400 - now
    ))
}

pub fn delete(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let id = call.form.number("levelID");
    let n=db.execute("UPDATE levels SET isDeleted=1,unlisted=2,unlisted2=1 WHERE levelID=?1 AND extID=?2 AND starStars=0 AND isDeleted=0",
        params![id,account.id.to_string()])?;
    if n == 0 {
        return Err(FAIL);
    }
    Ok("1".into())
}
pub fn description(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let n=db.execute("UPDATE levels SET levelDesc=?1,updateDate=?2 WHERE levelID=?3 AND extID=?4 AND isDeleted=0",
        params![wire::safe(call.form.get("levelDesc"),8192),wire::timestamp(),call.form.number("levelID"),account.id.to_string()])?;
    if n == 0 {
        return Err(FAIL);
    }
    Ok("1".into())
}
pub fn report(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let id = call.form.number("levelID");
    let changed=db.execute("INSERT INTO reports(levelID,hostname) SELECT ?1,?2 WHERE EXISTS(SELECT 1 FROM levels WHERE levelID=?1 AND isDeleted=0)
        AND NOT EXISTS(SELECT 1 FROM reports WHERE levelID=?1 AND hostname=?2)",params![id,call.peer.to_string()])?;
    if changed == 0 {
        return Err(FAIL);
    }
    Ok(db.last_insert_rowid().to_string())
}
pub fn rate_stars(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    if !accounts::permission(db, &account, "actionRateStars")? {
        return Err(FAIL);
    }
    let stars = call.form.number("stars").clamp(0, 10);
    let (diff, auto, demon) = match stars {
        0 => (0, 0, 0),
        1 => (50, 1, 0),
        2 => (10, 0, 0),
        3 => (20, 0, 0),
        4 | 5 => (30, 0, 0),
        6 | 7 => (40, 0, 0),
        8 | 9 => (50, 0, 0),
        _ => (50, 0, 1),
    };
    let id = call.form.number("levelID");
    let txn = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let n=txn.execute("UPDATE levels SET starStars=?1,starDifficulty=?2,starAuto=?3,starDemon=?4,rateDate=?5 WHERE levelID=?6 AND isDeleted=0",
        params![stars,diff,auto,demon,wire::timestamp(),id])?;
    if n == 0 {
        return Err(FAIL);
    }
    txn.execute(
        "INSERT INTO modactions(type,value,value3,timestamp,account) VALUES(1,?1,?2,?3,?4)",
        params![stars.to_string(), id, wire::timestamp(), account.id],
    )?;
    txn.execute("UPDATE users SET creatorPoints=(SELECT COALESCE(SUM((starStars>0)+(starFeatured>0)+starEpic),0)
        FROM levels WHERE userID=users.userID AND isDeleted=0 AND isCPShared=0)
        WHERE userID=(SELECT userID FROM levels WHERE levelID=?1) AND NOT EXISTS(SELECT 1 FROM cpshares WHERE cpshares.userID=users.userID)",[id])?;
    txn.commit()?;
    Ok("1".into())
}
fn demon_difficulty(value: i64) -> Option<i64> {
    match value {
        1 => Some(3),
        2 => Some(4),
        3 => Some(0),
        4 => Some(5),
        5 => Some(6),
        _ => None,
    }
}
pub fn rate_demon(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    if !accounts::permission(db, &account, "actionRateDemon")? {
        return Err(FAIL);
    }
    let value = demon_difficulty(call.form.number("rating")).ok_or(FAIL)?;
    let id = call.form.number("levelID");
    let n = db.execute(
        "UPDATE levels SET starDemonDiff=?1 WHERE levelID=?2 AND starDemon=1 AND isDeleted=0",
        params![value, id],
    )?;
    if n == 0 {
        return Err(FAIL);
    }
    Ok(id.to_string())
}
pub fn suggest(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    if !accounts::permission(db, &account, "actionSuggestRating")? {
        return Err(FAIL);
    }
    let f = &call.form;
    db.execute("INSERT INTO suggest(suggestBy,suggestLevelId,suggestStars,suggestFeatured,timestamp) VALUES(?1,?2,?3,?4,?5)",
        params![account.id,f.number("levelID"),f.number("stars").clamp(0,10),f.flag("feature") as i64,wire::timestamp()])?;
    Ok("1".into())
}
pub fn access(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    if account.admin {
        Ok("2".into())
    } else if accounts::permission(db, &account, "actionRequestMod")? {
        Ok("1".into())
    } else {
        Err(FAIL)
    }
}

use crate::{
    App, Call, accounts, levels,
    wire::{self, FAIL, Fields, Result},
};
use rusqlite::{
    Connection, OptionalExtension, Row, TransactionBehavior, params, params_from_iter, types::Value,
};

const SCORE_FIELDS: &[(i64, &str)] = &[
    (1, "userName"),
    (2, "userID"),
    (3, "stars"),
    (4, "demons"),
    (9, "icon"),
    (10, "color1"),
    (11, "color2"),
    (13, "coins"),
    (14, "iconType"),
    (15, "special"),
    (17, "userCoins"),
    (46, "diamonds"),
    (51, "color3"),
    (52, "moons"),
];

pub fn blocked(db: &Connection, one: i64, two: i64) -> rusqlite::Result<bool> {
    db.query_row("SELECT EXISTS(SELECT 1 FROM blocks WHERE (person1=?1 AND person2=?2) OR (person1=?2 AND person2=?1))",
        params![one,two],|r|r.get(0))
}

pub fn settings(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let f = &call.form;
    let mut fields = Vec::new();
    let mut values = Vec::<Value>::new();
    for (param, column) in [("mS", "mS"), ("frS", "frS"), ("cS", "cS")] {
        if f.has(param) {
            values.push(f.number(param).clamp(0, 2).into());
            fields.push(format!("{column}=?{}", values.len()));
        }
    }
    for (param, column) in [
        ("yt", "youtubeurl"),
        ("twitter", "twitter"),
        ("twitch", "twitch"),
        ("discord", "discord"),
        ("instagram", "instagram"),
        ("tiktok", "tiktok"),
        ("custom", "custom"),
    ] {
        if f.has(param) {
            values.push(wire::safe(f.get(param), 255).into());
            fields.push(format!("{column}=?{}", values.len()));
        }
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !fields.is_empty() {
        values.push(account.id.into());
        tx.execute(
            &format!(
                "UPDATE accounts SET {} WHERE accountID=?{}",
                fields.join(","),
                values.len()
            ),
            params_from_iter(values),
        )?;
    }
    if f.has("tS") {
        tx.execute("INSERT INTO rust_privacy(account,threads) VALUES(?1,?2) ON CONFLICT(account) DO UPDATE SET threads=excluded.threads",
            params![account.id,f.number("tS").clamp(0,2)])?;
    }
    tx.commit()?;
    Ok("1".into())
}

pub fn update_score(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let f = &call.form;
    let now = wire::timestamp();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let user = accounts::ensure_user(&tx, &account)?;
    let old: [i64; 6] = tx.query_row(
        "SELECT stars,coins,demons,userCoins,diamonds,moons FROM users WHERE userID=?1",
        [user],
        |r| {
            Ok([
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ])
        },
    )?;
    let mut values: Vec<Value> = vec![
        f.game_version().into(),
        account.name.into(),
        now.into(),
        call.peer.to_string().into(),
    ];
    let mut fields = vec![
        "gameVersion=?1".to_owned(),
        "userName=?2".into(),
        "lastPlayed=?3".into(),
        "IP=?4".into(),
    ];
    for param in [
        "stars",
        "coins",
        "demons",
        "userCoins",
        "diamonds",
        "moons",
        "icon",
        "color1",
        "color2",
        "color3",
        "iconType",
        "special",
        "accIcon",
        "accShip",
        "accBall",
        "accBird",
        "accDart",
        "accRobot",
        "accGlow",
        "accSpider",
        "accExplosion",
        "accSwing",
        "accJetpack",
    ] {
        if f.has(param) {
            values.push(f.number(param).max(0).into());
            fields.push(format!("{param}=?{}", values.len()));
        }
    }
    if f.has("dinfo") {
        let ids = wire::id_list(&wire::ids(f.get("dinfo"), 10_000));
        let mut counts = [0i64; 12];
        let mut query=tx.prepare(&format!("SELECT (levelLength=5),starDemonDiff,count(*) FROM levels
            WHERE levelID IN ({ids}) AND starDemon<>0 AND isDeleted=0 GROUP BY (levelLength=5),starDemonDiff"))?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let offset = 5 * usize::from(row.get::<_, bool>(0)?);
            if let Some(idx) = [3i64, 4, 0, 5, 6]
                .iter()
                .position(|n| row.get::<_, i64>(1).ok().as_ref() == Some(n))
            {
                counts[offset + idx] = row.get(2)?;
            }
        }
        counts[10] = f.number("dinfow").max(0);
        counts[11] = f.number("dinfog").max(0);
        counts[0] += (f.number("demons") - counts.iter().sum::<i64>()).clamp(0, 3);
        values.push(
            counts
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(",")
                .into(),
        );
        fields.push(format!("dinfo=?{}", values.len()));
    }
    if f.has("sinfo") {
        let scores: Vec<i64> = f
            .get("sinfo")
            .split(',')
            .take(12)
            .filter_map(|n| n.parse::<u32>().ok())
            .map(i64::from)
            .collect();
        if scores.len() == 12 {
            for (column, list) in [
                (
                    "sinfo",
                    [&scores[..6], &[f.number("sinfod"), f.number("sinfog")]].concat(),
                ),
                ("pinfo", [&scores[6..], &[0]].concat()),
            ] {
                values.push(wire::id_list(&list).into());
                fields.push(format!("{column}=?{}", values.len()));
            }
        }
    }
    values.push(user.into());
    tx.execute(
        &format!(
            "UPDATE users SET {} WHERE userID=?{}",
            fields.join(","),
            values.len()
        ),
        params_from_iter(values),
    )?;
    let delta: Vec<i64> = ["stars", "coins", "demons", "userCoins", "diamonds", "moons"]
        .iter()
        .enumerate()
        .map(|(i, k)| {
            if f.has(k) {
                f.number(k).max(0) - old[i]
            } else {
                0
            }
        })
        .collect();
    if delta.iter().any(|n| *n != 0) {
        tx.execute(
            "INSERT INTO actions(type,value,timestamp,account,value2,value3,value4,value5,value6)
                    VALUES(9,?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                delta[0].to_string(),
                now,
                user,
                delta[1].to_string(),
                delta[2],
                delta[3],
                delta[4],
                delta[5]
            ],
        )?;
    }
    tx.commit()?;
    Ok(user.to_string())
}

fn score_row(row: &Row<'_>, position: i64) -> rusqlite::Result<String> {
    let ext = wire::text(row, "extID")?.parse::<i32>().unwrap_or(0);
    let cp = row.get::<_, f64>("creatorPoints")?.round() as i64;
    Ok(Fields::new(":")
        .row(row, SCORE_FIELDS)?
        .field(6, position)
        .field(7, ext)
        .field(8, cp)
        .field(16, ext)
        .finish())
}

pub fn search(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let search = call.form.get("str").chars().take(64).collect::<String>();
    if search.trim().is_empty() {
        return Err(FAIL);
    }
    let search_like = search
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let query = format!("%{search_like}%");
    let id = search.parse::<i32>().unwrap_or(0);
    let offset = call.form.offset(10);
    let count: i64 = db.query_row(
        "SELECT count(*) FROM users WHERE userID=?1 OR userName LIKE ?2 ESCAPE '\\'",
        params![id, query],
        |r| r.get(0),
    )?;
    if count == 0 {
        return Err(FAIL);
    }
    let mut stmt = db.prepare_cached(
        "SELECT * FROM users WHERE userID=?1 OR userName LIKE ?2 ESCAPE '\\'
        ORDER BY stars DESC,userID LIMIT 10 OFFSET ?3",
    )?;
    let rows = stmt
        .query_map(params![id, query, offset], |row| score_row(row, 0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if rows.is_empty() {
        return Err(FAIL);
    }
    Ok(format!("{}#{count}:{offset}:10", rows.join("|")))
}

pub fn profile(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let target = f.number("targetAccountID");
    let viewer = if f.number("accountID") > 0 {
        accounts::authenticate(app, db, call)?.id
    } else {
        0
    };
    if viewer != 0 && blocked(db, viewer, target)? {
        return Err(FAIL);
    }
    let mut stmt=db.prepare_cached("SELECT u.*,a.mS,a.frS,a.cS,a.youtubeurl,a.twitter,a.twitch,a.discord,a.instagram,a.tiktok,a.custom,
         coalesce(p.threads,0) AS threads,coalesce(a.registerDate,0) AS registered,a.isAdmin
        FROM users u JOIN accounts a ON CAST(a.accountID AS TEXT)=u.extID
        LEFT JOIN rust_privacy p ON p.account=a.accountID WHERE u.extID=?1")?;
    let mut rows = stmt.query([target.to_string()])?;
    let row = rows.next()?.ok_or(FAIL)?;
    let rank = if row.get::<_, i64>("isBanned")? != 0 {
        0
    } else {
        1 + db.query_row(
            "SELECT count(*) FROM users WHERE isBanned=0 AND stars>?1",
            [row.get::<_, i64>("stars")?],
            |r| r.get::<_, i64>(0),
        )?
    };
    let mut field = Fields::new(":")
        .row(
            row,
            &[
                (1, "userName"),
                (2, "userID"),
                (3, "stars"),
                (4, "demons"),
                (13, "coins"),
                (17, "userCoins"),
                (10, "color1"),
                (11, "color2"),
                (51, "color3"),
                (46, "diamonds"),
                (52, "moons"),
                (18, "mS"),
                (19, "frS"),
                (50, "cS"),
                (20, "youtubeurl"),
                (21, "accIcon"),
                (22, "accShip"),
                (23, "accBall"),
                (24, "accBird"),
                (25, "accDart"),
                (26, "accRobot"),
                (28, "accGlow"),
                (43, "accSpider"),
                (48, "accExplosion"),
                (53, "accSwing"),
                (54, "accJetpack"),
                (44, "twitter"),
                (45, "twitch"),
                (55, "dinfo"),
                (56, "sinfo"),
                (57, "pinfo"),
                (58, "discord"),
                (59, "instagram"),
                (60, "tiktok"),
                (61, "custom"),
            ],
        )?
        .field(8, row.get::<_, f64>("creatorPoints")?.round() as i64)
        .field(16, target)
        .field(29, 1)
        .field(30, rank);
    let badge = if row.get::<_, i64>("isAdmin")? != 0 {
        2
    } else {
        db.query_row("SELECT COALESCE(MAX(r.modBadgeLevel),0) FROM roles r LEFT JOIN roleassign a ON a.roleID=r.roleID AND a.accountID=?1
            WHERE r.isDefault=1 OR a.assignID IS NOT NULL",[target],|r|r.get(0))?
    };
    field = field.field(49, badge);
    let mut friend_state = 0;
    if viewer == target {
        let messages: i64 = db.query_row(
            "SELECT count(*) FROM messages WHERE toAccountID=?1 AND isNew=0",
            [viewer],
            |r| r.get(0),
        )?;
        let requests: i64 = db.query_row(
            "SELECT count(*) FROM friendreqs WHERE toAccountID=?1 AND isNew=1
            AND NOT EXISTS (SELECT 1 FROM rust_ignored_requests i WHERE i.request=friendreqs.ID)",
            [viewer],
            |r| r.get(0),
        )?;
        let new:i64=db.query_row("SELECT count(*) FROM friendships WHERE (person1=?1 AND isNew1=1) OR (person2=?1 AND isNew2=1)",[viewer],|r|r.get(0))?;
        field = field.field(38, messages).field(39, requests).field(40, new);
    } else if viewer > 0 {
        if levels::friends(db,viewer,target)? {friend_state=1;}
        else if let Some((id,comment,posted))=db.query_row("SELECT ID,comment,uploadDate FROM friendreqs WHERE accountID=?1 AND toAccountID=?2",
            params![target,viewer],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get(2)?))).optional()? {
            friend_state=3;
            field=field.field(32,id).field(35,comment).field(37,wire::date(posted));
        } else if db.query_row("SELECT EXISTS(SELECT 1 FROM friendreqs WHERE accountID=?1 AND toAccountID=?2)",params![viewer,target],|r|r.get::<_,bool>(0))? {
            friend_state=4;
        }
    }
    field = field.field(31, friend_state);
    if f.modern() {
        let follow: i64 = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM rust_follows WHERE account=?1 AND target=?2)",
            params![viewer, target],
            |r| r.get(0),
        )?;
        field = field
            .field(62, follow)
            .field(64, row.get::<_, i64>("threads")?)
            .field(70, row.get::<_, i64>("registered")?);
    }
    Ok(field.finish())
}

pub fn scores(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let kind = call.form.get("type");
    let mut from = "FROM users WHERE isBanned=0 AND stars>0".to_owned();
    let mut order = "stars DESC,userID";
    let mut offset = 0;
    let mut limit = 100;
    match kind {
        "top" | "" => {}
        "creators" => {
            from = "FROM users WHERE isCreatorBanned=0 AND creatorPoints>0".into();
            order = "creatorPoints DESC,userID";
        }
        "relative" => {
            let account = accounts::authenticate(app, db, call)?;
            let (star, user): (i64, i64) = db
                .query_row(
                    "SELECT stars,userID FROM users WHERE extID=?1",
                    [account.id.to_string()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
                .ok_or(FAIL)?;
            from = "FROM users WHERE isBanned=0".into();
            let current:i64=db.query_row("SELECT count(*) FROM users WHERE isBanned=0 AND (stars>?1 OR (stars=?1 AND userID<?2))",params![star,user],|r|r.get(0))?;
            limit = if call.form.has("count") {
                call.form.number("count").clamp(1, 100)
            } else {
                50
            };
            offset = (current - limit / 2).max(0);
        }
        "friends" => {
            let account = accounts::authenticate(app, db, call)?;
            let id = account.id;
            from=format!("FROM users WHERE (extID='{id}' OR EXISTS(SELECT 1 FROM friendships
                WHERE (person1={id} AND CAST(person2 AS TEXT)=users.extID) OR (person2={id} AND CAST(person1 AS TEXT)=users.extID))) AND isBanned=0");
        }
        _ => return Err(FAIL),
    }
    let mut stmt = db.prepare_cached(&format!(
        "SELECT * {from} ORDER BY {order} LIMIT ?1 OFFSET ?2"
    ))?;
    let mut pos = offset;
    let output = stmt
        .query_map(params![limit, offset], |r| {
            pos += 1;
            score_row(r, pos)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if output.is_empty() {
        Err(FAIL)
    } else {
        Ok(output.join("|"))
    }
}

use crate::{
    App, Call, accounts, levels,
    wire::{self, FAIL, Fields, LEVEL_SALT, Result},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

pub fn gauntlets(_: &App, db: &mut Connection, _: &Call) -> Result<String> {
    let mut stmt = db.prepare_cached(
        "SELECT ID,level1,level2,level3,level4,level5 FROM gauntlets WHERE level5<>0 ORDER BY ID",
    )?;
    let mut rows = stmt.query([])?;
    let mut values = Vec::new();
    let mut hash = String::new();
    while let Some(r) = rows.next()? {
        let id: i64 = r.get(0)?;
        let ids = format!(
            "{},{},{},{},{}",
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, i64>(3)?,
            r.get::<_, i64>(4)?,
            r.get::<_, i64>(5)?
        );
        hash.push_str(&format!("{id}{ids}"));
        values.push(format!("1:{id}:3:{ids}"));
    }
    Ok(format!(
        "{}#{}",
        values.join("|"),
        wire::sha1(format!("{hash}{LEVEL_SALT}"))
    ))
}
pub fn packs(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let offset = call.form.offset(10);
    let count: i64 = db.query_row("SELECT count(*) FROM mappacks", [], |r| r.get(0))?;
    let mut stmt = db.prepare_cached("SELECT * FROM mappacks ORDER BY ID LIMIT 10 OFFSET ?1")?;
    let mut rows = stmt.query([offset])?;
    let mut values = Vec::new();
    let mut hash = String::new();
    while let Some(row) = rows.next()? {
        let colors: String = row.get("colors2")?;
        let colors = if colors == "none" || colors.is_empty() {
            row.get("rgbcolors")?
        } else {
            colors
        };
        hash.push_str(&levels::hash_chunk(
            row.get("ID")?,
            row.get("stars")?,
            row.get("coins")?,
        ));
        values.push(
            Fields::new(":")
                .row(
                    row,
                    &[
                        (1, "ID"),
                        (2, "name"),
                        (3, "levels"),
                        (4, "stars"),
                        (5, "coins"),
                        (6, "difficulty"),
                        (7, "rgbcolors"),
                    ],
                )?
                .field(8, colors)
                .finish(),
        );
    }
    Ok(format!(
        "{}#{count}:{offset}:10#{}",
        values.join("|"),
        wire::sha1(format!("{hash}{LEVEL_SALT}"))
    ))
}

pub fn upload_list(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let f = &call.form;
    let name = wire::safe(f.get("listName"), 255);
    let name = if name.trim().is_empty() {
        "Unnamed list"
    } else {
        &name
    };
    let desc = wire::safe(f.get("listDesc"), 8192);
    let ids = wire::ids(f.get("listLevels"), 100);
    if ids.is_empty() {
        return Err(FAIL);
    }
    let ids = wire::id_list(&ids);
    let id = f.number("listID");
    let now = wire::timestamp();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let arguments = params![
        name,
        desc,
        ids,
        f.number("difficulty"),
        f.number("listVersion").max(1),
        f.number("original"),
        f.flag("unlisted") as i64,
        now,
        account.id,
        id
    ];
    let id = if id > 0 {
        tx.query_row("UPDATE lists SET listName=?1,listDesc=?2,listlevels=?3,starDifficulty=?4,listVersion=?5,original=?6,
            unlisted=?7,updateDate=?8 WHERE accountID=?9 AND listID=?10 RETURNING listID",arguments,|r|r.get::<_,i64>(0)).optional()?.ok_or(FAIL)?
    } else {
        tx.query_row("INSERT INTO lists(listName,listDesc,listlevels,starDifficulty,listVersion,original,unlisted,uploadDate,updateDate,accountID)
            SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?8,?9 WHERE ?10<=0 RETURNING listID",arguments,|r|r.get(0))?
    };
    tx.commit()?;
    Ok(id.to_string())
}

pub fn lists(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let kind = f.number("type");
    let search = f.get("str").chars().take(128).collect::<String>();
    let id = search.parse::<i32>().unwrap_or(0);
    let offset = f.offset(10);
    let mut conditions = "l.unlisted=0".to_owned();
    let mut sort = "l.uploadDate DESC,l.listID DESC";
    match kind {
        0 => {
            if id > 0 {
                conditions = format!("l.listID={id}");
            } else {
                conditions.push_str(" AND (?1='' OR l.listName LIKE '%'||?1||'%')");
            }
            sort = "l.likes DESC,l.listID DESC";
        }
        1 => sort = "l.downloads DESC,l.listID DESC",
        2 => sort = "l.likes DESC,l.listID DESC",
        3 => conditions.push_str(&format!(" AND l.uploadDate>{}", wire::timestamp() - 604800)),
        4 => {}
        5 => conditions.push_str(&format!(" AND l.accountID={id}")),
        6 => conditions.push_str(" AND l.starStars>0 AND l.starFeatured>0"),
        11 => conditions.push_str(" AND l.starStars>0"),
        12 => {
            if f.modern() {
                let account = accounts::authenticate(app, db, call)?;
                conditions.push_str(&format!(
                    " AND l.accountID IN (SELECT target FROM rust_follows WHERE account={})",
                    account.id
                ));
            } else {
                conditions.push_str(&format!(
                    " AND l.accountID IN ({})",
                    wire::id_list(&wire::ids(f.get("followed"), 1000))
                ));
            }
        }
        13 => {
            let id = accounts::authenticate(app, db, call)?.id;
            conditions.push_str(&format!(
                " AND EXISTS(SELECT 1 FROM friendships WHERE (person1={id} AND person2=l.accountID)
                  OR (person2={id} AND person1=l.accountID))"
            ));
        }
        7 | 27 => {
            conditions.push_str(" AND EXISTS(SELECT 1 FROM suggest WHERE suggestLevelId=-l.listID)")
        }
        _ => return Err(FAIL),
    }
    if f.flag("star") {
        conditions.push_str(" AND l.starStars>0");
    }
    if f.flag("noStar") {
        conditions.push_str(" AND l.starStars=0");
    }
    if matches!(f.number("diff"), -3 | -2 | -1 | 1..=6) {
        let diff = match f.number("diff") {
            -3 => 0,
            -2 => 5 + f.number("demonFilter").clamp(0, 5),
            d => d,
        };
        conditions.push_str(&format!(" AND l.starDifficulty={diff}"));
    }
    // Numbered parameters are kept stable for the cached count and page statements.
    conditions.push_str(" AND ?1 IS NOT NULL");
    let count: i64 = db.query_row(
        &format!("SELECT count(*) FROM lists l WHERE {conditions}"),
        [&search],
        |r| r.get(0),
    )?;
    let mut stmt=db.prepare_cached(&format!("SELECT l.*,u.userID,COALESCE(a.userName,'') AS userName
        FROM lists l LEFT JOIN accounts a USING(accountID) LEFT JOIN users u ON u.extID=CAST(l.accountID AS TEXT)
        WHERE {conditions} ORDER BY {sort} LIMIT 10 OFFSET ?2"))?;
    let mut rows = stmt.query(params![search, offset])?;
    let mut values = Vec::new();
    let mut creators = Vec::new();
    let mut hash = String::new();
    while let Some(row) = rows.next()? {
        values.push(
            Fields::new(":")
                .row(
                    row,
                    &[
                        (1, "listID"),
                        (2, "listName"),
                        (3, "listDesc"),
                        (5, "listVersion"),
                        (49, "accountID"),
                        (50, "userName"),
                        (10, "downloads"),
                        (7, "starDifficulty"),
                        (14, "likes"),
                        (19, "starFeatured"),
                        (51, "listlevels"),
                        (55, "starStars"),
                        (56, "countForReward"),
                        (28, "uploadDate"),
                        (29, "updateDate"),
                    ],
                )?
                .finish(),
        );
        creators.push(format!(
            "{}:{}:{}",
            wire::text(row, "userID")?,
            wire::text(row, "userName")?,
            wire::text(row, "accountID")?
        ));
        hash.push_str(&levels::hash_chunk(
            row.get("listID")?,
            row.get("starStars")?,
            0,
        ));
    }
    if values.is_empty() {
        return Err(FAIL);
    }
    Ok(format!(
        "{}#{}#{count}:{offset}:10#{}",
        values.join("|"),
        creators.join("|"),
        wire::sha1(format!("{hash}{LEVEL_SALT}"))
    ))
}
pub fn delete_list(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let changed = db.execute(
        "DELETE FROM lists WHERE listID=?1 AND accountID=?2",
        params![call.form.number("listID"), account.id],
    )?;
    if changed == 0 {
        Err(FAIL)
    } else {
        Ok("1".into())
    }
}

pub fn song_by_id(db: &Connection, id: i64) -> rusqlite::Result<Option<String>> {
    db.prepare_cached(
        "SELECT ID,name,authorID,authorName,size,download FROM songs WHERE ID=?1 AND isDisabled=0",
    )?
    .query_row([id], |row| {
        let url: String = row.get("download")?;
        let url = form_urlencoded::byte_serialize(url.as_bytes()).collect::<String>();
        Ok(Fields::new("~|~")
            .row(
                row,
                &[
                    (1, "ID"),
                    (2, "name"),
                    (3, "authorID"),
                    (4, "authorName"),
                    (5, "size"),
                ],
            )?
            .field(6, "")
            .field(10, url)
            .field(7, "")
            .field(8, 1)
            .finish())
    })
    .optional()
}
pub fn song(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    song_by_id(db, call.form.number("songID"))?.ok_or(FAIL)
}
pub fn artists(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let offset = call.form.offset(20);
    let filter = "FROM songs WHERE isDisabled=0 AND authorName NOT LIKE '%Reupload%' AND authorName<>'unknown'";
    let count: i64 = db.query_row(
        &format!("SELECT count(DISTINCT authorName) {filter}"),
        [],
        |r| r.get(0),
    )?;
    let mut stmt=db.prepare_cached(&format!("SELECT authorName {filter} GROUP BY authorName ORDER BY COUNT(*) DESC,authorName LIMIT 20 OFFSET ?1"))?;
    let values = stmt
        .query_map([offset], |r| {
            Ok(format!("4:{}", wire::safe(&r.get::<_, String>(0)?, 100)))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(format!("{}#{count}:{offset}:20", values.join("|")))
}

pub async fn operator(
    app: &App,
    command: &str,
    args: &[String],
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args = args.to_vec();
    match command {
        "admin" if args.len()==1 => {
            let account=args[0].clone();
            let exists=app.database.run(move|db|Ok(db.execute("UPDATE accounts SET isAdmin=1 WHERE userName=?1",[account])?==1)).await?;
            if !exists {return Err("register the account first".into());}
            println!("Administrator access granted.");
        }
        "schedule" if args.len()==3 => {
            let kind=match args[0].as_str() {"daily"=>0,"weekly"=>1,"event"=>2,_=>return Err("expected daily, weekly, or event".into())};
            let level=args[1].parse::<i32>()?;
            let time=args[2].parse::<i64>()?;
            let exists=app.database.run(move|db|Ok(db.execute("INSERT INTO dailyfeatures(levelID,timestamp,type)
                 SELECT levelID,?1,?2 FROM levels WHERE levelID=?3 AND isDeleted=0",params![time,kind,level])?==1)).await?;
            if !exists {return Err("level does not exist".into());}
            println!("Level scheduled.");
        }
        _=>return Err("usage: rustdash [admin USERNAME | schedule daily|weekly|event LEVEL_ID UNIX_TIMESTAMP]".into()),
    }
    Ok(())
}

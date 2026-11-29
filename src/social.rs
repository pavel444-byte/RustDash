use crate::{
    App, Call, accounts, levels, users,
    wire::{self, Error, FAIL, Fields, Result},
};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

fn exists(db: &Connection, sql: &str, args: impl rusqlite::Params) -> rusqlite::Result<bool> {
    db.query_row(sql, args, |r| r.get(0))
}
fn user_fields(row: &Row<'_>, delimiter: &'static str) -> rusqlite::Result<Fields> {
    Fields::new(delimiter).row(
        row,
        &[
            (1, "userName"),
            (2, "userID"),
            (9, "icon"),
            (10, "color1"),
            (11, "color2"),
            (14, "iconType"),
            (15, "special"),
            (16, "extID"),
            (51, "color3"),
        ],
    )
}
fn quote_comment(text: &str, legacy: bool) -> String {
    if legacy {
        wire::safe(
            &String::from_utf8_lossy(&wire::decode(text).unwrap_or_default()),
            4096,
        )
    } else {
        wire::safe(text, 4096)
    }
}
fn comment_fields(row: &Row<'_>, legacy: bool, modern: bool) -> rusqlite::Result<Fields> {
    let time = row.get("timestamp")?;
    let mut fields = Fields::new("~")
        .field(2, quote_comment(&row.get::<_, String>("comment")?, legacy))
        .row(
            row,
            &[(3, "userID"), (4, "likes"), (6, "commentID"), (7, "isSpam")],
        )?
        .field(5, 0)
        .field(9, wire::date(time));
    if modern {
        fields = fields.field(13, time).field(14, 0).field(15, 0);
    }
    Ok(fields)
}
fn item_exists(db: &Connection, id: i64) -> rusqlite::Result<bool> {
    if id > 0 {
        exists(
            db,
            "SELECT EXISTS(SELECT 1 FROM levels WHERE levelID=?1 AND isDeleted=0)",
            [id],
        )
    } else {
        exists(
            db,
            "SELECT EXISTS(SELECT 1 FROM lists WHERE listID=?1)",
            [-id],
        )
    }
}

pub fn post_comment(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let user = accounts::ensure_user(db, &account)?;
    let id = call.form.number("levelID");
    let raw = call.form.get("comment");
    if raw.is_empty() || raw.len() > 4096 || !item_exists(db, id)? {
        return Err(FAIL);
    }
    let comment = if call.form.game_version() < 20 {
        wire::encode(raw)
    } else {
        wire::safe(raw, 4096)
    };
    let percent = call.form.number("percent").clamp(0, 100);
    let now = wire::timestamp();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute("INSERT INTO comments(userID,userName,comment,levelID,timestamp,percent) VALUES(?1,?2,?3,?4,?5,?6)",params![user,account.name,comment,id,now,percent])?;
    if percent > 0 && id > 0 {
        let n=tx.execute("UPDATE levelscores SET percent=MAX(percent,?1),uploadDate=CASE WHEN percent<?1 THEN ?2 ELSE uploadDate END
            WHERE levelID=?3 AND accountID=?4 AND dailyID=0",params![percent,now,id,account.id])?;
        if n == 0 {
            tx.execute("INSERT INTO levelscores(accountID,levelID,percent,uploadDate,progresses) VALUES(?1,?2,?3,?4,'')",params![account.id,id,percent,now])?;
        }
    }
    tx.commit()?;
    Ok("1".into())
}

pub fn comments(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    list_comments(app, db, call, false)
}
pub fn comment_history(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    list_comments(app, db, call, true)
}
fn list_comments(app: &App, db: &Connection, call: &Call, history: bool) -> Result<String> {
    let f = &call.form;
    let id = if history {
        f.number("userID")
    } else {
        f.number("levelID")
    };
    let order = if f.flag("mode") {
        "c.likes DESC,c.commentID DESC"
    } else {
        "c.timestamp DESC,c.commentID DESC"
    };
    let limit = if f.has("count") {
        f.number("count").clamp(1, 100)
    } else {
        10
    };
    let offset = f.offset(limit);
    let column = if history { "userID" } else { "levelID" };
    let viewer = if f.number("accountID") > 0 {
        accounts::authenticate(app, db, call)?.id
    } else {
        0
    };
    let filter=format!("c.{column}=?1 AND NOT EXISTS(SELECT 1 FROM blocks b WHERE
        (b.person1=?2 AND CAST(b.person2 AS TEXT)=u.extID) OR (b.person2=?2 AND CAST(b.person1 AS TEXT)=u.extID))");
    let join = "FROM comments c LEFT JOIN users u ON u.userID=c.userID";
    let count: i64 = db.query_row(
        &format!("SELECT COUNT(*) {join} WHERE {filter}"),
        params![id, viewer],
        |r| r.get(0),
    )?;
    if count == 0 {
        return Err(Error::Protocol("-2"));
    }
    let mut stmt=db.prepare_cached(&format!("SELECT c.*,COALESCE(u.userName,c.userName) AS author,u.icon,u.color1,u.color2,u.color3,u.iconType,u.special,u.extID
        {join} WHERE {filter} ORDER BY {order} LIMIT ?3 OFFSET ?4"))?;
    let mut rows = stmt.query(params![id, viewer, limit, offset])?;
    let mut values = Vec::new();
    let mut users = std::collections::BTreeMap::new();
    while let Some(row) = rows.next()? {
        let account = wire::text(row, "extID")?.parse::<i64>().unwrap_or(0);
        let account_badge:i64=db.query_row("SELECT coalesce(MAX(r.modBadgeLevel),0) FROM roleassign a JOIN roles r USING(roleID) WHERE a.accountID=?1",[account],|r|r.get(0))?;
        let author = wire::safe(&wire::text(row, "author")?, 69);
        let mut fields = comment_fields(row, f.game_version() < 20, f.modern())?
            .field(10, row.get::<_, i64>("percent")?);
        if history {
            fields = fields.field(1, row.get::<_, i64>("levelID")?);
        }
        let mut record = fields.finish();
        if f.number("binaryVersion") >= 32 {
            record.push_str(&format!(
                "~11~{account_badge}:{}",
                user_fields(row, "~")?.field(7, 1).finish()
            ));
        } else {
            let user: i64 = row.get("userID")?;
            users
                .entry(user)
                .or_insert_with(|| format!("{user}:{author}:{account}"));
        }
        values.push(record);
    }
    if f.number("binaryVersion") >= 32 {
        Ok(format!(
            "{}#{count}:{offset}:{}",
            values.join("|"),
            values.len()
        ))
    } else {
        Ok(format!(
            "{}#{}#{count}:{offset}:{}",
            values.join("|"),
            users.into_values().collect::<Vec<_>>().join("|"),
            values.len()
        ))
    }
}

pub fn post_account_comment(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let user = accounts::ensure_user(db, &account)?;
    let comment = wire::safe(call.form.get("comment"), 4096);
    if comment.is_empty() {
        return Err(FAIL);
    }
    db.execute(
        "INSERT INTO acccomments(userID,userName,comment,timestamp) VALUES(?1,?2,?3,?4)",
        params![user, account.name, comment, wire::timestamp()],
    )?;
    Ok("1".into())
}
pub fn account_comments(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let id = call.form.number("accountID").to_string();
    let offset = call.form.offset(10);
    let count: i64 = db.query_row(
        "SELECT count(*) FROM acccomments WHERE userID=(SELECT userID FROM users WHERE extID=?1)",
        [&id],
        |r| r.get(0),
    )?;
    if count == 0 {
        return Ok("#0:0:0".into());
    }
    let mut stmt = db.prepare_cached(
        "SELECT * FROM acccomments WHERE userID=(SELECT userID FROM users WHERE extID=?1)
        ORDER BY timestamp DESC,commentID DESC LIMIT 10 OFFSET ?2",
    )?;
    let rows = stmt
        .query_map(params![id, offset], |r| {
            Ok(comment_fields(r, false, call.form.modern())?.finish())
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(format!("{}#{count}:{offset}:10", rows.join("|")))
}

pub fn delete_comment(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    do_delete_comment(app, db, call, false)
}
pub fn delete_account_comment(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    do_delete_comment(app, db, call, true)
}
fn do_delete_comment(app: &App, db: &Connection, call: &Call, profile: bool) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let table = if profile { "acccomments" } else { "comments" };
    let owner = accounts::ensure_user(db, &account)?;
    let id = call.form.number("commentID");
    let mod_rights = accounts::permission(db, &account, "actionDeleteComment")?;
    let allowed = if profile {
        "0"
    } else {
        "EXISTS(SELECT 1 FROM levels l WHERE l.levelID=comments.levelID AND l.userID=?2)"
    };
    let n = db.execute(
        &format!("DELETE FROM {table} WHERE commentID=?1 AND (userID=?2 OR ?3 OR {allowed})"),
        params![id, owner, mod_rights],
    )?;
    if n == 0 { Err(FAIL) } else { Ok("1".into()) }
}

pub fn vote(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let kind = call.form.number("type");
    let id = call.form.number("itemID");
    let (table, key) = match kind {
        1 => ("levels", "levelID"),
        2 => ("comments", "commentID"),
        3 => ("acccomments", "commentID"),
        4 => ("lists", "listID"),
        _ => return Err(FAIL),
    };
    let vote = if call.form.flag("like") { 1 } else { -1 };
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let old: i64 = tx
        .query_row(
            "SELECT vote FROM rust_votes WHERE account=?1 AND kind=?2 AND item=?3",
            params![account.id, kind, id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(0);
    let extra = if kind == 1 { " AND isDeleted=0" } else { "" };
    let n = tx.execute(
        &format!("UPDATE {table} SET likes=likes+?1 WHERE {key}=?2{extra}"),
        params![vote - old, id],
    )?;
    if n == 0 {
        return Err(FAIL);
    }
    if vote != old {
        tx.execute(
            "INSERT INTO rust_votes(account,kind,item,vote) VALUES(?1,?2,?3,?4)
            ON CONFLICT(account,kind,item) DO UPDATE SET vote=excluded.vote",
            params![account.id, kind, id, vote],
        )?;
    }
    tx.commit()?;
    Ok("1".into())
}

pub fn friend_request(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let target = call.form.number("toAccountID");
    if target <= 0 || target == account.id {
        return Err(FAIL);
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let allowed = exists(
        &tx,
        "SELECT EXISTS(SELECT 1 FROM accounts WHERE accountID=?1 AND frS=0 AND isActive=1)",
        [target],
    )?;
    if !allowed
        || levels::friends(&tx, account.id, target)?
        || users::blocked(&tx, account.id, target)?
    {
        return Err(FAIL);
    }
    let n=tx.execute("INSERT INTO friendreqs(accountID,toAccountID,comment,uploadDate) SELECT ?1,?2,?3,?4
         WHERE NOT EXISTS(SELECT 1 FROM friendreqs WHERE (accountID=?1 AND toAccountID=?2) OR (accountID=?2 AND toAccountID=?1))",
         params![account.id,target,wire::safe(call.form.get("comment"),1000),wire::timestamp()])?;
    if n == 0 {
        return Err(FAIL);
    }
    tx.commit()?;
    Ok("1".into())
}

pub fn friend_requests(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let sent = call.form.flag("getSent");
    let ignored = call.form.flag("getIgnored");
    let (lookup, other) = if sent {
        ("accountID", "toAccountID")
    } else {
        ("toAccountID", "accountID")
    };
    let filter = format!(
        "r.{lookup}=?1 AND EXISTS(SELECT 1 FROM rust_ignored_requests i WHERE i.request=r.ID)={}",
        i64::from(ignored)
    );
    let count: i64 = db.query_row(
        &format!("SELECT count(*) FROM friendreqs r WHERE {filter}"),
        [account.id],
        |r| r.get(0),
    )?;
    if count == 0 {
        return Err(Error::Protocol("-2"));
    }
    let offset = call.form.offset(10);
    let mut stmt=db.prepare_cached(&format!("SELECT r.ID,r.comment,r.uploadDate,r.isNew,u.* FROM friendreqs r
        JOIN users u ON u.extID=CAST(r.{other} AS TEXT) WHERE {filter} ORDER BY r.ID DESC LIMIT 10 OFFSET ?2"))?;
    let rows = stmt
        .query_map(params![account.id, offset], |r| {
            Ok(user_fields(r, ":")?
                .row(r, &[(32, "ID"), (35, "comment"), (41, "isNew")])?
                .field(37, wire::date(r.get("uploadDate")?))
                .finish())
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(format!("{}#{count}:{offset}:10", rows.join("|")))
}
pub fn accept_friend(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let id = call.form.number("requestID");
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let from: i64 = tx
        .query_row(
            "SELECT accountID FROM friendreqs WHERE ID=?1 AND toAccountID=?2",
            params![id, account.id],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(FAIL)?;
    if users::blocked(&tx, from, account.id)? {
        return Err(FAIL);
    }
    if !levels::friends(&tx, from, account.id)? {
        tx.execute(
            "INSERT INTO friendships(person1,person2,isNew1,isNew2) VALUES(?1,?2,1,1)",
            params![from, account.id],
        )?;
    }
    tx.execute("DELETE FROM friendreqs WHERE ID=?1", [id])?;
    tx.commit()?;
    Ok("1".into())
}
pub fn delete_friend_request(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let target = call.form.number("targetAccountID");
    let sent = call.form.flag("isSender");
    let (from, to) = if sent {
        (account.id, target)
    } else {
        (target, account.id)
    };
    if call.form.modern() && !sent {
        db.execute("INSERT OR IGNORE INTO rust_ignored_requests(request) SELECT ID FROM friendreqs WHERE accountID=?1 AND toAccountID=?2",params![from,to])?;
    } else {
        db.execute(
            "DELETE FROM friendreqs WHERE accountID=?1 AND toAccountID=?2",
            params![from, to],
        )?;
    }
    Ok("1".into())
}
pub fn read_friend_request(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    db.execute(
        "UPDATE friendreqs SET isNew=0 WHERE ID=?1 AND toAccountID=?2",
        params![call.form.number("requestID"), account.id],
    )?;
    Ok("1".into())
}
pub fn remove_friend(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    db.execute(
        "DELETE FROM friendships WHERE (person1=?1 AND person2=?2) OR (person1=?2 AND person2=?1)",
        params![account.id, call.form.number("targetAccountID")],
    )?;
    Ok("1".into())
}

pub fn user_list(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let kind = call.form.number("type");
    let query = match kind {
        0 => {
            "SELECT CASE WHEN person1=?1 THEN person2 ELSE person1 END AS id,CASE WHEN person1=?1 THEN isNew1 ELSE isNew2 END AS newFriend FROM friendships WHERE person1=?1 OR person2=?1"
        }
        1 => "SELECT person2 AS id,0 AS newFriend FROM blocks WHERE person1=?1",
        2 => "SELECT target AS id,0 AS newFriend FROM rust_follows WHERE account=?1",
        3 => "SELECT target AS id,0 AS newFriend FROM rust_mutes WHERE account=?1",
        _ => return Err(FAIL),
    };
    let mut stmt = db.prepare_cached(&format!(
        "SELECT u.*,p.newFriend FROM ({query}) AS p
        JOIN users u ON u.extID=CAST(p.id AS TEXT) ORDER BY u.userName,u.userID LIMIT 1000"
    ))?;
    // SQLite derives the column names from a SELECT, so the query aliases are explicit.
    let values = stmt
        .query_map([account.id], |r| {
            let fields = user_fields(r, ":")?
                .field(18, 0)
                .field(41, r.get::<_, i64>("newFriend")?);
            Ok(if call.form.modern() {
                fields
                    .row(
                        r,
                        &[(3, "stars"), (4, "demons"), (46, "diamonds"), (52, "moons")],
                    )?
                    .finish()
            } else {
                fields.finish()
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if values.is_empty() {
        return Err(Error::Protocol("-2"));
    }
    if kind == 0 {
        db.execute(
            "UPDATE friendships SET isNew1=CASE WHEN person1=?1 THEN 0 ELSE isNew1 END,
        isNew2=CASE WHEN person2=?1 THEN 0 ELSE isNew2 END WHERE person1=?1 OR person2=?1",
            [account.id],
        )?;
    }
    Ok(values.join("|"))
}

pub fn block(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let target = call.form.number("targetAccountID");
    if target <= 0 || target == account.id {
        return Err(FAIL);
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !exists(
        &tx,
        "SELECT EXISTS(SELECT 1 FROM accounts WHERE accountID=?1)",
        [target],
    )? {
        return Err(FAIL);
    }
    tx.execute("INSERT INTO blocks(person1,person2) SELECT ?1,?2 WHERE NOT EXISTS(SELECT 1 FROM blocks WHERE person1=?1 AND person2=?2)",params![account.id,target])?;
    tx.execute("DELETE FROM friendreqs WHERE (accountID=?1 AND toAccountID=?2) OR (accountID=?2 AND toAccountID=?1)",params![account.id,target])?;
    tx.commit()?;
    Ok("1".into())
}
pub fn unblock(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    db.execute(
        "DELETE FROM blocks WHERE person1=?1 AND person2=?2",
        params![account.id, call.form.number("targetAccountID")],
    )?;
    Ok("1".into())
}

pub fn send_message(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let user = accounts::ensure_user(db, &account)?;
    let target = call.form.number("toAccountID");
    let privacy: i64 = db
        .query_row(
            "SELECT mS FROM accounts WHERE accountID=?1 AND isActive=1",
            [target],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(FAIL)?;
    if target == account.id
        || privacy == 2
        || users::blocked(db, account.id, target)?
        || (privacy == 1 && !levels::friends(db, account.id, target)?)
    {
        return Err(FAIL);
    }
    let subject = wire::safe(call.form.get("subject"), 1024);
    let body = wire::safe(call.form.get("body"), 65536);
    if subject.is_empty() || body.is_empty() {
        return Err(FAIL);
    }
    db.execute("INSERT INTO messages(userID,userName,body,subject,accID,toAccountID,timestamp) VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![user,account.name,body,subject,account.id,target,wire::timestamp()])?;
    Ok("1".into())
}

fn message_field(row: &Row<'_>, sent: bool, body: bool) -> rusqlite::Result<String> {
    let mut fields = Fields::new(":")
        .row(
            row,
            &[
                (1, "messageID"),
                (2, "otherAccount"),
                (3, "otherUser"),
                (4, "subject"),
                (6, "otherName"),
                (8, "isNew"),
            ],
        )?
        .field(7, wire::date(row.get("timestamp")?))
        .field(9, i64::from(sent));
    if body {
        fields = fields.row(row, &[(5, "body")])?;
    }
    Ok(fields.finish())
}
pub fn messages(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let sent = call.form.flag("getSent");
    let (owned, other) = if sent {
        ("accID", "toAccountID")
    } else {
        ("toAccountID", "accID")
    };
    let count: i64 = db.query_row(
        &format!("SELECT count(*) FROM messages WHERE {owned}=?1"),
        [account.id],
        |r| r.get(0),
    )?;
    if count == 0 {
        return Err(Error::Protocol("-2"));
    }
    let offset = call.form.offset(10);
    let mut stmt=db.prepare_cached(&format!("SELECT m.*,{other} AS otherAccount,coalesce(u.userName,m.userName) AS otherName,
        coalesce(u.userID,0) AS otherUser FROM messages m LEFT JOIN users u ON u.extID=CAST(m.{other} AS TEXT)
        WHERE m.{owned}=?1 ORDER BY m.messageID DESC LIMIT 10 OFFSET ?2"))?;
    let values = stmt
        .query_map(params![account.id, offset], |r| {
            message_field(r, sent, false)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(format!("{}#{count}:{offset}:10", values.join("|")))
}
pub fn download_message(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let id = call.form.number("messageID");
    let sent = call.form.flag("isSender");
    let (owned, other) = if sent {
        ("accID", "toAccountID")
    } else {
        ("toAccountID", "accID")
    };
    let value=db.query_row(&format!("SELECT m.*,m.{other} AS otherAccount,coalesce(u.userName,m.userName) AS otherName,
         coalesce(u.userID,0) AS otherUser FROM messages m LEFT JOIN users u ON u.extID=CAST(m.{other} AS TEXT)
         WHERE m.messageID=?1 AND m.{owned}=?2"),params![id,account.id],|r|message_field(r,sent,true)).optional()?.ok_or(FAIL)?;
    if !sent {
        db.execute(
            "UPDATE messages SET isNew=1 WHERE messageID=?1 AND toAccountID=?2",
            params![id, account.id],
        )?;
    }
    Ok(value)
}
pub fn delete_messages(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let ids = if call.form.has("messages") {
        wire::ids(call.form.get("messages"), 100)
    } else {
        vec![call.form.number("messageID")]
    };
    let ids = wire::id_list(&ids);
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for key in ["accID", "toAccountID"] {
        tx.execute(&format!("DELETE FROM messages WHERE messageID IN (SELECT messageID FROM messages WHERE {key}=?1 AND messageID IN ({ids}) ORDER BY messageID LIMIT 10)"),[account.id])?;
    }
    tx.commit()?;
    Ok("1".into())
}

use crate::{
    App, Call, accounts, users,
    wire::{self, FAIL, Result},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

fn target(call: &Call) -> i64 {
    call.form.number("targetAccountID")
}
pub fn follow(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let target = target(call);
    if target <= 0 || target == account.id || users::blocked(db, account.id, target)? {
        return Err(FAIL);
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let active = tx
        .query_row(
            "SELECT isActive FROM accounts WHERE accountID=?1",
            [target],
            |r| r.get::<_, i64>(0),
        )
        .optional()?;
    if active != Some(1) {
        return Err(FAIL);
    }
    let count: i64 = tx.query_row(
        "SELECT count(*) FROM rust_follows WHERE account=?1",
        [account.id],
        |r| r.get(0),
    )?;
    if count >= 1000 {
        return Err(FAIL);
    }
    tx.execute(
        "INSERT OR IGNORE INTO rust_follows(account,target) VALUES(?1,?2)",
        params![account.id, target],
    )?;
    tx.commit()?;
    Ok("1".into())
}
pub fn unfollow(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    db.execute(
        "DELETE FROM rust_follows WHERE account=?1 AND target=?2",
        params![account.id, target(call)],
    )?;
    Ok("1".into())
}
pub fn following(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let mut stmt =
        db.prepare_cached("SELECT target FROM rust_follows WHERE account=?1 ORDER BY target")?;
    let values = stmt
        .query_map([account.id], |r| r.get(0))?
        .collect::<rusqlite::Result<Vec<i64>>>()?;
    Ok(wire::id_list(&values))
}
pub fn sync_following(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let ids = wire::ids(call.form.get("followed"), 1000);
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut insert = tx.prepare(
        "INSERT OR IGNORE INTO rust_follows(account,target)
        SELECT ?1,accountID FROM accounts WHERE accountID=?2 AND accountID<>?1 AND isActive=1
          AND (SELECT count(*) FROM rust_follows WHERE account=?1)<1000",
    )?;
    for target in ids {
        if !users::blocked(&tx, account.id, target)? {
            insert.execute(params![account.id, target])?;
        }
    }
    drop(insert);
    tx.commit()?;
    Ok("1".into())
}
pub fn mute(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let target = target(call);
    if !call.form.has("mute") || call.form.flag("mute") {
        db.execute(
            "INSERT OR IGNORE INTO rust_mutes(account,target)
          SELECT ?1,accountID FROM accounts WHERE accountID=?2 AND accountID<>?1
          AND (SELECT count(*) FROM rust_mutes WHERE account=?1)<1000",
            params![account.id, target],
        )?;
    } else {
        db.execute(
            "DELETE FROM rust_mutes WHERE account=?1 AND target=?2",
            params![account.id, target],
        )?;
    }
    Ok("1".into())
}

pub fn status(_: &App, db: &mut Connection, _: &Call) -> Result<String> {
    let now = wire::timestamp();
    let mut statement=db.prepare_cached("SELECT d.feaID FROM dailyfeatures d JOIN levels l ON l.levelID=d.levelID
        WHERE d.type=?1 AND d.timestamp<=?2 AND l.isDeleted=0 ORDER BY d.timestamp DESC,d.feaID DESC LIMIT 1")?;
    let mut values = Vec::new();
    for kind in 0..3i64 {
        let value: i64 = statement
            .query_row(params![kind, now], |r| r.get(0))
            .optional()?
            .map_or(0, |id: i64| id + 100000 * kind);
        values.push(value);
    }
    let (revision, last): (i64, i64) = db.query_row(
        "SELECT count(*),coalesce(MAX(ID),0) FROM gauntlets WHERE level5<>0",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    values.extend([revision, last]);
    Ok(wire::id_list(&values))
}

pub fn report_content(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let kind = f.number("type");
    let target = f.number("targetID");
    if target <= 0 || !f.has("type") {
        return Err(FAIL);
    }
    let reasons = f
        .get("reasons")
        .split(',')
        .filter_map(|n| n.parse::<u32>().ok())
        .filter(|n| *n <= 7)
        .fold(0, |mask, n| mask | (1i64 << n));
    if reasons == 0 {
        return Err(FAIL);
    }
    let account = if f.number("accountID") > 0 {
        accounts::authenticate(app, db, call)?.id
    } else {
        0
    };
    let exists = match kind {
        0 => "SELECT EXISTS(SELECT 1 FROM accounts WHERE accountID=?1)",
        1 => "SELECT EXISTS(SELECT 1 FROM levels WHERE levelID=?1 AND isDeleted=0)",
        2 => "SELECT EXISTS(SELECT 1 FROM lists WHERE listID=?1)",
        3 => "SELECT EXISTS(SELECT 1 FROM comments WHERE commentID=?1)",
        4 => "SELECT EXISTS(SELECT 1 FROM acccomments WHERE commentID=?1)",
        5 => {
            "SELECT EXISTS(SELECT 1 FROM messages WHERE messageID=?1 AND (accID=?2 OR toAccountID=?2))"
        }
        6 => {
            "SELECT EXISTS(SELECT 1 FROM friendreqs WHERE ID=?1 AND (accountID=?2 OR toAccountID=?2))"
        }
        _ => return Err(FAIL),
    };
    let args = [target, account];
    let found = db.query_row(
        exists,
        rusqlite::params_from_iter(args.into_iter().take(if kind >= 5 { 2 } else { 1 })),
        |r| r.get::<_, bool>(0),
    )?;
    if !found {
        return Err(FAIL);
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute(
        "INSERT INTO rust_content_reports(reporter,kind,item,reason,created) VALUES(?1,?2,?3,?4,?5)
      ON CONFLICT(reporter,kind,item) DO UPDATE SET reason=reason|excluded.reason",
        params![account, kind, target, reasons, wire::timestamp()],
    )?;
    if kind == 1 {
        tx.execute(
            "INSERT INTO reports(levelID,hostname) SELECT ?1,?2
           WHERE NOT EXISTS(SELECT 1 FROM reports WHERE levelID=?1 AND hostname=?2)",
            params![target, call.peer.to_string()],
        )?;
    }
    tx.commit()?;
    Ok("1".into())
}

pub fn notifications(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    accounts::authenticate(app, db, call)?;
    let count = if call.form.has("total") {
        call.form.number("total").clamp(1, 100)
    } else {
        10
    };
    // The client uses this response when no notifications have been generated.
    Ok(format!("#0:{}:{count}", call.form.offset(count)))
}

pub fn song_usage(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let song = call.form.number("songID");
    if song <= 0 {
        return Err(FAIL);
    }
    let count: i64 = db.query_row(
        "SELECT count(*) FROM levels WHERE songID=?1 AND isDeleted=0 AND unlisted=0",
        [song],
        |r| r.get(0),
    )?;
    Ok(count.to_string())
}

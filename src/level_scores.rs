use crate::{
    App, Call, accounts,
    wire::{self, FAIL, Fields, Result},
};
use rusqlite::{Connection, TransactionBehavior, params};

const ICON_FIELDS: &[(i64, &str)] = &[
    (1, "userName"),
    (2, "userID"),
    (9, "icon"),
    (10, "color1"),
    (11, "color2"),
    (14, "iconType"),
    (15, "special"),
    (16, "accountID"),
    (51, "color3"),
];

pub fn classic(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    scores(app, db, call, false)
}

pub fn platformer(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    scores(app, db, call, true)
}

fn scores(app: &App, db: &mut Connection, call: &Call, platformer: bool) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let f = &call.form;
    let level = f.number("levelID");
    let kind = if f.has("type") { f.number("type") } else { 0 };
    let points_mode = f.flag("mode");
    let now = wire::timestamp();
    let daily = f.number("s10").max(0);
    if level <= 0
        || !(0..=2).contains(&kind)
        || !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM levels WHERE levelID=?1 AND isDeleted=0)",
            [level],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Err(FAIL);
    }
    if platformer {
        let time = f.number("time");
        let points = f.number("points");
        if time > 0 && points >= 0 {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let updated = tx.execute(
                "UPDATE platscores SET time=min(time,?3),points=max(points,?4),timestamp=?5
                 WHERE levelID=?1 AND accountID=?2 AND (time>?3 OR points<?4)",
                params![level, account.id, time, points, now],
            )?;
            if updated == 0 {
                tx.execute(
                    "INSERT INTO platscores(levelID,accountID,time,points,timestamp)
                     SELECT ?1,?2,?3,?4,?5 WHERE NOT EXISTS
                     (SELECT 1 FROM platscores WHERE levelID=?1 AND accountID=?2)",
                    params![level, account.id, time, points, now],
                )?;
            }
            tx.commit()?;
        }
    } else if f.has("percent") {
        let percent = f.number("percent");
        if !(0..=100).contains(&percent) {
            return Err(FAIL);
        }
        let decode = |key, offset| f.number(key).saturating_sub(offset).max(0);
        let stats = params![
            level,
            account.id,
            daily,
            percent,
            now,
            decode("s1", 8354),
            decode("s9", 5819).min(7),
            decode("s2", 3991),
            decode("s3", 4085),
        ];
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let updated = tx.execute(
            "UPDATE levelscores SET percent=?4,uploadDate=?5,attempts=?6,coins=?7,clicks=?8,time=?9
             WHERE levelID=?1 AND accountID=?2 AND dailyID=?3 AND percent<?4",
            stats,
        )?;
        if updated == 0 {
            tx.execute(
                "INSERT INTO levelscores(levelID,accountID,dailyID,percent,uploadDate,attempts,coins,clicks,time,progresses)
                 SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?9,'' WHERE NOT EXISTS
                 (SELECT 1 FROM levelscores WHERE levelID=?1 AND accountID=?2 AND dailyID=?3)",
                stats,
            )?;
        }
        tx.commit()?;
    }

    let (table, score, date, coins, condition, order) = if platformer {
        let (score, order) = if points_mode {
            ("points", "DESC")
        } else {
            ("time", "ASC")
        };
        ("platscores", score, "timestamp", "0", "s.time>0", order)
    } else {
        (
            "levelscores",
            "percent",
            "uploadDate",
            "s.coins",
            "s.dailyID=?5",
            "DESC",
        )
    };
    let sql = format!(
        "SELECT s.{score} AS value,s.{date} AS date,{coins} AS earned,s.accountID,u.*
         FROM {table} s JOIN users u ON u.extID=CAST(s.accountID AS TEXT)
         JOIN accounts a ON a.accountID=s.accountID
         WHERE s.levelID=?1 AND u.isBanned=0 AND a.isActive=1 AND {condition}
           AND (?2<>2 OR s.{date}>?3)
           AND (?2<>0 OR s.accountID=?4 OR EXISTS(SELECT 1 FROM friendships
               WHERE (person1=s.accountID AND person2=?4) OR (person2=s.accountID AND person1=?4)))
         ORDER BY s.{score} {order},s.{date},s.accountID LIMIT 100"
    );
    let mut stmt = db.prepare_cached(&sql)?;
    let values = [level, kind, now - 604800, account.id, daily];
    let mut rows = stmt.query(rusqlite::params_from_iter(
        &values[..if platformer { 4 } else { 5 }],
    ))?;
    let mut output = Vec::new();
    while let Some(row) = rows.next()? {
        let rank = output.len() + 1;
        let date = time::OffsetDateTime::from_unix_timestamp(row.get("date")?)
            .ok()
            .map(|v| {
                format!(
                    "{:02}/{:02}/{} {}.{:02}",
                    v.day(),
                    u8::from(v.month()),
                    v.year(),
                    v.hour(),
                    v.minute()
                )
            })
            .unwrap_or_default();
        output.push(
            Fields::new(":")
                .row(row, ICON_FIELDS)?
                .field(3, row.get::<_, i64>("value")?)
                .field(6, rank)
                .field(13, row.get::<_, i64>("earned")?)
                .field(42, date)
                .finish(),
        );
    }
    if output.is_empty() {
        return Err(FAIL);
    }
    Ok(output.join("|"))
}

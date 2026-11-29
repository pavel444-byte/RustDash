use crate::{
    App, Call, accounts,
    wire::{self, Error, FAIL, Result},
};
use rusqlite::{Connection, TransactionBehavior, params};

fn random(max: u64) -> Result<u64> {
    getrandom::u64()
        .map(|v| v % max)
        .map_err(|e| Error::Config(e.to_string()))
}
fn packet(value: &str, key: &[u8], salt: &str) -> String {
    let body = wire::encode(wire::xor(value.as_bytes(), key));
    format!("SaKuJ{body}|{}", wire::sha1(format!("{body}{salt}")))
}
fn challenge(value: &str, key: &[u8]) -> String {
    let decoded = value
        .get(5..)
        .and_then(|v| wire::decode(v).ok())
        .unwrap_or_default();
    String::from_utf8_lossy(&wire::xor(&decoded, key)).into_owned()
}

pub fn quests(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let account = accounts::authenticate(app, db, call)?;
    let user = accounts::ensure_user(db, &account)?;
    let now = wire::timestamp();
    let day = now / 86400;
    let mut stmt = db.prepare_cached("SELECT type,amount,reward,name FROM quests ORDER BY ID")?;
    let configured = stmt
        .query_map([], |r| {
            Ok(format!(
                "{},{},{},{}",
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                wire::safe(&r.get::<_, String>(3)?, 96).replace(',', " ")
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if configured.len() < 3 {
        return Err(FAIL);
    }
    let start = (day as usize * 3) % configured.len();
    let quests = (0..3)
        .map(|i| {
            format!(
                "{},{}",
                (day - 11308) * 3 + i as i64,
                configured[(start + i) % configured.len()]
            )
        })
        .collect::<Vec<_>>();
    let chk = challenge(f.get("chk"), b"19847");
    Ok(packet(
        &format!(
            "SaKuJ:{user}:{chk}:{}:{}:{}:{}",
            wire::safe(f.get("udid"), 128),
            account.id,
            86400 - now % 86400,
            quests.join(":")
        ),
        b"19847",
        "oC36fpYaPtdg",
    ))
}

pub fn chests(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = accounts::authenticate(app, db, call)?;
    let user = accounts::ensure_user(db, &account)?;
    let f = &call.form;
    let kind = f.number("rewardType");
    if !(0..=2).contains(&kind) {
        return Err(FAIL);
    }
    let now = wire::timestamp();
    let get_data = |db: &Connection| {
        db.query_row(
            "SELECT chest1time,chest1count,chest2time,chest2count FROM users WHERE userID=?1",
            [user],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            },
        )
    };
    let (time1, count1, time2, count2) = if kind == 0 {
        get_data(db)?
    } else {
        let (time_col, count_col, delay) = if kind == 1 {
            ("chest1time", "chest1count", 3600)
        } else {
            ("chest2time", "chest2count", 14400)
        };
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n=tx.execute(&format!("UPDATE users SET {time_col}=?1,{count_col}={count_col}+1 WHERE userID=?2 AND {time_col}<=?3"),
            params![now,user,now-delay])?;
        if n == 0 {
            return Err(FAIL);
        }
        let data = get_data(&tx)?;
        tx.commit()?;
        data
    };
    const ITEMS: [u64; 11] = [1, 2, 3, 4, 5, 6, 10, 11, 12, 13, 14];
    let small = format!(
        "{},{},{},{}",
        200 + random(201)?,
        2 + random(9)?,
        ITEMS[random(11)? as usize],
        1 + random(6)?
    );
    let big = format!(
        "{},{},{},{}",
        2000 + random(2001)?,
        20 + random(81)?,
        ITEMS[random(11)? as usize],
        1 + random(6)?
    );
    let chk = challenge(f.get("chk"), b"59182");
    Ok(packet(
        &format!(
            "1:{user}:{chk}:{}:{}:{}:{small}:{count1}:{}:{big}:{count2}:{kind}",
            wire::safe(f.get("udid"), 128),
            account.id,
            (time1 + 3600 - now).max(0),
            (time2 + 14400 - now).max(0)
        ),
        b"59182",
        "pC26fpYaQCtg",
    ))
}

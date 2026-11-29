use crate::{
    App, Call,
    wire::{self, Error, FAIL, Result},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::Read,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

const BCRYPT_COST: u32 = 10;
const ACCOUNT_SECRET: &str = "Wmfv3899gc9";
const GJP2_SALT: &str = "mI29fmAnxgTs";

pub struct AuthCache {
    enabled: bool,
    entries: Mutex<HashMap<[u8; 32], Instant>>,
}
impl AuthCache {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            entries: Mutex::new(HashMap::new()),
        }
    }
    fn hit(&self, key: &[u8; 32]) -> bool {
        self.enabled
            && self
                .entries
                .lock()
                .unwrap()
                .get(key)
                .is_some_and(|expiry| *expiry > Instant::now())
    }
    fn add(&self, key: [u8; 32]) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        let mut entries = self.entries.lock().unwrap();
        if entries.len() >= 2048 {
            entries.retain(|_, expiry| *expiry > now);
        }
        if entries.len() < 2048 {
            entries.insert(key, now + Duration::from_secs(300));
        }
    }
}

#[derive(Clone)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub admin: bool,
}

fn hash(secret: &str) -> Result<String> {
    bcrypt::hash_with_result(secret, BCRYPT_COST)
        .map(|hash| hash.format_for_version(bcrypt::Version::TwoY))
        .map_err(|e| Error::Config(e.to_string()))
}

fn gjp2(password: &str) -> String {
    wire::sha1(format!("{password}{GJP2_SALT}"))
}

fn account_id(db: &Connection, name: &str) -> Result<i64> {
    db.query_row(
        "SELECT accountID FROM accounts WHERE userName=?1",
        [name],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(FAIL)
}

fn validate(
    app: &App,
    db: &Connection,
    id: i64,
    credential: &str,
    is_gjp2: bool,
    ip: IpAddr,
) -> Result<Account> {
    if id <= 0 || credential.is_empty() || credential.len() > 72 {
        return Err(FAIL);
    }
    let row = db
        .query_row(
            "SELECT userName,password,gjp2,isActive,isAdmin FROM accounts WHERE accountID=?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            },
        )
        .optional()?
        .ok_or(FAIL)?;
    let (name, password, gjp2_hash, active, admin) = row;
    if active == 0 {
        return Err(FAIL);
    }
    let stored = if is_gjp2 {
        gjp2_hash
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or(FAIL)?
    } else {
        &password
    };
    let mut digest = Sha256::new();
    digest.update(id.to_le_bytes());
    digest.update([u8::from(is_gjp2)]);
    digest.update(ip.to_string().as_bytes());
    digest.update([0]);
    digest.update(stored);
    digest.update([0]);
    digest.update(credential);
    let key = digest.finalize().into();
    let account = Account {
        id,
        name,
        admin: admin != 0,
    };
    if app.auth.hit(&key) {
        return Ok(account);
    }
    let ip = ip.to_string();
    let now = wire::timestamp();
    let failures: i64 = db.query_row(
        "SELECT count(*) FROM actions WHERE type=6 AND value2=?1 AND timestamp>?2 AND value=?3",
        params![ip, now - 3600, id.to_string()],
        |r| r.get(0),
    )?;
    if failures >= 8 {
        return Err(FAIL);
    }
    if !bcrypt::verify(credential, stored).unwrap_or(false) {
        db.execute(
            "INSERT INTO actions(type,value,timestamp,value2) VALUES (6,?1,?2,?3)",
            params![id.to_string(), now, ip],
        )?;
        return Err(FAIL);
    }
    if !is_gjp2 && gjp2_hash.as_deref().unwrap_or("").is_empty() {
        db.execute(
            "UPDATE accounts SET gjp2=?1 WHERE accountID=?2 AND password=?3",
            params![hash(&gjp2(credential))?, id, password],
        )?;
    }
    app.auth.add(key);
    Ok(account)
}

pub fn authenticate(app: &App, db: &Connection, call: &Call) -> Result<Account> {
    let id = call.form.number("accountID");
    if !call.form.get("gjp2").is_empty() {
        validate(app, db, id, call.form.get("gjp2"), true, call.peer)
    } else {
        let bytes = wire::decode(call.form.get("gjp"))?;
        let password = String::from_utf8(wire::xor(&bytes, b"37526")).map_err(|_| FAIL)?;
        validate(app, db, id, &password, false, call.peer)
    }
}

fn authenticate_by_name(app: &App, db: &Connection, call: &Call) -> Result<Account> {
    let mut id = call.form.number("accountID");
    if id <= 0 {
        id = account_id(db, call.form.get("userName"))?;
    }
    let gjp2_token = call.form.get("gjp2");
    if gjp2_token.is_empty() {
        validate(app, db, id, call.form.get("password"), false, call.peer)
    } else {
        validate(app, db, id, gjp2_token, true, call.peer)
    }
}

pub fn ensure_user(db: &Connection, account: &Account) -> Result<i64> {
    let ext = account.id.to_string();
    let existing = db
        .query_row("SELECT userID FROM users WHERE extID=?1", [&ext], |r| {
            r.get(0)
        })
        .optional()?;
    if let Some(id) = existing {
        return Ok(id);
    }
    Ok(db.query_row(
        "INSERT INTO users(isRegistered,extID,userName,lastPlayed,gameVersion) VALUES(1,?1,?2,?3,22)
         ON CONFLICT(extID) DO UPDATE SET extID=excluded.extID RETURNING userID",
        params![ext, account.name, wire::timestamp()], |r| r.get(0),
    )?)
}

pub fn open_register(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    if call.form.get("secret") != ACCOUNT_SECRET {
        return Err(FAIL);
    }
    let now = wire::timestamp();
    let ip = call.peer.to_string();
    let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute("DELETE FROM registration_sessions WHERE expires<=?1", [now])?;
    let count: i64 = transaction.query_row(
        "SELECT count(*) FROM registration_sessions WHERE ip=?1",
        [&ip],
        |r| r.get(0),
    )?;
    if count >= 32 {
        return Err(FAIL);
    }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| Error::Config(e.to_string()))?;
    let token = format!("{:032x}", u128::from_ne_bytes(bytes));
    transaction.execute(
        "INSERT INTO registration_sessions(token,ip,expires) VALUES (?1,?2,?3)",
        params![token, ip, now + 600],
    )?;
    transaction.commit()?;
    Ok(token)
}

pub fn register(_: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let f = &call.form;
    let name = f.get("userName").trim();
    let email = f.get("email").trim();
    let password = f.get("password");
    if name.len() < 3 {
        return Err(Error::Protocol("-9"));
    }
    if name.len() > 20 || !name.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'_') {
        return Err(Error::Protocol("-4"));
    }
    if password.len() < 6 {
        return Err(Error::Protocol("-8"));
    }
    if password.len() > 72 || password.chars().any(char::is_control) {
        return Err(Error::Protocol("-5"));
    }
    if email.len() > 254
        || email.contains(char::is_whitespace)
        || email
            .split_once('@')
            .is_none_or(|(a, b)| a.is_empty() || !b.contains('.') || b.contains('@'))
    {
        return Err(Error::Protocol("-6"));
    }

    let session = f.get("rsession");
    let check_session = f.modern() || !session.is_empty();
    if check_session {
        if f.get("secret") != ACCOUNT_SECRET || session.len() != 32 {
            return Err(FAIL);
        }
        let ip = call.peer.to_string();
        if db.execute(
            "DELETE FROM registration_sessions WHERE token=?1 AND ip=?2 AND expires>?3",
            params![session, ip, wire::timestamp()],
        )? != 1
        {
            return Err(FAIL);
        }
    }
    if db
        .query_row("SELECT 1 FROM accounts WHERE userName=?1", [name], |_| {
            Ok(())
        })
        .optional()?
        .is_some()
    {
        return Err(Error::Protocol("-2"));
    }
    let password_hash = hash(password)?;
    let gjp2_hash = hash(&gjp2(password))?;
    let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if check_session
        && transaction
            .query_row(
                "SELECT 1 FROM accounts WHERE email=?1 COLLATE NOCASE LIMIT 1",
                [email],
                |_| Ok(()),
            )
            .optional()?
            .is_some()
    {
        return Err(Error::Protocol("-3"));
    }
    let changed = transaction.execute(
        "INSERT INTO accounts(userName,password,gjp2,email,registerDate,isActive)
         VALUES(?1,?2,?3,?4,?5,1) ON CONFLICT(userName) DO NOTHING",
        params![name, password_hash, gjp2_hash, email, wire::timestamp()],
    )?;
    if changed != 1 {
        return Err(Error::Protocol("-2"));
    }
    let account = Account {
        id: transaction.last_insert_rowid(),
        name: name.to_owned(),
        admin: false,
    };
    ensure_user(&transaction, &account)?;
    transaction.commit()?;
    Ok("1".into())
}

pub fn login(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = authenticate_by_name(app, db, call)?;
    let user = ensure_user(db, &account)?;
    Ok(format!("{},{user}", account.id))
}

fn save_path(app: &App, id: i64) -> std::path::PathBuf {
    app.data.join("accounts").join(id.to_string())
}

pub fn backup(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = authenticate_by_name(app, db, call)?;
    let save = call.form.get("saveData");
    let (main, local) = save.split_once(';').ok_or(FAIL)?;
    let mut uncompressed = Vec::new();
    let main = wire::decode(main)?;
    flate2::read::GzDecoder::new(main.as_slice())
        .take((32 << 20) + 1)
        .read_to_end(&mut uncompressed)
        .map_err(|_| FAIL)?;
    if uncompressed.is_empty()
        || uncompressed.len() > 32 << 20
        || local.is_empty()
        || local.contains(';')
    {
        return Err(FAIL);
    }
    wire::decode(local)?;
    let text = String::from_utf8_lossy(&uncompressed);
    let password = call.form.get("password");
    let sanitized;
    let save = if !password.is_empty() && call.form.get("gjp2").is_empty() {
        let entry = format!("<k>GJA_002</k><s>{password}</s>");
        if text.contains(&entry) {
            use std::io::Write;
            let cleaned = text.replace(&entry, "<k>GJA_002</k><s>password</s>");
            let mut zip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            zip.write_all(cleaned.as_bytes())?;
            sanitized = format!("{};{local}", wire::encode(zip.finish()?));
            &sanitized
        } else {
            save
        }
    } else {
        save
    };
    let path = save_path(app, account.id);
    let suffix = getrandom::u64().map_err(|e| Error::Config(e.to_string()))?;
    let temporary = path.with_extension(format!("{suffix}.tmp"));
    let result = (|| -> Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        use std::io::Write;
        file.write_all(save.as_bytes())?;
        file.sync_data()?;
        std::fs::rename(&temporary, &path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result?;
    let orbs = xml_number(&text, "</s><k>14</k><s>");
    let levels = text
        .split_once("<k>GS_value</k>")
        .and_then(|(_, tail)| xml_number(tail, "</s><k>4</k><s>"));
    if orbs.is_some() || levels.is_some() {
        db.execute("UPDATE users SET orbs=COALESCE(?1,orbs),completedLvls=COALESCE(?2,completedLvls) WHERE extID=?3",
            params![orbs, levels, account.id.to_string()])?;
    }
    Ok("1".into())
}

fn xml_number(text: &str, prefix: &str) -> Option<i64> {
    text.split_once(prefix)?
        .1
        .split_once("</s>")?
        .0
        .parse::<i32>()
        .ok()
        .filter(|n| *n >= 0)
        .map(i64::from)
}

pub fn sync(app: &App, db: &mut Connection, call: &Call) -> Result<String> {
    let account = authenticate_by_name(app, db, call).map_err(|e| match e {
        Error::Protocol(_) => Error::Protocol("-2"),
        e => e,
    })?;
    let path = save_path(app, account.id);
    let value = match std::fs::read_to_string(path) {
        Ok(value) if value.contains(';') => value,
        Ok(_) => return Err(Error::Protocol("-3")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(FAIL),
        Err(e) => return Err(e.into()),
    };
    Ok(format!("{value};21;30;a;a"))
}

pub fn permission(db: &Connection, account: &Account, column: &'static str) -> Result<bool> {
    if account.admin {
        return Ok(true);
    }
    let enabled = db
        .query_row(
            &format!(
        "SELECT 1 FROM roles r LEFT JOIN roleassign a ON a.roleID=r.roleID AND a.accountID=?1
         WHERE (r.isDefault=1 OR a.assignID IS NOT NULL) AND r.{column}>0 LIMIT 1"
    ),
            [account.id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    Ok(enabled)
}

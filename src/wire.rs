use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD},
};
use rusqlite::{Row, types::ValueRef};
use sha1::{Digest, Sha1};
use std::{
    collections::HashMap,
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug)]
pub enum Error {
    Protocol(&'static str),
    Database(rusqlite::Error),
    Io(std::io::Error),
    Config(String),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protocol(s) => f.write_str(s),
            Self::Database(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::Config(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for Error {}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Database(e)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
pub type Result<T> = std::result::Result<T, Error>;
pub const FAIL: Error = Error::Protocol("-1");
pub const LEVEL_SALT: &str = "xI25fpAapCQg";

pub struct Form(HashMap<String, String>);
impl Form {
    pub fn parse(body: &[u8]) -> Self {
        Self(
            form_urlencoded::parse(body)
                .into_owned()
                .filter(|(key, _)| key.len() <= 64)
                .take(256)
                .collect(),
        )
    }
    pub fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", String::as_str)
    }
    pub fn number(&self, key: &str) -> i64 {
        self.get(key).parse::<i32>().map(i64::from).unwrap_or(0)
    }
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
    pub fn flag(&self, key: &str) -> bool {
        self.number(key) != 0
    }
    pub fn modern(&self) -> bool {
        self.number("gameVersion") >= 22 && self.number("binaryVersion") >= 51
    }
    pub fn game_version(&self) -> i64 {
        match self.number("gameVersion") {
            0 => 18,
            20 if self.number("binaryVersion") > 27 => 21,
            n => n.clamp(1, 22),
        }
    }
    pub fn offset(&self, size: i64) -> i64 {
        self.number("page").clamp(0, 100_000) * size
    }
}

pub fn timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
pub fn sha1(value: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha1::digest(value))
}
pub fn xor(value: &[u8], key: &[u8]) -> Vec<u8> {
    value
        .iter()
        .zip(key.iter().cycle())
        .map(|(a, b)| a ^ b)
        .collect()
}
pub fn decode(value: &str) -> Result<Vec<u8>> {
    URL_SAFE
        .decode(value)
        .or_else(|_| URL_SAFE_NO_PAD.decode(value))
        .or_else(|_| STANDARD.decode(value))
        .or_else(|_| STANDARD_NO_PAD.decode(value))
        .map_err(|_| FAIL)
}
pub fn encode(value: impl AsRef<[u8]>) -> String {
    URL_SAFE.encode(value)
}
pub fn safe(value: &str, max: usize) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, ':' | '|' | '#' | '~') && !c.is_control())
        .take(max)
        .collect()
}
pub fn ids(value: &str, limit: usize) -> Vec<i64> {
    value
        .split(',')
        .filter_map(|part| part.parse::<i32>().ok())
        .filter(|v| *v > 0)
        .take(limit)
        .map(i64::from)
        .collect()
}
pub fn id_list(values: &[i64]) -> String {
    if values.is_empty() {
        return "0".into();
    }
    values
        .iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(",")
}
pub fn date(timestamp: i64) -> String {
    time::OffsetDateTime::from_unix_timestamp(timestamp)
        .ok()
        .and_then(|value| {
            let fmt = time::format_description::parse_borrowed::<2>(
                "[day]-[month]-[year] [hour padding:none]-[minute]",
            )
            .ok()?;
            value.format(&fmt).ok()
        })
        .unwrap_or_default()
}
pub struct Fields {
    value: String,
    delimiter: &'static str,
}
impl Fields {
    pub fn new(delimiter: &'static str) -> Self {
        Self {
            value: String::new(),
            delimiter,
        }
    }
    pub fn field(mut self, key: i64, value: impl fmt::Display) -> Self {
        use fmt::Write;
        if !self.value.is_empty() {
            self.value.push_str(self.delimiter);
        }
        let _ = write!(self.value, "{key}{}{value}", self.delimiter);
        self
    }
    pub fn row(mut self, row: &Row<'_>, fields: &[(i64, &str)]) -> rusqlite::Result<Self> {
        for &(key, column) in fields {
            self = self.field(key, text(row, column)?);
        }
        Ok(self)
    }
    pub fn finish(self) -> String {
        self.value
    }
}
pub fn text(row: &Row<'_>, name: &str) -> rusqlite::Result<String> {
    Ok(match row.get_ref(name)? {
        ValueRef::Null | ValueRef::Blob(_) => String::new(),
        ValueRef::Integer(n) => n.to_string(),
        ValueRef::Real(n) => n.to_string(),
        ValueRef::Text(bytes) => String::from_utf8_lossy(bytes).into_owned(),
    })
}

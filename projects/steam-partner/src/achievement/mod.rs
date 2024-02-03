use reqwest::{
    header::{HeaderMap, HeaderValue, ACCEPT, CONTENT_TYPE, COOKIE},
    Client, Response,
};

use crate::SteamPartner;
use std::{
    fmt::{Display, Write},
    str::FromStr,
};

#[derive(Clone, Debug)]
pub struct SteamAchievement {
    pub sid: u64,
    pub bid: u64,
    pub api: String,
    pub name: String,
    pub detail: String,
    pub hidden: bool,
    pub range: SteamAchievementTrace,
}

#[derive(Clone, Debug)]
pub enum SteamAchievementTrace {
    Nothing,
    Integer { key: String, min: i64, max: i64 },
    Decimal { key: String, min: f64, max: f64 },
}

impl SteamAchievement {
    pub fn make_body(&self, session_id: &str) -> Result<String, std::fmt::Error> {
        let mut out = format!("sessionid={session_id}");
        write!(out, "&statid={}", self.sid)?;
        write!(out, "&bitid={}", self.bid)?;
        write!(out, "&apiname={}", self.api)?;
        write!(out, "&displayname=%7B%22token%22%3A%22{}%22%7D%0A", self.name)?;
        write!(out, "&description=%7B%22token%22%3A%22{}%22%7D%0A", self.detail)?;
        write!(out, "&hidden={}", self.hidden)?;
        self.range.write_body(&mut out)?;
        Ok(out)
    }
    pub async fn request(&self, steam: &SteamPartner, app: u64) -> Result<Response, Box<dyn std::error::Error>> {
        let response = Client::new()
            .post(format!("https://partner.steamgames.com/apps/saveachievement/{app}"))
            .headers(steam.get_header()?)
            .body(self.make_body(&steam.session_id)?)
            .send()
            .await?;
        Ok(response)
    }
}

impl SteamAchievementTrace {
    fn write_body(&self, out: &mut String) -> Result<(), std::fmt::Error> {
        match self {
            Self::Nothing => write!(out, "&progressStat=-1")?,
            Self::Integer { key, min, max } => {
                write!(out, "&progressStat={key}")?;
                write!(out, "&progressMin={}", min)?;
                write!(out, "&progressMax={}", max)?;
            }
            Self::Decimal { key, min, max } => {
                write!(out, "&progressStat={key}")?;
                write!(out, "&progressMin={}", min)?;
                write!(out, "&progressMax={}", max)?;
            }
        }
        Ok(())
    }
}

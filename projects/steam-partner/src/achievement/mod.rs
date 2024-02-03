use reqwest::{
    Client, Response,
};
use crate::SteamPartner;
use std::{
    fmt::{Display, Write},
};

#[derive(Clone, Debug)]
pub struct SteamAchievement {
    pub kind: SteamAchievementKind,
    pub id: u64,
    pub api: String,
    pub name: String,
    pub detail: String,
    pub hidden: bool,
    // pub kind: SteamAchievementKind,
    pub tracer: SteamAchievementTrace,
}

#[derive(Copy, Clone, Debug)]
pub enum SteamAchievementKind {
    Custom(u64),
    Kill,
}

impl SteamAchievementKind {
    /// **WARNING**: This ID shares the ID used for statistics. If there is a conflict, all achievements will be deleted.
    pub fn statistic_id(&self) -> u64 {
        match self {
            Self::Custom(sid) => *sid,
            Self::Kill => 1,
        }
    }
}

#[derive(Clone, Debug)]
pub enum SteamAchievementTrace {
    Nothing,
    Integer { key: String, min: i64, max: i64 },
    Decimal { key: String, min: f64, max: f64 },
}

impl SteamAchievement {
    pub fn kill_monster(monster: u64, level: u8, count: u64) -> Self {
        assert!(0 < level && level < 10, "Level must be between 1 and 9");
        let letter = (level + b'A' - 1) as char;
        Self {
            kind: SteamAchievementKind::Kill,
            id: monster * 10 + level as u64,
            api: format!("K{}{}", monster, letter),
            name: format!("KILL_M{}{}", monster, letter),
            detail: format!("KILL_M{}{}_DETAIL", monster, letter),
            hidden: true,
            tracer: SteamAchievementTrace::Integer {
                key: format!("kill_m{}", monster),
                min: 0,
                max: count as i64,
            },
        }
    }
}

impl SteamAchievement {
    pub fn make_body(&self, session_id: &str) -> Result<String, std::fmt::Error> {
        let mut out = format!("sessionid={session_id}");
        write!(out, "&statid={}", self.kind.statistic_id())?;
        write!(out, "&bitid={}", self.id)?;
        write!(out, "&apiname={}", self.api)?;
        write!(out, "&displayname=%7B%22token%22%3A%22{}%22%7D%0A", self.name)?;
        write!(out, "&description=%7B%22token%22%3A%22{}%22%7D%0A", self.detail)?;
        write!(out, "&hidden={}", self.hidden)?;
        self.tracer.write_body(&mut out)?;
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

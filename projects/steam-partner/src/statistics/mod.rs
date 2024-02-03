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
pub struct SteamStatistic {
    /// **WARNING**: This ID shares the ID used for achievements. If there is a conflict, all achievements will be deleted.
    pub statistic_id: u64,
    pub name: String,
    pub display: String,
    pub aggregated: bool,
    pub monotonic_increase: bool,
    pub range: SteamStatisticsRange,
}

#[derive(Copy, Clone, Debug)]
pub enum SteamStatisticsRange {
    Integer { min: Option<i64>, max: Option<i64>, default: Option<i64>, delta: Option<i64> },
    Decimal { min: Option<f64>, max: Option<f64>, default: Option<f64>, delta: Option<f64> },
}

impl SteamStatistic {
    pub fn make_body(&self, session_id: &str) -> Result<String, std::fmt::Error> {
        let mut out = format!("sessionid={session_id}");
        write!(out, "&statid={}", self.statistic_id)?;
        write!(out, "&apiname={}", self.name)?;
        write!(out, "&displayname={}", self.display)?;
        write!(out, "&aggregated={}", self.aggregated)?;
        write!(out, "&incrementonly={}", self.monotonic_increase)?;
        self.range.write_body(&mut out)?;
        Ok(out)
    }
    pub async fn request(&self, steam: &SteamPartner, app: u64) -> Result<Response, Box<dyn std::error::Error>> {
        let client = Client::new();
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/x-www-form-urlencoded; charset=UTF-8"));
        headers.insert(COOKIE, steam.get_cookies()?);
        let response = client
            .post(format!("https://partner.steamgames.com/apps/savestat/{app}"))
            .headers(headers.clone())
            .body(self.make_body(&steam.session_id)?)
            .send()
            .await?;
        Ok(response)
    }
}

impl SteamStatisticsRange {
    fn write_body(&self, out: &mut String) -> Result<(), std::fmt::Error> {
        match self {
            Self::Integer { min, max, default, delta } => {
                write!(out, "&stattype=INT")?;
                if let Some(min) = min {
                    write!(out, "&min={}", min)?;
                }
                if let Some(max) = max {
                    write!(out, "&max={}", max)?;
                }
                if let Some(default) = default {
                    write!(out, "&default={}", default)?;
                }
                if let Some(delta) = delta {
                    write!(out, "&maxchange={}", delta)?;
                }
            }
            Self::Decimal { min, max, default, delta } => {
                write!(out, "&stattype=FLOAT")?;
                if let Some(min) = min {
                    write!(out, "&min={}", min)?;
                }
                if let Some(max) = max {
                    write!(out, "&max={}", max)?;
                }
                if let Some(default) = default {
                    write!(out, "&default={}", default)?;
                }
                if let Some(delta) = delta {
                    write!(out, "&maxchange={}", delta)?;
                }
            }
        }
        Ok(())
    }
}

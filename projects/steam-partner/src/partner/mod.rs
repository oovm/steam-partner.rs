use reqwest::header::{ACCEPT, CONTENT_TYPE, COOKIE, HeaderMap, HeaderValue, InvalidHeaderValue};
use std::{
    fmt::{Display, Formatter},
    str::FromStr,
};

#[derive(Clone, Debug)]
pub struct SteamPartner {
    pub session_id: String,
    pub login_secure: String,
    pub publisher: u32,
}

impl FromStr for SteamPartner {
    type Err = std::fmt::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut empty = SteamPartner { session_id: "".to_string(), login_secure: "".to_string(), publisher: 0 };
        for pair in s.split(';') {
            match pair.trim().split_once('=') {
                Some((key, value)) => match key {
                    "sessionid" => empty.session_id = value.to_string(),
                    "steamLoginSecure" => empty.login_secure = value.to_string(),
                    "requestedPrimaryPublisher" => match value.parse() {
                        Ok(v) => empty.publisher = v,
                        Err(_) => break,
                    },
                    _ => {}
                },
                None => break,
            };
        }
        if empty.publisher == 0 {
            return Err(std::fmt::Error);
        } else {
            Ok(empty)
        }
    }
}

impl SteamPartner {
    pub fn get_header(&self) -> Result<HeaderMap, InvalidHeaderValue> {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/x-www-form-urlencoded; charset=UTF-8"));
        headers.insert(COOKIE, self.get_cookies()?);
        Ok(headers)
    }
    pub fn get_cookies(&self) -> Result<HeaderValue, InvalidHeaderValue> {
        let s = format!(
            "sessionid={};requestedPrimaryPublisher={};steamLoginSecure={};",
            self.session_id, self.publisher, self.login_secure,
        );
        HeaderValue::from_str(&s)
    }
}

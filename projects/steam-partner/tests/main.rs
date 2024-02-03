use std::str::FromStr;
use steam_partner::{SteamAchievement, SteamAchievementTrace, SteamPartner, SteamStatistics, SteamStatisticsRange};

#[test]
fn ready() {
    println!("it works!")
}

#[tokio::test]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let partner = SteamPartner::from_str(include_str!("secret.key")).unwrap();
    let term = SteamStatistics {
        id: 2,
        name: format!("kill_normal"),
        display: format!("K0"),
        aggregated: true,
        monotonic_increase: true,
        range: SteamStatisticsRange::Integer { min: Some(0), max: None, default: Some(0), delta: Some(10000) },
    };
    let response = term.request(&partner, 2532540).await?;
    println!("Response: {:#?}", response.text().await?);
    Ok(())
}


#[tokio::test]
async fn main2() -> Result<(), Box<dyn std::error::Error>> {
    let partner = SteamPartner::from_str(include_str!("secret.key")).unwrap();
    let term = SteamAchievement {
        sid: 9,
        bid: 1061,
        api: "K6A".to_string(),
        name: format!("KILL_M{}_{}", 6, 1),
        detail: format!("KILL_M{}_{}_DETAIL", 6, 1),
        hidden: false,
        range: SteamAchievementTrace::Nothing,
    };
    let response = term.request(&partner, 2532540).await?;
    println!("Response: {:#?}", response.text().await?);
    Ok(())
}

use std::str::FromStr;
use steam_partner::{SteamPartner, SteamStatistics, SteamStatisticsRange};

#[test]
fn ready() {
    println!("it works!")
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let partner = SteamPartner::from_str(include_str!("secret.key")).unwrap();
    let term = SteamStatistics {
        id: 2,
        name: format!("kill_normal"),
        display: format!("K0"),
        aggregated: true,
        monotonic_increase: true,
        range: SteamStatisticsRange::Integer {
            min: Some(0),
            max: None,
            default: Some(0),
            delta: Some(10000),
        },
    };
    let response = term.request(&partner, 2532540).await?;
    println!("Response: {:#?}", response.text().await?);
    // let term = SteamStatistics {
    //     id: 2,
    //     name: format!("kill_elite"),
    //     display: format!("K0"),
    //     aggregated: true,
    //     monotonic_increase: true,
    //     range: SteamStatisticsRange::Integer {
    //         min: Some(0),
    //         max: None,
    //         default: Some(0),
    //         delta: Some(10000),
    //     },
    // };
    // term.request(&partner, 2532540).await?;
    // let term = SteamStatistics {
    //     id: 3,
    //     name: format!("kill_boss"),
    //     display: format!("K0"),
    //     aggregated: true,
    //     monotonic_increase: true,
    //     range: SteamStatisticsRange::Integer {
    //         min: Some(0),
    //         max: None,
    //         default: Some(0),
    //         delta: Some(100),
    //     },
    // };
    // term.request(&partner, 2532540).await?;

    Ok(())
}

use std::str::FromStr;
use steam_partner::{SteamAchievement, SteamPartner, SteamStatistic, SteamStatisticsRange};

#[test]
fn ready() {
    println!("it works!")
}

#[tokio::test]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let partner = SteamPartner::from_str(include_str!("secret.key")).unwrap();
    let term = SteamStatistic {
        statistic_id: 302,
        name: format!("all_success"),
        display: format!("A2"),
        aggregated: true,
        monotonic_increase: true,
        range: SteamStatisticsRange::Integer { min: Some(0), max: None, default: Some(0), delta: Some(10000) },
    };
    let response = term.request(&partner, 2532540).await?;
    println!("Response: {:#?}", response.text().await?);
    Ok(())
}


fn monster_achievement(monster: u64) -> [SteamAchievement; 3] {
    [
        SteamAchievement::kill_monster(monster, 1, 1),
        SteamAchievement::kill_monster(monster, 2, 100),
        SteamAchievement::kill_monster(monster, 3, 1000),
        // SteamAchievement::kill_monster(monster, 4, 10000),
    ]
}

#[tokio::test]
async fn main2() -> Result<(), Box<dyn std::error::Error>> {
    let partner = SteamPartner::from_str(include_str!("secret.key")).unwrap();
    for i in 20..=24 {
        for task in monster_achievement(i) {
            let response = task.request(&partner, 2532540).await?;
            println!("Response: {:#?}", response.text().await?);
        }
    }
    Ok(())
}


// #[test]
// fn test_vdf() -> Result<(), Box<dyn std::error::Error>> {
//     use serde::{Serialize, Deserialize};
//
//     #[derive(Serialize, Deserialize, Debug, PartialEq)]
//     struct lang {
//         english: HashMap<String, LocalizationTokens>,
//     }
//
//     #[derive(Serialize, Deserialize, Debug, PartialEq)]
//     struct LocalizationTokens {
//         tokens: HashMap<String, String>,
//     }
//
//     let vdf_data = include_str!("2532540_loc_all (1).vdf");
//
//     // assert_eq!(vdf_serde::to_string(&data)?, vdf_data);
//     vdf_serde::from_str::<lang>(vdf_data)?;
//     Ok(())
// }
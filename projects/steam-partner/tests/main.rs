use std::str::FromStr;
use steam_partner::{SteamAchievement, SteamAchievementTrace, SteamPartner, SteamStatistic, SteamStatisticsRange};

#[test]
fn ready() {
    println!("it works!")
}

#[tokio::test]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let partner = SteamPartner::from_str(include_str!("secret.key")).unwrap();
    let term = SteamStatistic {
        statistic_id: 2,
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


#[test]
fn test_vdf() {
    use serde::{Serialize, Deserialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Example {
        thing: String,
        other_thing: bool,
        more_stuff: Inner,
    }

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Inner {
        bonus_content: u8,
        coolness: f64,
    }

    let vdf_data = "\"Example\"
{
\t\"thing\"\t\"hello\"
\t\"other_thing\"\t\"1\"
\t\"more_stuff\"
\t{
\t\t\"bonus_content\"\t\"69\"
\t\t\"coolness\"\t\"420.1337\"
\t}
}";
    let data = Example {
        thing: "hello".to_string(),
        other_thing: true,
        more_stuff: Inner {
            bonus_content: 69,
            coolness: 420.1337,
        },
    };

    assert_eq!(vdf_serde::to_string(&data)?, vdf_data);
    assert_eq!(vdf_serde::from_str::<Example>(vdf_data)?, data);
}
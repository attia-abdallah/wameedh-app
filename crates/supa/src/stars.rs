//! P0.49 Give a star: the Person page's Points and stars tab (`public.person_stars`),
//! give 1 to 10 at once (`give_star`), take a giving back (`take_back_star`). What they
//! were for is for the log only (abdallah, 16 Dec): the tab shows how many, who and when;
//! the public profile shows how many (R151).

use serde::Deserialize;
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Points {
    pub checkins: u32,
    pub checkin_points: u32,
    pub tickets: u32,
    pub ticket_points: u32,
    pub volunteering: u32,
    pub volunteering_points: u32,
}

impl Points {
    pub fn total(&self) -> u32 {
        self.checkin_points + self.ticket_points + self.volunteering_points
    }
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Star {
    pub id: String,
    /// How many stars this giving carries (1 to 10).
    #[serde(default = "one")]
    pub count: u32,
    /// Who gave it, when they still have an account.
    #[serde(default)]
    pub by: Option<String>,
    /// As 2026-12-01.
    pub at: String,
}

/// The tab: points for the points power, stars for the stars and badges power.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PersonStars {
    #[serde(default)]
    pub points: Option<Points>,
    #[serde(default)]
    pub stars: Option<Vec<Star>>,
    /// May give and take back stars.
    #[serde(default)]
    pub gives: bool,
}

impl Supa {
    pub async fn person_stars(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<PersonStars, ErrorCode> {
        let v = self
            .rpc(session, "person_stars", json!({ "target": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn give_star(
        &self,
        session: &Session,
        person: &str,
        reason: &str,
        count: u32,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "give_star",
            json!({ "target": person, "reason": reason, "count": count }),
        )
        .await
        .map(|_| ())
    }

    pub async fn take_back_star(&self, session: &Session, star: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "take_back_star", json!({ "star": star }))
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_tab() {
        let s: PersonStars = serde_json::from_value(json!({
            "points": { "checkins": 41, "checkin_points": 205, "tickets": 6, "ticket_points": 90,
                        "volunteering": 3, "volunteering_points": 45 },
            "stars": [{ "id": "s1", "count": 3, "by": "Nour Hamidi", "at": "2026-12-01" },
                      { "id": "s2", "by": "Lina Kaci", "at": "2026-11-25" }],
            "gives": true
        }))
        .unwrap();
        assert_eq!(s.points.unwrap().total(), 340);
        let stars = s.stars.unwrap();
        assert_eq!((stars[0].count, stars[1].count), (3, 1));
        let none: PersonStars = serde_json::from_value(json!({ "gives": false })).unwrap();
        assert!(none.points.is_none() && none.stars.is_none());
    }
}

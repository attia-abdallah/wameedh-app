//! The app's only door to Supabase (decided 10 Dec 2026: `postgrest-rs`, and Supabase
//! Auth and Realtime through their own APIs, wrapped here).
//!
//! The project URL and the anon key are public by design (row-level security in the
//! database decides what each person may read or write). The service key never comes
//! near this crate: it lives only in the Vercel server functions.

pub mod account;
pub mod achievements;
pub mod activity;
pub mod applications;
pub mod audience;
pub mod auth;
pub mod availability;
pub mod badges;
pub mod calendar;
pub mod card;
pub mod certificates;
pub mod check_pages;
pub mod club;
pub mod coming;
pub mod components;
pub mod contacts;
pub mod door;
pub mod drive;
pub mod email_people;
pub mod feedback;
pub mod fonts;
pub mod given;
pub mod handover;
pub mod inactive;
pub mod inbox;
pub mod learning;
pub mod limits;
pub mod loans;
pub mod logistics;
pub mod media;
pub mod meetings;
pub mod members;
pub mod messages;
pub mod news;
pub mod notify;
pub mod papers;
pub mod people;
pub mod places;
pub mod profile;
pub mod projects;
pub mod recap;
pub mod recover;
pub mod reminders;
pub mod results;
pub mod schedule;
pub mod session_content;
pub mod stars;
pub mod stock_files;
pub mod tasks;
pub mod team;
pub mod text;
pub mod tickets;
pub mod timetables;
pub mod workshop_tasks;
pub mod workshops;

use postgrest::Postgrest;

/// Where the Supabase project lives. Filled at build time from the environment
/// (`WAMEEDH_SUPABASE_URL`, `WAMEEDH_SUPABASE_ANON_KEY`), never typed into the code.
#[derive(Debug, Clone)]
pub struct SupaConfig {
    pub url: String,
    pub anon_key: String,
}

impl SupaConfig {
    /// Reads the values baked in at build time. `None` when they were not set (for
    /// example a local build without a `.env`): the app then shows D-503 instead of
    /// calling a wrong address.
    pub fn from_build_env() -> Option<Self> {
        let url = option_env!("WAMEEDH_SUPABASE_URL")?
            .trim_end_matches('/')
            .to_string();
        let anon_key = option_env!("WAMEEDH_SUPABASE_ANON_KEY")?.to_string();
        (!url.is_empty() && !anon_key.is_empty()).then_some(Self { url, anon_key })
    }
}

/// What Me shows about the signed-in person (P0.17). `my_profile` reads the name and
/// username; `me` adds the level, the group and how many profile questions are left.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Profile {
    pub full_name: String,
    pub username: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    /// Profile questions not answered yet (Me's "profile not complete" card).
    #[serde(default)]
    pub left: u32,
}

/// One client per app run: the data client and the auth client share the config.
#[derive(Debug, Clone)]
pub struct Supa {
    config: SupaConfig,
    http: reqwest::Client,
}

impl Supa {
    pub fn new(config: SupaConfig) -> Self {
        Self {
            config,
            http: reqwest::Client::new(),
        }
    }

    pub fn config(&self) -> &SupaConfig {
        &self.config
    }

    /// Data access as the signed-in person (`access_token`) or as a visitor (`None`).
    /// Every query runs through row-level security.
    pub fn rest(&self, access_token: Option<&str>) -> Postgrest {
        let bearer = access_token.unwrap_or(&self.config.anon_key);
        Postgrest::new(format!("{}/rest/v1", self.config.url))
            .insert_header("apikey", &self.config.anon_key)
            .insert_header("Authorization", format!("Bearer {bearer}"))
    }

    /// The signed-in person's own profile (row-level security lets them read only it).
    pub async fn my_profile(&self, session: &auth::Session) -> Result<Profile, auth::AuthError> {
        let res = self
            .rest(Some(&session.access_token))
            .from("profiles")
            .select("full_name,username")
            .eq("id", &session.user.id)
            .single()
            .execute()
            .await
            .map_err(|_| auth::AuthError::Coded(wameedh_core::ErrorCode::D503))?;
        let failed = auth::AuthError::Coded(wameedh_core::ErrorCode::D500);
        if !res.status().is_success() {
            return Err(failed);
        }
        let body = res
            .text()
            .await
            .map_err(|_| auth::AuthError::Coded(wameedh_core::ErrorCode::D503))?;
        serde_json::from_str(&body).map_err(|_| failed)
    }

    pub fn auth(&self) -> auth::Auth<'_> {
        auth::Auth::new(&self.config, &self.http)
    }
}

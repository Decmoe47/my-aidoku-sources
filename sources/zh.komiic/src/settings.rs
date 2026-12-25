use aidoku::{
    BasicLoginHandler, NotificationHandler, Result,
    alloc::{String, format},
    imports::{
        defaults::{DefaultValue, defaults_get, defaults_set},
        net::Request,
    },
};
use serde_json::json;

use crate::{KomiicSource, helper};

const TOKEN_KEY: &str = "token";
const JUST_LOGGED_IN_KEY: &str = "justLoggedIn";

pub fn authorize(request: &mut Request) {
    if let Some(token) = defaults_get::<String>(TOKEN_KEY) {
        request.set_header("Authorization", &format!("Bearer {token}"));
    }
}

impl BasicLoginHandler for KomiicSource {
    fn handle_basic_login(&self, _key: String, username: String, password: String) -> Result<bool> {
        let json = helper::post_json(
            "/api/login",
            json!({ "email": username, "password": password }),
            false,
        )?;
        let Some(token) = json["token"].as_str().filter(|token| !token.is_empty()) else {
            return Ok(false);
        };
        defaults_set(TOKEN_KEY, DefaultValue::String(String::from(token)));
        defaults_set(JUST_LOGGED_IN_KEY, DefaultValue::Bool(true));
        defaults_set("cookie", DefaultValue::Null);
        Ok(true)
    }
}

impl NotificationHandler for KomiicSource {
    fn handle_notification(&self, notification: String) {
        if notification == "login" {
            if !defaults_get::<bool>(JUST_LOGGED_IN_KEY).unwrap_or(false) {
                defaults_set(TOKEN_KEY, DefaultValue::Null);
            }
            defaults_set(JUST_LOGGED_IN_KEY, DefaultValue::Null);
        }
    }
}

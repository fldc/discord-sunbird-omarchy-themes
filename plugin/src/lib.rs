use std::cell::RefCell;
use sunbird::plugin::{
    appearance::{Look, LookError, apply_theme},
    log::{Level, write},
    settings::{Kind, Spec, define},
};

const THEME: &str = "omarchy.theme.css";

thread_local! {
    // Dropping the handle releases the theme and stops Sunbird's file watcher.
    static ACTIVE: RefCell<Option<Look>> = const { RefCell::new(None) };
}

fn apply() {
    match apply_theme(THEME) {
        Ok(look) => ACTIVE.set(Some(look)),
        Err(LookError::NotOnThisPlatform) => {
            write(Level::Warn, "This Discord build cannot be themed.")
        }
        Err(LookError::Failed(reason)) => write(
            Level::Warn,
            &format!("Could not apply {THEME}. Run sunbird-omarchy-sync and retry. {reason}"),
        ),
    }
}

struct Omarchy;

#[sunbird_sdk::plugin(
    platform: "desktop",
    grants: [],
    description: "Sync Discord's colors with the active Omarchy theme",
    version: "1.0.0",
    author: "Omarchy Themes contributors",
)]
impl Plugin for Omarchy {
    async fn init() -> Result<(), String> {
        define(&[Spec {
            key: "reapply".into(),
            title: "Reapply Omarchy".into(),
            description: Some("Resume live sync after selecting a different Discord theme.".into()),
            kind: Kind::Button(None),
        }]);
        apply();
        Ok(())
    }

    async fn setting_pressed(key: String) {
        if key == "reapply" {
            apply();
        }
    }
}

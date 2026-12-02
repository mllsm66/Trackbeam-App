//! Everything that carries the app's name or identity lives here,
//! so a rename touches one file (plus tauri.conf.json and the icons).

pub const APP_NAME: &str = "Trackbeam";

/// Application ID from the Discord Developer Portal
/// (https://discord.com/developers/applications). Discord shows the
/// application's name in "Listening to <name>", so name it "Trackbeam".
/// Not a secret. Can be overridden at build time with TRACKBEAM_DISCORD_CLIENT_ID.
pub const DISCORD_CLIENT_ID: &str = match option_env!("TRACKBEAM_DISCORD_CLIENT_ID") {
    Some(id) => id,
    None => "1577535212030795927",
};

/// Name of the image uploaded under "Rich Presence → Art Assets"
/// in the Discord application (assets/discord-icon.png).
pub const DISCORD_ICON_KEY: &str = "trackbeam";

/// Wording follows Apple's identity guidelines ("on Apple Music").
pub const LISTEN_BUTTON_LABEL: &str = "Auf Apple Music anhören";

/// Storefront used for the cover and link lookup.
pub const STORE_COUNTRY: &str = "de";

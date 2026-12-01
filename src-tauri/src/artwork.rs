//! Finds cover art and the Apple Music link for a track via Apple's public
//! iTunes Search API. The cover is only linked (Discord loads it from Apple),
//! never downloaded or stored.

use serde_json::Value;

#[derive(Clone, Debug, Default)]
pub struct Lookup {
    pub artwork_url: Option<String>,
    pub track_url: Option<String>,
}

pub fn lookup(artist: &str, title: &str, album: &str, country: &str) -> Lookup {
    let term = format!("{artist} {title}");
    let response = ureq::get("https://itunes.apple.com/search")
        .query("term", &term)
        .query("entity", "song")
        .query("limit", "10")
        .query("country", country)
        .timeout(std::time::Duration::from_secs(5))
        .call();
    let Ok(response) = response else { return Lookup::default() };
    let Ok(json) = response.into_json::<Value>() else { return Lookup::default() };
    let results = json["results"].as_array().cloned().unwrap_or_default();

    let same = |a: &Value, b: &str| a.as_str().is_some_and(|s| s.eq_ignore_ascii_case(b));
    let best = results
        .iter()
        .find(|r| same(&r["trackName"], title) && same(&r["collectionName"], album))
        .or_else(|| results.iter().find(|r| same(&r["trackName"], title)))
        .or_else(|| results.first());
    let Some(best) = best else { return Lookup::default() };

    Lookup {
        artwork_url: best["artworkUrl100"]
            .as_str()
            .map(|u| u.replace("100x100bb", "512x512bb")),
        track_url: best["trackViewUrl"].as_str().map(str::to_string),
    }
}

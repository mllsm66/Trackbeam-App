//! Reads what the Apple Music app is playing, using only public OS interfaces:
//! macOS: the Music app's AppleScript dictionary (via osascript).
//! Windows: System Media Transport Controls (GlobalSystemMediaTransportControls).

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_s: f64,
    pub position_s: f64,
    pub playing: bool,
}

#[cfg(target_os = "macos")]
pub fn now_playing() -> Option<Track> {
    // `is running` does not launch the Music app.
    const SCRIPT: &str = r#"
if application "Music" is running then
  tell application "Music"
    if player state is stopped then return ""
    set t to current track
    return (player state as text) & tab & (name of t) & tab & (artist of t) & tab & (album of t) & tab & (duration of t as text) & tab & (player position as text)
  end tell
end if
return ""
"#;
    let out = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", SCRIPT])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_osascript(&String::from_utf8_lossy(&out.stdout))
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse_osascript(s: &str) -> Option<Track> {
    let f: Vec<&str> = s.trim_end_matches(['\n', '\r']).split('\t').collect();
    if f.len() < 6 {
        return None;
    }
    // Numbers can come back with a decimal comma on some locales.
    let num = |v: &str| v.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
    Some(Track {
        playing: f[0] == "playing",
        title: f[1].to_string(),
        artist: f[2].to_string(),
        album: f[3].to_string(),
        duration_s: num(f[4]),
        position_s: num(f[5]),
    })
}

#[cfg(windows)]
pub fn init_thread() {
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
}

#[cfg(not(windows))]
pub fn init_thread() {}

#[cfg(windows)]
pub fn now_playing() -> Option<Track> {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };

    let manager = Manager::RequestAsync().ok()?.get().ok()?;
    let sessions = manager.GetSessions().ok()?;
    for session in sessions {
        let app_id = session.SourceAppUserModelId().ok()?.to_string();
        if !app_id.to_lowercase().contains("applemusic") {
            continue;
        }
        let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
        let info = session.GetPlaybackInfo().ok()?;
        let timeline = session.GetTimelineProperties().ok()?;

        let title = props.Title().ok()?.to_string();
        if title.is_empty() {
            return None;
        }
        let mut artist = props.Artist().ok()?.to_string();
        let mut album = props.AlbumTitle().ok()?.to_string();
        // Apple Music for Windows reports "Artist — Album" in the artist field.
        if album.is_empty() {
            if let Some((a, b)) = artist.split_once(" — ") {
                (artist, album) = (a.to_string(), b.to_string());
            }
        }
        let secs = |t: windows::Foundation::TimeSpan| t.Duration as f64 / 10_000_000.0;
        let start = timeline.StartTime().map(secs).unwrap_or(0.0);
        return Some(Track {
            playing: info.PlaybackStatus().ok()? == Status::Playing,
            title,
            artist,
            album,
            duration_s: timeline.EndTime().map(secs).unwrap_or(0.0) - start,
            position_s: timeline.Position().map(secs).unwrap_or(0.0) - start,
        });
    }
    None
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn now_playing() -> Option<Track> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_osascript_output() {
        let t = parse_osascript("playing\tSong\tArtist\tAlbum\t201,5\t12.25\n").unwrap();
        assert!(t.playing);
        assert_eq!(t.title, "Song");
        assert_eq!(t.duration_s, 201.5);
        assert_eq!(t.position_s, 12.25);
        assert!(parse_osascript("").is_none());
        assert!(!parse_osascript("paused\ta\tb\tc\t1\t0").unwrap().playing);
    }
}

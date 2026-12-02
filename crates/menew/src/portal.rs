//! The screenshot portal (`org.freedesktop.portal.Screenshot`): the system takes the picture, Menew only asks.
//! With `interactive` the system shows its own picker for an area, a window or the whole screen; without it the
//! whole screen is taken. Menew never reads the framebuffer or the X11 root window.

use menew_core::sys::Desktop;
use std::path::PathBuf;
use tracing::info;

async fn request(interactive: bool) -> Result<Option<PathBuf>, String> {
    use ashpd::desktop::screenshot::Screenshot;
    let request = Screenshot::request().interactive(interactive).modal(true).send().await.map_err(|e| e.to_string())?;
    match request.response() {
        Ok(shot) => match menew_core::capture::uri_to_path(shot.uri().as_str()) {
            Some(path) => Ok(Some(path)),
            None => Err(format!("the portal gave an address that is not a file: {}", shot.uri())),
        },
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// The file the system wrote, `None` when the user cancelled, or why it failed (no portal, refused...).
///
/// GNOME asks for a "screenshot" permission in a system dialog the first time and only shows that dialog to the
/// app in front. Menew is a background daemon (a shortcut, the tray, the palette that is closing), so GNOME answers
/// "Other" to a silent capture and nothing is ever saved. The system picker never asks for that permission, and it
/// is also how the Mac lets people choose between an area, a window and the whole screen; on GNOME every capture
/// goes through it. Elsewhere a silent capture is tried first and the picker is the fallback.
pub async fn screenshot(interactive: bool) -> Result<Option<PathBuf>, String> {
    let interactive = wants_picker(interactive, Desktop::detect());
    match request(interactive).await {
        Err(e) if !interactive => {
            info!("Screenshot refused without the picker ({}); asking the system picker", e);
            request(true).await
        }
        other => other,
    }
}

/// Whether the request must go through the system picker.
fn wants_picker(interactive: bool, desktop: Desktop) -> bool {
    interactive || desktop == Desktop::Gnome
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gnome_always_uses_the_picker() {
        assert!(wants_picker(false, Desktop::Gnome));
        assert!(wants_picker(true, Desktop::Gnome));
    }

    #[test]
    fn other_desktops_keep_a_silent_capture() {
        assert!(!wants_picker(false, Desktop::Kde));
        assert!(!wants_picker(false, Desktop::Other));
        assert!(wants_picker(true, Desktop::Kde));
    }
}

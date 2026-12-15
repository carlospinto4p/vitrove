//! The tray icon, drawn with ksni (the freedesktop StatusNotifierItem
//! protocol KDE's tray speaks). Tauri's own tray sends no clicks on Linux,
//! so a left click there could only open a menu. Here a left click opens or
//! hides the popup, and a right click opens a menu.

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip};
use tauri::AppHandle;

use crate::history::Point;
use crate::{log, window};

pub struct Tray {
    app: AppHandle,
    tip: String,
}

impl Tray {
    pub fn set_tip(&mut self, tip: String) {
        self.tip = tip;
    }
}

/// An icon from the PNG files in `icons/`, in the ARGB order the protocol
/// wants (`Image::rgba` gives RGBA).
fn icon(png: &[u8]) -> Option<Icon> {
    let img = tauri::image::Image::from_bytes(png).ok()?;
    let mut data = img.rgba().to_vec();
    for px in data.chunks_exact_mut(4) {
        px.rotate_right(1);
    }
    Some(Icon {
        width: img.width() as i32,
        height: img.height() as i32,
        data,
    })
}

/// The tooltip's text for a reading.
pub fn tip(p: &Point, mem_total: u64) -> String {
    let mem = if mem_total == 0 {
        0.0
    } else {
        p.mem as f64 * 100.0 / mem_total as f64
    };
    let mut s = format!("CPU {:.0}% · Memory {mem:.0}%", p.cpu);
    if let Some(g) = p.gpu {
        s.push_str(&format!(" · GPU {g}%"));
    }
    s
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "vitrove".into()
    }

    fn title(&self) -> String {
        "Vitrove".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        [
            &include_bytes!("../icons/32x32.png")[..],
            &include_bytes!("../icons/64x64.png")[..],
        ]
        .into_iter()
        .filter_map(icon)
        .collect()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "Vitrove".into(),
            description: self.tip.clone(),
            ..Default::default()
        }
    }

    fn activate(&mut self, x: i32, y: i32) {
        window::toggle(&self.app, (x, y));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Show Vitrove".into(),
                // A menu click sends no point: open where the tray icon was
                // last clicked.
                activate: Box::new(|t: &mut Self| window::show(&t.app)),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|t: &mut Self| t.app.exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Put the icon in the tray. `None` when there is no tray to put it in;
/// the app then opens its popup, so it can still be used and quit.
pub fn start(app: &AppHandle) -> Option<Handle<Tray>> {
    let tray = Tray {
        app: app.clone(),
        tip: String::new(),
    };
    match tray.spawn() {
        Ok(h) => Some(h),
        Err(e) => {
            log::warn(&format!("could not add the tray icon: {e}"));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(cpu: f32, mem: u64, gpu: Option<u32>) -> Point {
        Point {
            t: 0,
            cpu,
            mem,
            read: 0,
            write: 0,
            disk_busy: 0.0,
            gpu,
            gpu_mem: None,
        }
    }

    #[test]
    fn tip_rounds_and_shows_the_gpu_when_there_is_one() {
        assert_eq!(
            tip(&point(12.4, 25, Some(3)), 100),
            "CPU 12% · Memory 25% · GPU 3%"
        );
        assert_eq!(tip(&point(99.6, 0, None), 0), "CPU 100% · Memory 0%");
    }

    #[test]
    fn the_bundled_icons_load() {
        let i = icon(include_bytes!("../icons/32x32.png")).expect("icon");
        assert_eq!((i.width, i.height), (32, 32));
        assert_eq!(i.data.len(), 32 * 32 * 4);
        let i = icon(include_bytes!("../icons/64x64.png")).expect("icon");
        assert_eq!((i.width, i.height), (64, 64));
        assert_eq!(i.data.len(), 64 * 64 * 4);
    }
}

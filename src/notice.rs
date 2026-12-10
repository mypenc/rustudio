//! The "unofficial project" notice shown when rustudio starts.
//!
//! A modal that stays until the person clicks "I understand". That is
//! remembered in the state folder, so it only appears the first time
//! rustudio starts; raising `VERSION` (when the wording changes) shows it
//! once more. It is drawn before the start page / setup screen, so it is the
//! first thing on screen. Harness runs (`--screenshot`, `--self-test`,
//! `--bench`, UI shots) never show it, so scripted input is not blocked.

use egui::RichText;

/// Raise this when the text below changes, so everyone sees it again.
pub const VERSION: u32 = 1;

const TITLE: &str = "Important notice";

const PARAGRAPHS: &[&str] = &[
    "rustudio is an unofficial, independent project. It is not made, \
     endorsed, sponsored or supported by Roblox Corporation, and it is not \
     affiliated with Roblox Corporation in any way.",
    "\"Roblox\" and \"Roblox Studio\" are trademarks of Roblox Corporation, \
     and all rights to them belong to Roblox Corporation. All other product \
     names, logos and brands mentioned are the property of their respective \
     owners and are used for identification only.",
    "rustudio does not include Roblox Studio or its content. Studio's \
     built-in content is downloaded from Roblox's own servers onto your \
     computer, and any sign-in, place or asset you use through rustudio is \
     subject to Roblox's Terms of Use and other policies. You are \
     responsible for making sure your use complies with them.",
    "This software is provided \"as is\", without warranty of any kind. You \
     use it at your own risk. The authors are not responsible for any loss, \
     damage or account action that results from using it.",
    "For the official Roblox Studio, go to roblox.com.",
];

pub struct Notice {
    open: bool,
}

impl Default for Notice {
    fn default() -> Self {
        Notice { open: acknowledged() < VERSION }
    }
}

const KEY: &str = "rustudio_notice_ack";

#[cfg(not(target_arch = "wasm32"))]
fn path() -> std::path::PathBuf {
    rustudio_core::paths::state().join("rustudio").join("notice_ack")
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
}

/// The notice version the person last accepted (0: none).
fn acknowledged() -> u32 {
    #[cfg(target_arch = "wasm32")]
    let text = storage().and_then(|s| s.get_item(KEY).ok().flatten());
    #[cfg(not(target_arch = "wasm32"))]
    let text = std::fs::read_to_string(path()).ok();
    text.and_then(|t| t.trim().parse().ok()).unwrap_or(0)
}

/// Remembers it (a file in the state folder; `localStorage` on the web).
fn remember() {
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = storage() {
        let _ = s.set_item(KEY, &VERSION.to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let p = path();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, VERSION.to_string());
    }
}

impl Notice {
    /// Draws the modal while it is open. `harness`: a scripted run.
    pub fn ui(&mut self, ctx: &egui::Context, harness: bool) {
        if !self.open {
            return;
        }
        if harness {
            self.open = false;
            return;
        }
        let mut close = false;
        // Scale to the window: the width follows the screen and the text
        // scrolls inside, so the title and the button always stay visible.
        let screen = ctx.content_rect();
        let width = (screen.width() - 48.0).clamp(200.0, 460.0);
        let scroll_h = (screen.height() - 190.0).clamp(60.0, 360.0);
        egui::Modal::new(egui::Id::new("unofficial_notice")).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(TITLE).strong().size(18.0));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(scroll_h).auto_shrink([false, true]).show(
                ui,
                |ui| {
                    for p in PARAGRAPHS {
                        ui.label(*p);
                        ui.add_space(6.0);
                    }
                },
            );
            ui.separator();
            ui.vertical_centered(|ui| {
                if ui.button("I understand").clicked() {
                    close = true;
                }
            });
        });
        if close {
            remember();
            self.open = false;
        }
    }
}

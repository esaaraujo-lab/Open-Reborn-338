//! The single error banner (queue item 3, 13/12/2026): every error the app
//! reports appears in a non-modal banner at the top, in English, with the cause
//! visible and the Copy and Close actions. It replaces the standalone's error
//! modal (task-130) and the modal vs. status-line inconsistency:
//! a one-off action error (`App::fail`) and an error that can repeat
//! (`App::notify`) go to the same banner, in the same queue. The banner does not
//! block the panel, menu, shortcuts or windows, does not steal focus and does not
//! vanish on its own: it stays until Close, and the next in the queue appears. What was
//! done (`App::status`) stays on the status line.
//!
//! The same design serves Live PA (`draw_banner`): standalone, web and
//! plugin use the `App` from here; Live PA draws its banner with this
//! function. A fatal error (panic, a window that does not open) has no frame for a
//! banner and follows its own path (`crash`, web page), also in English.

use egui::{
    self, Align, Context, Frame, Id, Label, Layout, Margin, Order, RichText, Sense, Stroke, Ui,
};

use crate::app::App;
use crate::menu::MENU_H;
use crate::palette::{AMBER, INK, INK_DIM, SLATE_DARK};

/// The banner title.
pub const TITLE: &str = "Error";
/// The button that closes the banner (the next error in the queue appears).
pub const CLOSE: &str = "Close";
/// The button that copies the whole message (the banner stays).
pub const COPY: &str = "Copy";
/// Approximate height of the FLOATING banner (overlay over the skin,
/// reserving no strip and never moving the fit: `app::rack_areas`, Elton 14/12).
pub const BANNER_H: f32 = 128.0;

/// Where the banner was drawn and what was clicked in it.
#[derive(Default)]
pub struct BannerOutcome {
    /// The whole banner's rectangle.
    pub rect: Option<egui::Rect>,
    /// Where the Close button was drawn.
    pub close: Option<egui::Rect>,
    /// Where the Copy button was drawn.
    pub copy: Option<egui::Rect>,
    /// Where the message text was drawn.
    pub text: Option<egui::Rect>,
}

/// Draws the banner inside `ui` (the full width of the given space): title,
/// cause (scrolls if long), how many wait in the queue and the
/// Copy/Close actions. FLOATING and click-through (14/12): outside the
/// buttons clicks pass through to the skin below. Over Copy/Close sits an
/// interactive overlay the exact size of the button
/// ([`consume_banner_buttons`]), so a click/drag on them is consumed and
/// does NOT trigger the covered control (audit 20/12, B3) — the banner
/// area itself stays non-interactive, or it would block the whole panel
/// below. The action is checked in [`banner_click`].
pub fn draw_banner(ui: &mut Ui, message: &str, queued: usize) -> BannerOutcome {
    // click-through: no widget here feels a click (see overlay)
    ui.style_mut().interaction.selectable_labels = false;
    let mut out = BannerOutcome::default();
    let frame = Frame::new()
        .fill(SLATE_DARK)
        .stroke(Stroke::new(1.0, AMBER))
        .inner_margin(Margin::same(10))
        .corner_radius(3.0);
    let shown = frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(TITLE).color(AMBER).strong().size(15.0));
            if queued > 0 {
                ui.label(
                    RichText::new(format!(
                        "+{queued} {} in the queue",
                        if queued == 1 { "error" } else { "errors" }
                    ))
                    .color(INK_DIM)
                    .small(),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = ui.add(
                    egui::Button::new(CLOSE)
                        .min_size(egui::vec2(72.0, 0.0))
                        .sense(Sense::hover()),
                );
                out.close = Some(r.rect);
                let c = ui.add(
                    egui::Button::new(COPY)
                        .min_size(egui::vec2(72.0, 0.0))
                        .sense(Sense::hover()),
                );
                out.copy = Some(c.rect);
            });
        });
        ui.add_space(4.0);
        // selectable: the text can be copied; a long list scrolls instead
        // of growing past the window
        let max_h = 48.0;
        egui::ScrollArea::vertical()
            .max_height(max_h)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let r = ui.add(
                    Label::new(RichText::new(message).color(INK))
                        .wrap()
                        .selectable(false),
                );
                out.text = Some(r.rect);
            });
    });
    out.rect = Some(shown.response.rect);
    out
}

/// Clicks on the click-through banner's buttons: Copy copies the
/// whole message (the banner stays), Close returns `true`. Any
/// other click passes through to the skin under the overlay.
pub fn banner_click(ctx: &Context, outcome: &BannerOutcome, message: &str) -> bool {
    let (clicked, pos) = ctx.input(|i| {
        (
            i.pointer.any_click(),
            i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()),
        )
    });
    if let Some(p) = pos {
        if outcome.close.is_some_and(|r| r.contains(p))
            || outcome.copy.is_some_and(|r| r.contains(p))
        {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if clicked {
            if outcome.copy.is_some_and(|r| r.contains(p)) {
                ctx.copy_text(message.to_owned());
            }
            return outcome.close.is_some_and(|r| r.contains(p));
        }
    }
    false
}

/// Interactive overlay only over Copy/Close (B3): a `click_and_drag`
/// widget the exact size of each button, in the Middle layer, so the
/// click/drag on the button is consumed and does not trigger the skin
/// control below. Outside the buttons nothing changes: the banner
/// stays click-through. `salt` separates surfaces in the same context
/// (standalone/plugin vs Live PA).
pub fn consume_banner_buttons(ctx: &Context, outcome: &BannerOutcome, salt: &str) {
    for (name, rect) in [("copy", outcome.copy), ("close", outcome.close)] {
        if let Some(rect) = rect {
            egui::Area::new(Id::unique(("orb_banner_button", salt, name)))
                .order(Order::Middle)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
                });
        }
    }
}

impl App {
    /// Where the Close button was last drawn (for tests).
    pub fn error_close_rect(&self) -> Option<egui::Rect> {
        self.error_close
    }

    /// Where the message text was last drawn (for tests).
    pub fn error_text_rect(&self) -> Option<egui::Rect> {
        self.error_text
    }

    /// Where the Copy button was last drawn (for tests).
    pub fn error_copy_rect(&self) -> Option<egui::Rect> {
        self.error_copy
    }

    /// Where the whole banner was last drawn (for tests).
    pub fn error_banner_rect(&self) -> Option<egui::Rect> {
        self.error_banner
    }

    /// Reports an error: it appears in the banner once the earlier ones are
    /// closed. It is the error of a one-off action the user asked for (Open,
    /// Save, mod choice, Refresh list, the startup song).
    /// A message already in the banner or the queue does not enter again.
    pub fn fail(&mut self, message: impl Into<String>) {
        let message = message.into();
        // inside an action (`App::action`) the errors gather into a single banner
        if let Some(batch) = &mut self.batch {
            batch.push(message);
        } else if !self.errors.contains(&message) {
            self.errors.push_back(message);
        }
    }

    /// Runs an action the user asked for. Its errors, however many,
    /// become a single banner when it ends ([`App::fail_many`]): an
    /// Open with a missing mod and a refused load is one banner, not two.
    /// An action inside an action is part of the outer one.
    pub fn action<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        if self.batch.is_some() {
            return f(self);
        }
        self.batch = Some(Vec::new());
        let r = f(self);
        let batch = self.batch.take().unwrap_or_default();
        self.fail_many(batch);
        r
    }

    /// An action's errors, in a single banner: the distinct messages, one
    /// per line, each with how many times it came when it was more than once.
    pub fn fail_many(&mut self, messages: impl IntoIterator<Item = String>) {
        let mut counted: Vec<(String, usize)> = Vec::new();
        for m in messages {
            match counted.iter_mut().find(|(k, _)| *k == m) {
                Some((_, n)) => *n += 1,
                None => counted.push((m, 1)),
            }
        }
        let lines: Vec<String> = counted
            .into_iter()
            .map(|(m, n)| if n > 1 { format!("{m} ({n} times)") } else { m })
            .collect();
        if !lines.is_empty() {
            self.fail(lines.join("\n"));
        }
    }

    /// An error that can repeat or come in the background (audio output
    /// failing): the same banner, never the status line. One notice per
    /// `kind`, updated in place with "(repeated N times)" so it does not
    /// stack; if the user already closed it, it comes back with the count.
    pub fn notify(&mut self, kind: &str, message: impl Into<String>) {
        let message = message.into();
        let (n, shown) = self
            .notified
            .entry(kind.to_owned())
            .or_insert((0, String::new()));
        *n += 1;
        let text = if *n > 1 {
            format!("{message} (repeated {n} times)")
        } else {
            message
        };
        if let Some(slot) = self.errors.iter_mut().find(|e| *e == shown) {
            *slot = text.clone();
        } else if !self.errors.contains(&text) {
            self.errors.push_back(text.clone());
        }
        *shown = text;
    }

    /// The error the banner shows now (the oldest not closed).
    pub fn error(&self) -> Option<&str> {
        self.errors.front().map(String::as_str)
    }

    /// Whether the banner is visible. It blocks no input at all.
    pub fn error_open(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Closes the banner (Close): the next error, if any, appears.
    pub fn dismiss_error(&mut self) {
        self.errors.pop_front();
        self.clear_rects();
    }

    fn clear_rects(&mut self) {
        self.error_close = None;
        self.error_banner = None;
        self.error_copy = None;
        self.error_text = None;
    }

    /// Draws the banner at the top (below the menu bar, when there is one),
    /// above the panel but below dropdowns (Foreground) and without covering
    /// windows (Middle: a window rises when interacted with); no backdrop,
    /// no stealing focus, no swallowing keys. It closes only on Close.
    pub fn error_banner_ui(&mut self, ctx: &Context) {
        let Some(message) = self.error().map(str::to_owned) else {
            self.clear_rects();
            return;
        };
        let queued = self.errors.len() - 1;
        let content = ctx.content_rect();
        let top = content.min.y + if self.menu { MENU_H } else { 0.0 } + 8.0;
        // contained on screen even when narrow: no 120 floor (B4)
        let width = (content.width() - 24.0).clamp(40.0, content.width().max(40.0));
        let area = egui::Area::new(Id::unique("orb_error_banner"))
            .order(Order::Middle)
            .fixed_pos(egui::pos2(content.min.x + 12.0, top))
            .interactable(false);
        let mut outcome = BannerOutcome::default();
        area.show(ctx, |ui| {
            ui.set_width(width);
            outcome = draw_banner(ui, &message, queued);
        });
        self.error_banner = outcome.rect;
        self.error_close = outcome.close;
        self.error_copy = outcome.copy;
        self.error_text = outcome.text;
        // Ctrl/Cmd+C with the banner open copies the whole message
        // (the click-through overlay has no drag selection)
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
            ctx.copy_text(message.clone());
        }
        consume_banner_buttons(ctx, &outcome, "app");
        if banner_click(ctx, &outcome, &message) {
            self.dismiss_error();
        }
    }
}

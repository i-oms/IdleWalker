//! The presentation layer: the winit event loop, the frame pump, the sprite windows,
//! the tray menu, the cards and the dialogs. What happens each frame is the
//! `Session`'s business; this crate shows it, and turns clicks into its commands. It
//! never names an OS service: they all arrive as ports from the composition root.
// Style lints only: the painters take their geometry as plain arguments, and the index
// loops mirror the rows they draw. Compiler warnings are not silenced.
#![allow(
    clippy::too_many_arguments,
    clippy::new_without_default,
    clippy::needless_range_loop
)]
pub mod dialogs;
pub mod gfx;
pub mod menu_panel;
pub mod overlays;
pub mod posh_dialog;
pub mod remote;
pub mod tray;
pub mod update;

pub(crate) mod prelude {
    pub use idlewalker_rendering::prelude::*;
}

use crate::prelude::*;
use dialogs::{
    BrainDialog, BrightnessPanel, ColourDialog, ColourOf, Dialog, Kind, MacroDeleteDialog,
    MacroNameDialog, Outcome, TrayPlace, UpdateDialog,
};
use gfx::Font;
use idlewalker_application::{
    Brains, BrightnessInfo, Desktop, Indicator, Journal, Macros, Posh, Screen, Session, Telegram,
    UpdateState, Updates,
};
use overlays::{AboutToast, ClickHighlight, CornerRipple, DisplayBadges, FindCursor};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tray::Tray;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

pub enum UserEvent {
    Tick,
    Menu(String),
    TrayLeftClick,
    Brightness(Vec<BrightnessInfo>),
    /// The answer of an update check; `asked` when the person started it from the menu.
    UpdateChecked {
        state: UpdateState,
        asked: bool,
    },
    /// A terminal prompt task has finished.
    Posh(Box<idlewalker_application::posh::Done>),
    /// The paired Telegram chat said or pressed something; what to say back goes to the
    /// sender, which the remote's worker is waiting on.
    Remote(
        idlewalker_application::telegram::Update,
        std::sync::mpsc::Sender<Vec<idlewalker_application::telegram::Call>>,
    ),
}

/// What the dialogs use besides the cast.
#[derive(Clone)]
pub struct Services {
    pub desktop: Arc<dyn Desktop>,
    pub brains: Brains,
    pub updates: Updates,
    pub posh: Posh,
    pub telegram: Telegram,
    pub macros: Macros,
}

/// Everything the presentation layer is handed by the composition root.
pub struct Wiring {
    /// Builds the session; runs once the event loop exists, so the OS is ready for it.
    pub session: Box<dyn FnOnce() -> Session>,
    pub sprites: SpriteFactory,
    /// Sprite windows that screen captures include, for the click highlight.
    pub pointer_sprites: SpriteFactory,
    pub updates: Updates,
    /// The terminal prompt use case.
    pub posh: Posh,
    /// The Telegram remote use case.
    pub telegram: Telegram,
    /// The mouse macros use case.
    pub macros: Macros,
    /// Whether the remote may listen to Telegram at all; off for test runs.
    pub listen_to_telegram: bool,
    /// For trouble before the session exists.
    pub journal: Arc<dyn Journal>,
    /// Runs first on each painter thread.
    pub on_painter_start: fn(),
    /// Background update checks; off for test runs.
    pub check_for_updates: bool,
    /// Menu items to fire at start-up, so a test can drive the menu.
    pub test_menu: Vec<String>,
}

// ---- The frame pump ----------------------------------------------------------------------

const WATCH_INTERVAL_MS: u64 = 30;
/// The idle poll while nothing needs watching closely: the cursor is at rest, no window
/// of ours is open and nothing follows the buttons or the keys.
const RESTING_INTERVAL_MS: u64 = 200;
/// How long after the cursor last moved the idle poll stays quick: longer than the
/// longest hot-corner dwell, so a corner is always timed at the quick rate.
const WATCH_AFTER_MOVE_SECS: f64 = 2.0;
const MIN_TICK_MS: f64 = 9.0;
const HALF_RATE_MIN_TICK_MS: f64 = 20.0;
const MAX_FLUSHES_PER_TICK: i32 = 8;
const CLOCK_TICK_MS: f64 = 16.0;

#[derive(Default)]
struct PumpState {
    animating: AtomicBool,
    /// Nothing to animate and nothing to watch closely: the idle poll may slow down.
    resting: AtomicBool,
    half_rate: AtomicBool,
    stopping: AtomicBool,
    pending: AtomicBool,
}

/// One tick per screen refresh while animating (never faster than about 100 Hz), a lazy
/// poll while idle: it also drives the hot corners, so it samples well within the
/// shortest dwell, and slows further only while the cursor rests and nothing else needs
/// watching. Where there is no compositor wait, it paces by the clock.
fn spawn_pump(state: Arc<PumpState>, proxy: EventLoopProxy<UserEvent>, desktop: Arc<dyn Desktop>) {
    let _ = std::thread::Builder::new()
        .name("IdleWalker frame pump".into())
        .spawn(move || {
            while !state.stopping.load(Ordering::Relaxed) {
                if state.animating.load(Ordering::Relaxed) {
                    let frame = Instant::now();
                    let half = state.half_rate.load(Ordering::Relaxed);
                    let min_ms = if half {
                        HALF_RATE_MIN_TICK_MS
                    } else {
                        MIN_TICK_MS
                    };
                    let mut paced = false;
                    for _ in 0..MAX_FLUSHES_PER_TICK {
                        if !desktop.wait_vblank() {
                            break;
                        }
                        paced = true;
                        if frame.elapsed().as_secs_f64() * 1000.0 >= min_ms {
                            break;
                        }
                    }
                    if !paced || frame.elapsed().as_secs_f64() * 1000.0 < 3.0 {
                        let ms = if half {
                            HALF_RATE_MIN_TICK_MS * 1.6
                        } else {
                            CLOCK_TICK_MS
                        };
                        std::thread::sleep(Duration::from_secs_f64(ms / 1000.0));
                    }
                } else {
                    desktop.pacing_idle();
                    let ms = if state.resting.load(Ordering::Relaxed) {
                        RESTING_INTERVAL_MS
                    } else {
                        WATCH_INTERVAL_MS
                    };
                    std::thread::sleep(Duration::from_millis(ms));
                }
                // Never queue a second tick while one is waiting.
                if state.pending.swap(true, Ordering::AcqRel) {
                    continue;
                }
                if proxy.send_event(UserEvent::Tick).is_err() {
                    return;
                }
            }
        });
}

// ---- The app ---------------------------------------------------------------------------------------

struct View {
    renderer: FrameRenderer,
    window: Box<dyn SpriteSink>,
}

struct App {
    proxy: EventLoopProxy<UserEvent>,
    pump: Arc<PumpState>,
    session: Session,
    services: Services,
    macros: Macros,
    sprites: SpriteFactory,
    pointer_sprites: SpriteFactory,
    on_painter_start: fn(),
    check_for_updates: bool,
    listen_to_telegram: bool,
    test_menu: Vec<String>,
    ripple: Option<CornerRipple>,
    /// There only while "Highlight mouse clicks" is ticked.
    highlight: Option<ClickHighlight>,
    /// There only while "Find cursor" is ticked.
    finder: Option<FindCursor>,
    clock: Instant,
    views: Vec<View>,
    tray: Option<Tray>,
    paint: RenderThread,
    font: Font,
    last_tick: f64,
    /// Until when the idle poll stays quick, the cursor having moved.
    watch_until: f64,
    next_topmost: f64,
    next_dialog_refresh: f64,
    paint_every: i32,
    tick: i32,
    load_since: f64,
    load_paint_ms: f64,
    /// The smoothed paint demand, in cores; negative until the first reading.
    load_demand: f64,
    /// Since when the demand would fit a higher draw rate comfortably.
    rate_room_since: Option<f64>,
    about: Option<AboutToast>,
    dialogs: HashMap<WindowId, Dialog>,
    brightness_closed: Option<Instant>,
    menu_closed: Option<Instant>,
    started: bool,
}

impl App {
    fn new(proxy: EventLoopProxy<UserEvent>, wiring: Wiring) -> Self {
        let session = (wiring.session)();
        let services = Services {
            desktop: session.desktop().clone(),
            brains: session.brains().clone(),
            updates: wiring.updates,
            posh: wiring.posh,
            telegram: wiring.telegram,
            macros: wiring.macros.clone(),
        };
        App {
            pump: Arc::new(PumpState::default()),
            session,
            services,
            macros: wiring.macros,
            sprites: wiring.sprites,
            pointer_sprites: wiring.pointer_sprites,
            on_painter_start: wiring.on_painter_start,
            check_for_updates: wiring.check_for_updates,
            listen_to_telegram: wiring.listen_to_telegram,
            test_menu: wiring.test_menu,
            ripple: None,
            highlight: None,
            finder: None,
            clock: Instant::now(),
            views: Vec::new(),
            tray: None,
            paint: RenderThread::default(),
            font: Font::new(),
            proxy,
            last_tick: 0.0,
            watch_until: 0.0,
            next_topmost: 0.0,
            next_dialog_refresh: 0.0,
            paint_every: 1,
            tick: 0,
            load_since: 0.0,
            load_paint_ms: 0.0,
            load_demand: -1.0,
            rate_room_since: None,
            about: None,
            dialogs: HashMap::new(),
            brightness_closed: None,
            menu_closed: None,
            started: false,
        }
    }

    fn desktop(&self) -> &dyn Desktop {
        &*self.services.desktop
    }

    fn on_tick(&mut self, el: &ActiveEventLoop) {
        let now = self.clock.elapsed().as_secs_f64();
        let dt = (now - self.last_tick).min(0.05);
        self.last_tick = now;

        let report = self.session.tick(now, dt);
        if let Some(on_battery) = report.on_battery {
            self.pump.half_rate.store(on_battery, Ordering::Relaxed);
        }
        if let Some(fire) = report.fired {
            if fire.action != CornerAction::None {
                self.ripple_for(fire.monitor, fire.corner);
            }
        }

        // The walkers are re-raised once a second, except under the About card.
        let raise = now >= self.next_topmost && self.about.is_none();
        if raise {
            self.next_topmost = now + 1.0;
        }

        // The paint budget: over it, snapshots are taken every 2nd (3rd, 4th) tick, so
        // the cast keeps moving at full rate and is drawn at a lower, steady one. The
        // demand is smoothed over a few seconds, the rate drops only when that stays over
        // budget, and comes back only after several seconds of comfortable room, so a
        // demand that hovers near the budget does not flip the frame rate back and forth.
        self.load_paint_ms += self.paint.take_paint_ms();
        if now - self.load_since >= 1.0 {
            let sample =
                self.load_paint_ms / ((now - self.load_since) * 1000.0) * self.paint_every as f64;
            self.load_demand = if self.load_demand < 0.0 {
                sample
            } else {
                0.6 * self.load_demand + 0.4 * sample
            };
            let budget = self.paint.budget();
            let want =
                ((self.load_demand / budget).ceil() as i32).clamp(1, Settings::MAX_PAINT_EVERY);
            if want > self.paint_every {
                self.paint_every = want;
                self.rate_room_since = None;
            } else if want < self.paint_every && self.load_demand <= 0.7 * budget * want as f64 {
                let since = *self.rate_room_since.get_or_insert(now);
                if now - since >= 5.0 {
                    self.paint_every = want;
                    self.rate_room_since = None;
                }
            } else {
                self.rate_room_since = None;
            }
            self.load_since = now;
            self.load_paint_ms = 0.0;
        }
        self.tick = self.tick.wrapping_add(1);
        let snapshot = self.tick % self.paint_every == 0;

        // Snapshots are cheap and made here for every walker that changed, the render
        // thread turns them into pixels, and only the finished frames are shown.
        let walkers = self.session.troupe().walkers();
        for i in 0..walkers.len() as usize {
            while self.views.len() <= i {
                self.views.push(View {
                    renderer: FrameRenderer::new(),
                    window: (self.sprites)(),
                });
            }
            let view = &mut self.views[i];
            let walker = walkers[i as i32];
            if walker.is_hidden() {
                view.window.hide();
                view.renderer.invalidate();
                continue;
            }
            if snapshot {
                let mut job = RenderJob::default();
                if view.renderer.prepare(walker, &mut job) {
                    self.paint.request(i, job);
                }
            }
            if raise {
                view.window.stay_on_top();
            }
        }
        while let Some(r) = self.paint.try_take() {
            let i = r.walker as usize;
            let current = i < self.views.len()
                && (i as i32) < walkers.len()
                && !walkers[i as i32].is_hidden()
                && r.stamp == self.views[i].renderer.stamp();
            if current {
                self.views[i].window.present(r.surface, r.left, r.top); // otherwise stale: hid or moved on mid-paint
            }
            self.paint.release(r.surface);
        }

        self.close_menu_on_outside_press();

        // The cards tick here; the idle poll is frequent enough for them.
        if let Some(r) = &mut self.ripple {
            r.tick();
        }
        if let Some(a) = &mut self.about {
            if !a.tick(
                self.session.cursor(),
                self.services.desktop.mouse_button_down(),
            ) {
                self.about = None;
            }
        }
        // The click highlight: a spot under the cursor for as long as a button is down.
        if self.session.choices().click_highlight {
            let desktop = &self.services.desktop;
            let sprites = &self.pointer_sprites;
            let h = self.highlight.get_or_insert_with(|| {
                let _ = desktop.mouse_buttons(); // a click from before it was on is not news
                ClickHighlight::new(sprites)
            });
            let colours = self.session.choices().indicator_colours;
            h.colours = (
                colours[Indicator::LeftClick as usize] as u32,
                colours[Indicator::RightClick as usize] as u32,
            );
            let displays = self.session.displays();
            h.tick(self.session.cursor(), desktop.mouse_buttons(), |p| {
                displays.screen_at(p).dpi_scale
            });
        } else {
            self.highlight = None;
        }
        // Find cursor: the chosen key pressed twice lights up where the cursor is.
        if self.session.choices().find_cursor {
            let key = self.session.choices().find_key;
            let desktop = &self.services.desktop;
            let sprites = &self.pointer_sprites;
            let f = self.finder.get_or_insert_with(|| {
                let _ = desktop.modifier_down(key); // a press from before it was on is not news
                FindCursor::new(sprites)
            });
            f.ring = self.session.choices().indicator_colours[Indicator::FindRing as usize] as u32;
            let down = desktop.modifier_down(key);
            let other = (down || f.watching()) && desktop.other_key_down(key);
            let button = desktop.mouse_button_down();
            let displays = self.session.displays();
            f.tick(now, self.session.cursor(), down, other, button, |p| {
                displays.screen_at(p).dpi_scale
            });
        } else {
            self.finder = None;
        }
        if now >= self.next_dialog_refresh {
            self.next_dialog_refresh = now + 1.0;
            for d in self.dialogs.values() {
                if matches!(d.kind, Kind::Brains(_)) {
                    d.window.request_redraw();
                }
            }
        }

        let ripple_on = self.ripple.as_ref().is_some_and(|r| r.active());
        let highlight_on = self.highlight.as_ref().is_some_and(|h| h.active());
        let finder_on = self.finder.as_ref().is_some_and(|f| f.active());
        self.pump.animating.store(
            report.any_visible || ripple_on || highlight_on || finder_on || self.about.is_some(),
            Ordering::Relaxed,
        );
        // A resting cursor cannot reach a corner or a menu, so the poll may slow down;
        // the buttons and the keys are only followed for the two indicators.
        if report.moved {
            self.watch_until = now + WATCH_AFTER_MOVE_SECS;
        }
        let choices = self.session.choices();
        self.pump.resting.store(
            now >= self.watch_until
                && self.dialogs.is_empty()
                && !choices.click_highlight
                && !choices.find_cursor,
            Ordering::Relaxed,
        );
        let _ = el;
    }

    /// Starts the ripple on the monitor corner that just fired.
    fn ripple_for(&mut self, fired: i32, corner: Corner) {
        let displays = self.session.displays();
        let screens = displays.screens();
        let s = screens
            .get(fired as usize)
            .copied()
            .unwrap_or_else(|| displays.screen_at(self.session.cursor()));
        let b = s.bounds;
        let (x, y) = match corner {
            Corner::TopRight => (b.right() - 1, b.top()),
            Corner::BottomLeft => (b.left(), b.bottom() - 1),
            Corner::BottomRight => (b.right() - 1, b.bottom() - 1),
            _ => (b.left(), b.top()),
        };
        let sprites = &self.sprites;
        self.ripple
            .get_or_insert_with(|| CornerRipple::new(sprites))
            .show(x, y, s.cell());
    }

    /// The whole menu as it stands, the Telegram remote's group included.
    fn menu_nodes(&self) -> Vec<tray::Node> {
        let telegram = &self.services.telegram;
        let remote = tray::RemoteState {
            enabled: telegram.enabled(),
            link: telegram.link(),
        };
        // Where the mouse cannot be watched there is nothing to offer.
        let macros = self.macros.supported().then(|| self.macros.list());
        tray::build(
            self.session.choices(),
            self.desktop(),
            Some(remote),
            macros.as_deref(),
        )
    }

    fn set_tooltip(&self, text: &str) {
        if let Some(tray) = &self.tray {
            tray.set_tooltip(text);
        }
    }

    /// Starts noting what the mouse does, until the tray icon is next clicked.
    fn start_recording(&mut self) {
        if self.macros.start_recording() {
            // A name still waiting to be typed belongs to an older recording; the mouse
            // is wanted elsewhere now.
            self.close_macro_name();
            self.set_tooltip("Idle Walker: recording the mouse. Click here to stop.");
        } else {
            self.session
                .journal()
                .note("mouse macro: the recording could not start");
        }
    }

    /// Ends a recording and keeps it; false when none was under way, so the click that
    /// asked is free to do what it usually does. `clicks` is how many it took to ask.
    fn stop_recording(&mut self, clicks: usize, el: &ActiveEventLoop) -> bool {
        if !self.macros.recording() {
            return false;
        }
        match self.macros.stop_recording(clicks) {
            Some(name) => {
                self.session
                    .journal()
                    .note(&format!("mouse macro: recorded {name}"));
                self.open_macro_name(el, &name);
            }
            None => {
                self.session
                    .journal()
                    .note("mouse macro: nothing was recorded");
            }
        }
        self.set_tooltip("Idle Walker");
        true
    }

    /// The window where a fresh recording is given a name; it is already kept under
    /// `saved`, which stays its name when the window is closed without another.
    fn open_macro_name(&mut self, el: &ActiveEventLoop, saved: &str) {
        self.close_macro_name();
        let scale = self.scale_at_cursor();
        let size = ((460.0 * scale) as u32, (230.0 * scale) as u32);
        self.open_kind(
            el,
            "Name this mouse macro",
            None,
            size,
            Kind::MacroName(MacroNameDialog::new(saved)),
        );
    }

    /// Closes the naming window, if one is open; its recording keeps the name it has.
    fn close_macro_name(&mut self) {
        let open = self
            .dialogs
            .iter()
            .find(|(_, d)| matches!(d.kind, Kind::MacroName(_)))
            .map(|(id, _)| *id);
        if let Some(id) = open {
            self.close_dialog(id);
        }
    }

    /// The window that asks before a macro's file is removed.
    fn open_macro_delete(&mut self, el: &ActiveEventLoop, name: &str) {
        let open = self
            .dialogs
            .iter()
            .find(|(_, d)| matches!(d.kind, Kind::MacroDelete(_)))
            .map(|(id, _)| *id);
        if let Some(id) = open {
            self.close_dialog(id);
        }
        let scale = self.scale_at_cursor();
        let size = ((440.0 * scale) as u32, (180.0 * scale) as u32);
        self.open_kind(
            el,
            "Delete mouse macro",
            None,
            size,
            Kind::MacroDelete(MacroDeleteDialog::new(name)),
        );
    }

    /// Plays a macro, once the menu that asked has had a moment to close.
    fn play_macro(&self, name: &str) {
        let (macros, name) = (self.macros.clone(), name.to_string());
        let _ = std::thread::Builder::new()
            .name("IdleWalker mouse macro".into())
            .spawn(move || {
                std::thread::sleep(Duration::from_millis(400));
                macros.play(&name);
            });
    }

    /// Opens the file the bot token goes in, in whatever edits text here, and switches
    /// the remote on: once the token is saved, the first chat to write to the bot pairs.
    fn set_up_telegram(&self) {
        let telegram = &self.services.telegram;
        telegram.enable();
        let file = telegram.setup_file();
        self.desktop().open_url(&file.display().to_string());
    }

    fn update_menu(&mut self) {
        let nodes = self.menu_nodes();
        for d in self.dialogs.values_mut() {
            if let Kind::Menu(p) = &mut d.kind {
                p.nodes = nodes;
                d.window.request_redraw();
                break;
            }
        }
    }

    fn on_menu(&mut self, id: &str, el: &ActiveEventLoop) {
        // The choices are the session's; what is left opens or closes something.
        if !self.session.apply(id) {
            match id {
                "dress-custom" => self.open_colour(el, ColourOf::Dress),
                "menu" => self.toggle_menu(el),
                "brightness" => self.toggle_brightness(el),
                "brains" => self.open_brains(el),
                "posh" => self.open_posh(el),
                "check-update" => self.check_for_update(el),
                "telegram" => self.services.telegram.toggle(),
                "telegram-setup" => self.set_up_telegram(),
                "about" => {
                    if self.about.is_none() {
                        let screen = self
                            .session
                            .displays()
                            .screen_at(self.session.cursor_anchor());
                        self.about = Some(AboutToast::new(screen, &mut self.font, &self.sprites));
                        self.pump.animating.store(true, Ordering::Relaxed);
                    }
                }
                "exit" => el.exit(),
                "macro-record" => self.start_recording(),
                "macro-folder" => {
                    let dir = self.macros.folder();
                    self.desktop().open_url(&dir.display().to_string());
                }
                _ => {
                    let custom = id.strip_suffix("-custom");
                    if let Some(name) = id.strip_prefix("macro-play:") {
                        self.play_macro(name);
                    } else if let Some(name) = id.strip_prefix("macro-delete:") {
                        self.open_macro_delete(el, name);
                    } else if let Some(which) =
                        Indicator::ALL.into_iter().find(|i| Some(i.id()) == custom)
                    {
                        self.open_colour(el, ColourOf::Indicator(which));
                    }
                }
            }
        }
        self.update_menu();
    }

    fn open_kind(
        &mut self,
        el: &ActiveEventLoop,
        title: &str,
        place: Option<TrayPlace>,
        size: (u32, u32),
        kind: Kind,
    ) {
        if let Some(d) = Dialog::open(el, title, place, size, kind, self.services.clone()) {
            self.dialogs.insert(d.window.id(), d);
            self.pump.resting.store(false, Ordering::Relaxed);
        }
    }

    /// Display scaling of the screen the cursor rests on.
    fn scale_at_cursor(&self) -> f64 {
        self.session
            .displays()
            .screen_at(self.session.cursor_anchor())
            .dpi_scale
    }

    fn open_colour(&mut self, el: &ActiveEventLoop, of: ColourOf) {
        // One picker at a time: asking for another colour replaces it.
        let open = self.dialogs.iter().find_map(|(id, d)| match &d.kind {
            Kind::Colour(c) => Some((*id, c.of)),
            _ => None,
        });
        if let Some((id, showing)) = open {
            if showing == of {
                self.dialogs[&id].window.focus_window();
                return;
            }
            self.close_dialog(id);
        }
        let scale = self.scale_at_cursor();
        let choices = self.session.choices();
        let start = match of {
            ColourOf::Dress if choices.dress == Settings::RANDOM_DRESS => SETTINGS_DRESS_COLORS[0],
            ColourOf::Dress => choices.dress,
            ColourOf::Indicator(which) => choices.indicator_colours[which as usize],
        };
        let size = ((320.0 * scale) as u32, (290.0 * scale) as u32);
        self.open_kind(
            el,
            of.title(),
            None,
            size,
            Kind::Colour(ColourDialog::new(of, start)),
        );
    }

    fn open_brains(&mut self, el: &ActiveEventLoop) {
        if let Some(d) = self
            .dialogs
            .values()
            .find(|d| matches!(d.kind, Kind::Brains(_)))
        {
            d.window.focus_window();
            return;
        }
        let scale = self.scale_at_cursor();
        let size = ((760.0 * scale) as u32, (470.0 * scale) as u32);
        self.open_kind(
            el,
            "Walker brains",
            None,
            size,
            Kind::Brains(BrainDialog::default()),
        );
    }

    fn open_posh(&mut self, el: &ActiveEventLoop) {
        if let Some(d) = self
            .dialogs
            .values()
            .find(|d| matches!(d.kind, Kind::Posh(_)))
        {
            d.window.focus_window();
            return;
        }
        let scale = self.scale_at_cursor();
        let (w, h) = posh_dialog::SIZE;
        let size = ((w * scale) as u32, (h * scale) as u32);
        let dialog = posh_dialog::PoshDialog::new(self.services.posh.clone(), self.proxy.clone());
        self.open_kind(
            el,
            "Terminal prompt",
            None,
            size,
            Kind::Posh(Box::new(dialog)),
        );
    }

    fn open_update(&mut self, el: &ActiveEventLoop, state: UpdateState) {
        let scale = self.scale_at_cursor();
        let tall = matches!(state, UpdateState::Available(_));
        let size = (
            (480.0 * scale) as u32,
            (if tall { 380.0 } else { 190.0 } * scale) as u32,
        );
        self.open_kind(
            el,
            "IdleWalker update",
            None,
            size,
            Kind::Update(UpdateDialog::new(state)),
        );
    }

    /// The menu's "Check for updates": shows the dialog at once, and the answer in it.
    fn check_for_update(&mut self, el: &ActiveEventLoop) {
        let checking = UpdateState::Checking;
        let open = self.dialogs.values_mut().find_map(|d| match &mut d.kind {
            Kind::Update(u) => Some((u, d.window.clone())),
            _ => None,
        });
        match open {
            Some((u, window)) => {
                window.focus_window();
                if u.state == checking {
                    return;
                }
                u.state = checking;
                window.request_redraw();
            }
            None => self.open_update(el, checking),
        }
        update::spawn_check(self.proxy.clone(), self.services.updates.clone());
    }

    fn on_update_checked(&mut self, el: &ActiveEventLoop, state: UpdateState, asked: bool) {
        let updates = self.services.updates.clone();
        let open = self.dialogs.values_mut().find_map(|d| match &mut d.kind {
            Kind::Update(u) => Some((u, d.window.clone())),
            _ => None,
        });
        if asked {
            // Closed while waiting: then the answer is no longer wanted.
            if let Some((u, window)) = open {
                if let UpdateState::Available(v) = &state {
                    updates.mark_announced(v);
                    // The first answer may need more room than "Checking" did.
                    let width = window.inner_size().width;
                    let scale = window.scale_factor();
                    let _ =
                        window.request_inner_size(PhysicalSize::new(width, (380.0 * scale) as u32));
                }
                u.state = state;
                window.request_redraw();
            }
            return;
        }
        // Found in the background: worth interrupting for once, and never over a full-screen app.
        if let UpdateState::Available(v) = &state {
            if open.is_none()
                && !updates.already_announced(v)
                && !self.services.desktop.is_fullscreen()
            {
                updates.mark_announced(v);
                self.open_update(el, state);
            }
        }
    }

    /// Opens the brightness panel, or closes it. A click on the tray icon first takes the
    /// focus from the panel, closing it, so a click just after that counts as "close".
    fn toggle_brightness(&mut self, el: &ActiveEventLoop) {
        let open: Option<WindowId> = self
            .dialogs
            .iter()
            .find(|(_, d)| matches!(d.kind, Kind::Brightness(_)))
            .map(|(k, _)| *k);
        if let Some(id) = open {
            self.close_dialog(id);
            return;
        }
        if self
            .brightness_closed
            .is_some_and(|t| t.elapsed().as_millis() < 300)
        {
            return;
        }
        let (screen, cursor_x) = self.screen_under_cursor();
        let s = screen.dpi_scale;
        let place = TrayPlace::new(&screen, cursor_x, 340.0);
        let size = ((340.0 * s) as u32, place.height((80.0 * s) as i32) as u32);
        let screens = self.session.displays().screens();
        let badges = DisplayBadges::new(screens, &mut self.font, &self.sprites);
        let panel = BrightnessPanel::new(badges, self.proxy.clone(), self.services.desktop.clone());
        self.open_kind(el, "Brightness", Some(place), size, Kind::Brightness(panel));
    }

    /// The screen under the cursor right now, and the cursor's x: the last tick's reading
    /// can be out of date when a click arrives.
    fn screen_under_cursor(&self) -> (Screen, i32) {
        let c = self.desktop().cursor_pos().unwrap_or(self.session.cursor());
        (self.session.displays().screen_at(c), c.x)
    }

    /// Opens the settings menu, or closes it. Pressing on the tray icon
    /// has already closed an open menu, so a click just after that counts as "close".
    fn toggle_menu(&mut self, el: &ActiveEventLoop) {
        let open = self
            .dialogs
            .iter()
            .find(|(_, d)| matches!(d.kind, Kind::Menu(_)))
            .map(|(k, _)| *k);
        if let Some(id) = open {
            self.close_dialog(id);
            return;
        }
        if self
            .menu_closed
            .is_some_and(|t| t.elapsed().as_millis() < 300)
        {
            return;
        }
        let (screen, cursor_x) = self.screen_under_cursor();
        let s = screen.dpi_scale;
        let place = TrayPlace::new(&screen, cursor_x, 300.0);
        let nodes = self.menu_nodes();
        let panel = menu_panel::MenuPanel::new(nodes);
        let size = (
            (300.0 * s) as u32,
            place.height(panel.content_height(s)) as u32,
        );
        self.open_kind(el, "Idle Walker", Some(place), size, Kind::Menu(panel));
    }

    /// A press outside dismisses the menu, even if the system never gave it the focus.
    fn close_menu_on_outside_press(&mut self) {
        // Only an open menu makes the button worth asking for.
        let menu_open = self
            .dialogs
            .values()
            .any(|d| matches!(d.kind, Kind::Menu(_)));
        if !menu_open || !self.desktop().mouse_button_down() {
            return;
        }
        let c = self.session.cursor();
        let outside: Option<WindowId> = self.dialogs.iter().find_map(|(id, d)| {
            if !matches!(d.kind, Kind::Menu(_)) {
                return None;
            }
            (!d.world_rect()?.contains(c)).then_some(*id)
        });
        if let Some(id) = outside {
            self.close_dialog(id);
        }
    }

    fn close_dialog(&mut self, id: WindowId) {
        if let Some(d) = self.dialogs.remove(&id) {
            if matches!(d.kind, Kind::Menu(_)) {
                self.menu_closed = Some(Instant::now());
            }
            if matches!(d.kind, Kind::Brightness(_)) {
                self.brightness_closed = Some(Instant::now());
            }
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.started {
            return;
        }
        self.started = true;
        self.tray = Tray::new(self.proxy.clone());
        if self.tray.is_none() {
            self.session
                .journal()
                .note("no tray icon: the desktop offers no notification area");
        }
        // Armed from the UI thread, which stays alive, so the request lasts the session.
        self.session.arm_keep_awake();
        self.paint.start(self.on_painter_start);
        spawn_pump(
            self.pump.clone(),
            self.proxy.clone(),
            self.services.desktop.clone(),
        );
        if self.check_for_updates {
            update::spawn_periodic(self.proxy.clone(), self.services.updates.clone());
        }
        if self.listen_to_telegram {
            let worker = remote::Remote {
                telegram: self.services.telegram.clone(),
                macros: self.macros.clone(),
                desktop: self.services.desktop.clone(),
                updates: self.services.updates.clone(),
                journal: self.session.journal().clone(),
            };
            remote::spawn(self.proxy.clone(), worker);
        }
        el.set_control_flow(ControlFlow::Wait);
        for id in &self.test_menu {
            let _ = self.proxy.send_event(UserEvent::Menu(id.clone()));
        }
    }

    fn user_event(&mut self, el: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Tick => {
                self.pump.pending.store(false, Ordering::Release);
                self.on_tick(el);
            }
            // While the mouse is being recorded, a click on the tray icon only ends that.
            UserEvent::Menu(id) => {
                // On Linux the icon's click opens the desktop's own menu, and "Settings"
                // in it is what arrives here: two clicks, where elsewhere it is one.
                let clicks = if cfg!(target_os = "linux") { 2 } else { 1 };
                if id != "menu" || !self.stop_recording(clicks, el) {
                    self.on_menu(&id, el);
                }
            }
            UserEvent::TrayLeftClick => {
                if !self.stop_recording(1, el) {
                    self.toggle_brightness(el);
                }
            }
            UserEvent::Brightness(found) => {
                for d in self.dialogs.values_mut() {
                    if let Kind::Brightness(p) = &mut d.kind {
                        p.displays = Some(found);
                        d.window.request_redraw();
                        break;
                    }
                }
            }
            UserEvent::UpdateChecked { state, asked } => self.on_update_checked(el, state, asked),
            UserEvent::Posh(done) => {
                // Closed while waiting: then the answer is no longer wanted.
                for d in self.dialogs.values_mut() {
                    if let Kind::Posh(p) = &mut d.kind {
                        p.finish(*done);
                        d.window.request_redraw();
                        break;
                    }
                }
            }
            UserEvent::Remote(update, reply) => {
                let calls = remote::respond(
                    &mut self.session,
                    &update,
                    self.services.updates.current_version(),
                );
                let _ = reply.send(calls);
                // An open menu on the computer shows what the chat just changed.
                self.update_menu();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let troupe = self.session.troupe();
        let Some(d) = self.dialogs.get_mut(&id) else {
            return;
        };
        let outcome = d.event(&event, &mut self.font, troupe);
        d.fit();
        match outcome {
            Outcome::None => {}
            Outcome::Close => self.close_dialog(id),
            Outcome::Menu(item) => {
                if menu_panel::closes_menu(&item) {
                    self.close_dialog(id);
                }
                self.on_menu(&item, el);
            }
            Outcome::Colour(of, c) => {
                self.close_dialog(id);
                match of {
                    ColourOf::Dress => self.session.choose_dress(c),
                    ColourOf::Indicator(which) => self.session.choose_indicator_colour(which, c),
                }
                self.update_menu();
            }
            Outcome::MacroNamed(name) => {
                self.close_dialog(id);
                self.session
                    .journal()
                    .note(&format!("mouse macro: named {name}"));
                self.update_menu();
            }
            Outcome::MacroDeleted(name) => {
                self.close_dialog(id);
                self.session
                    .journal()
                    .note(&format!("mouse macro: deleted {name}"));
                self.update_menu();
            }
        }
    }

    fn exiting(&mut self, _el: &ActiveEventLoop) {
        self.macros.abandon_recording();
        self.macros.stop_playing();
        self.session.shut_down();
        self.pump.stopping.store(true, Ordering::Relaxed);
        self.paint.stop();
    }
}

/// Runs the message loop until the person exits.
pub fn run(wiring: Wiring) {
    let mut builder = EventLoop::<UserEvent>::with_user_event();
    #[cfg(target_os = "macos")]
    {
        // No Dock icon and no menu bar of its own: it lives in the status bar.
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory);
    }
    let event_loop = match builder.build() {
        Ok(el) => el,
        Err(e) => {
            wiring.journal.note(&format!("no event loop: {}", e));
            eprintln!("IdleWalker cannot start: {}", e);
            return;
        }
    };
    let mut app = App::new(event_loop.create_proxy(), wiring);
    let _ = event_loop.run_app(&mut app);
}

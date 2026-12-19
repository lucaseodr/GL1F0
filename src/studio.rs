use glifo::i18n::t;
mod analyzer;
pub mod catalog;
use catalog::{Browse, Catalog};
pub mod appearance;
mod audio;
pub mod daily;
use appearance::{Change, Controls};
pub mod editor;
mod media;
mod panorama;
use rotation::Command as ListCmd;
mod pointer;
pub mod rotation;
use crate::{
    panel::{Action, PAGE_SIZE, PAGES, Panel},
    window::{self, Window},
};
use editor::{Edit, Editor};
use glifo::{
    Frame,
    desktop::{self, Monitor, Output},
    interaction::{Input, Point, Reactor},
    scenes::{SCENES, Scene},
    settings::{FPS, PITCH, SPEED, Settings},
};
use media::Asset;
use std::sync::{Arc, mpsc};
use std::{
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

struct Player {
    effects: Reactor,
    previous: Input,
    pending: Option<Point>,
    painter: glifo::painter::Painter,
    frame: Frame,
    settings: Settings,
    rate: usize,
    time: f32,
    last: Instant,
    next: Instant,
    dirty: bool,
    asset: Option<Arc<Asset>>,
    last_frame: Option<usize>,
}

impl Player {
    fn new(settings: Settings, width: usize, height: usize) -> Self {
        Self::with_frame(
            settings,
            Frame::for_desktop(width, height, PITCH[settings.pitch]),
        )
    }

    fn with_frame(settings: Settings, frame: Frame) -> Self {
        let now = Instant::now();
        Self {
            effects: Default::default(),
            previous: Default::default(),
            pending: None,
            painter: Default::default(),
            frame,
            settings,
            rate: settings.fps,
            time: 0.,
            last: now,
            next: now,
            dirty: true,
            asset: None,
            last_frame: None,
        }
    }

    fn set_asset(&mut self, asset: Option<Arc<Asset>>) {
        self.asset = asset;
        self.time = 0.;
        self.last = Instant::now();
        self.next = self.last;
        self.last_frame = None;
        self.dirty = true;
    }

    fn select(&mut self, settings: Settings, asset: &Option<Arc<Asset>>) {
        // A .glifo can be reopened with fresh content under the same file name.
        let same_clip = match (&self.asset, asset) {
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            (None, None) => true,
            _ => false,
        };
        if self.settings.scene != settings.scene || !same_clip {
            self.set_asset(asset.clone());
        }
        self.configure(settings);
    }

    fn configure(&mut self, settings: Settings) {
        if self.settings == settings {
            return;
        }
        if self.settings.pitch != settings.pitch {
            self.frame.change_pitch(PITCH[settings.pitch]);
        }
        if self.settings.scene != settings.scene {
            self.effects = Reactor::default();
            self.pending = None;
            self.time = 0.;
        }
        if self.settings.fps != settings.fps {
            self.rate = settings.fps;
        }
        self.settings = settings;
        self.dirty = true;
    }

    #[cfg(test)]
    fn tick(&mut self, now: Instant, paused: bool) -> bool {
        self.tick_input(now, paused, Input::default())
    }
    fn tick_input(&mut self, now: Instant, paused: bool, mut input: Input) -> bool {
        if paused || !self.settings.interaction.ripple {
            self.pending = None;
        } else if input.click.is_some() {
            self.pending = input.click;
        }
        if paused {
            self.last = now;
        }
        let audio_changed = self.previous.spectrum.is_some() != input.spectrum.is_some();
        if !self.dirty && (paused || (!audio_changed && now < self.next)) {
            return false;
        }
        let cfg = self.settings;
        input.elapsed = (now - self.last).as_secs_f32();
        input.click = self.pending.take();
        self.time += input.elapsed.min(0.12) * SPEED[cfg.speed];
        self.last = now;
        let changed = self.dirty;
        self.dirty = false;
        let period = Duration::from_secs_f64(1. / FPS[self.rate] as f64);
        self.next = if !changed && self.next + period > now {
            self.next + period
        } else {
            now + period
        };
        let mut draw_input = input;
        let media = self
            .asset
            .as_ref()
            .map(|asset| &asset.clip)
            .or_else(|| SCENES.get(cfg.scene)?.playback_clip());
        if let Some(clip) = media {
            let index = clip.index((self.time * 1000.) as u64);
            if !self.effects.transitioning()
                && !cfg.interaction.particles
                && clip.count() == 1
                && !cfg.interaction.pointer()
                && input.spectrum.is_none()
            {
                self.next =
                    now + Duration::from_secs(if cfg.interaction.indicators() { 1 } else { 60 });
            }
            let opt = cfg.interaction;
            let target = if opt.parallax { input.cursor } else { None };
            if !changed
                && !self.effects.transitioning()
                && !opt.particles
                && self.last_frame == Some(index)
                && input.click.is_none()
                && (!opt.light || input.cursor == self.previous.cursor)
                && self.effects.settled(target)
                && input.spectrum == self.previous.spectrum
                && (!opt.indicators() || input.readings == self.previous.readings)
            {
                return false;
            }
            self.effects
                .draw(&mut self.painter, &mut self.frame, cfg, draw_input, |f| {
                    clip.render_fit(f, index, cfg.fit)
                });
            self.last_frame = Some(index);
        } else {
            let scene = SCENES[cfg.scene];
            if scene == Scene::Equalizer {
                draw_input.spectrum = None;
            }
            self.effects
                .draw(&mut self.painter, &mut self.frame, cfg, draw_input, |f| {
                    scene.render_fit(f, self.time, input.spectrum.as_ref(), cfg.fit)
                });
        }
        self.previous = input;
        true
    }
}

struct Wallpaper {
    applied: Settings,
    surface: Output,
    player: Player,
    pending: bool,
}

impl Wallpaper {
    fn create(
        monitor: &Monitor,
        members: &[Monitor],
        cfg: Settings,
        asset: Option<Arc<Asset>>,
    ) -> Result<Self, &'static str> {
        let (surface, frame) = Output::open(monitor, members, PITCH[cfg.pitch])?;
        let mut player = Player::with_frame(cfg, frame);
        player.set_asset(asset);
        Ok(Self {
            applied: cfg,
            surface,
            player,
            pending: false,
        })
    }
}

struct Retry {
    cfg: Settings,
    asset: Option<Arc<Asset>>,
    next: Instant,
    delay: u64,
}
impl Retry {
    fn new(cfg: Settings, asset: Option<Arc<Asset>>) -> Self {
        Self {
            cfg,
            asset,
            next: Instant::now(),
            delay: 1,
        }
    }
    fn defer(&mut self, now: Instant) {
        self.next = now + Duration::from_secs(self.delay);
        self.delay = (self.delay * 2).min(30);
    }
}

pub struct Screen {
    pub members: Vec<Monitor>,
    pub rotation: rotation::Rotation,
    pub audio: bool,
    pub page: usize,
    retry: Option<Retry>,
    pub monitor: Monitor,
    pub draft: Settings,
    pub paused: bool,
    pub sleeping: bool,
    wallpaper: Option<Wallpaper>,
    asset: Option<Arc<Asset>>,
}

impl Screen {
    fn new(monitor: Monitor) -> Self {
        let mut draft = Settings::for_monitor(&monitor.key, monitor.primary);
        let asset = if cfg!(feature = "lab")
            && monitor.primary
            && Settings::saved(&monitor.key).is_none()
        {
            let example = Asset::example();
            if example.is_some() {
                draft.fps = 4;
            }
            example
        } else {
            Asset::saved(draft.scene)
        };
        if let Some(a) = &asset {
            draft.scene = a.id;
        } else if draft.scene >= SCENES.len() {
            draft.scene = 0;
        }
        Self {
            members: vec![],
            rotation: rotation::Rotation::load(&monitor.key),
            audio: false,
            page: if draft.scene < SCENES.len() {
                draft.scene / PAGE_SIZE
            } else {
                0
            },
            draft,
            asset,
            monitor,
            paused: false,
            sleeping: false,
            wallpaper: None,
            retry: None,
        }
    }

    pub fn display_name(&self) -> &str {
        SCENES
            .get(self.draft.scene)
            .map_or_else(|| self.name(), |scene| scene.display_name())
    }
    pub fn name(&self) -> &str {
        if let Some(asset) = &self.asset {
            &asset.name
        } else {
            SCENES[self.draft.scene].name()
        }
    }
    pub fn active(&self) -> Option<Settings> {
        self.wallpaper.as_ref().map(|wall| wall.applied)
    }

    pub fn reconnecting(&self) -> bool {
        self.retry.is_some()
    }

    pub fn rate(&self) -> u32 {
        FPS[self
            .wallpaper
            .as_ref()
            .map_or(self.draft.fps, |w| w.player.rate)]
    }
    fn apply(&mut self) -> Result<(), String> {
        self.attach()?;
        self.rotation
            .stop(&self.monitor.key)
            .map_err(|e| e.to_string())?;
        self.save_draft()
    }
    fn attach(&mut self) -> Result<(), String> {
        if let Some(wall) = &mut self.wallpaper {
            wall.player.select(self.draft, &self.asset);
            wall.applied = self.draft;
        } else {
            self.wallpaper = Some(Wallpaper::create(
                &self.monitor,
                &self.members,
                self.draft,
                self.asset.clone(),
            )?);
        }
        self.retry = None;
        self.sleeping = false;
        Ok(())
    }
    fn save_draft(&self) -> Result<(), String> {
        self.draft
            .save_for(&self.monitor.key)
            .map_err(|e| t::save_failed(e))
    }

    fn restore(&mut self, prefs: &daily::Daily) {
        // If a saved clip is missing, Screen::new falls back to the first scene.
        // Keep that fallback in preview instead of silently applying it.
        if !prefs.restore || !prefs.monitors.contains(&self.monitor.key) {
            self.rotation.list.enabled = false;
            return;
        }
        if self.rotation.list.enabled {
            if !self.restore_list() {
                self.rotation.list.enabled = false;
                return;
            }
        } else if Settings::saved(&self.monitor.key) != Some(self.draft) {
            return;
        }
        self.retry = Some(Retry::new(self.draft, self.asset.clone()));
    }

    fn suspend(&mut self) {
        if let Some(wall) = self.wallpaper.take() {
            self.retry = Some(Retry::new(wall.applied, wall.player.asset));
            self.sleeping = false;
        }
    }

    fn reconnect(&mut self, now: Instant) -> bool {
        let Some(job) = self.retry.as_mut() else {
            return false;
        };
        if now < job.next {
            return false;
        }
        match Wallpaper::create(&self.monitor, &self.members, job.cfg, job.asset.clone()) {
            Ok(wall) => {
                self.wallpaper = Some(wall);
                self.retry = None;
                true
            }
            Err(_) => {
                job.defer(now);
                false
            }
        }
    }

    fn remove(&mut self) {
        if let Err(e) = self.rotation.stop(&self.monitor.key) {
            window::message(&e.to_string());
        }
        self.retry = None;
        self.wallpaper = None;
        self.sleeping = false;
        self.paused = false;
    }
}

pub struct Displays {
    pub catalog: Catalog,
    pub wide: bool,
    panorama: Option<Box<Screen>>,
    pub playlists: bool,
    pub applied_all_until: Option<Instant>,
    pub controls: Controls,
    pub daily: daily::Daily,
    pub preferences: bool,
    pub expanded: bool,
    pub screens: Vec<Screen>,
    pub selected: usize,
    pub editor: Option<Editor>,
    import: Option<(String, mpsc::Receiver<std::io::Result<Arc<Asset>>>)>,
}

impl Displays {
    pub fn new(monitors: Vec<Monitor>) -> Option<Self> {
        if monitors.is_empty() {
            return None;
        }
        Some(Self {
            catalog: Catalog::new(),
            wide: false,
            panorama: None,
            playlists: false,
            applied_all_until: None,
            controls: Controls::default(),
            daily: daily::Daily::default(),
            preferences: false,
            expanded: false,
            screens: monitors.into_iter().map(Screen::new).collect(),
            selected: 0,
            editor: None,
            import: None,
        })
    }

    pub fn browsing(&self) -> bool {
        !self.catalog.detail
            && !self.wide
            && !self.playlists
            && !self.expanded
            && self.editor.is_none()
            && !self.preferences
    }
    pub fn preview_size(&self) -> (usize, usize) {
        if self.browsing() {
            (768, 432)
        } else {
            self.current().preview_size()
        }
    }
    pub fn busy(&self) -> bool {
        self.import.is_some()
    }
    pub fn current(&self) -> &Screen {
        if self.wide {
            self.panorama.as_deref().unwrap()
        } else {
            &self.screens[self.selected]
        }
    }
    // A monitor's location/number may change when Windows rebuilds the desktop.
    // Preserve drafts by device key and only move the already applied scene.
    fn reconcile(&mut self, monitors: Vec<Monitor>) {
        if monitors.is_empty() {
            return;
        }
        let selected = self.screens[self.selected].monitor.key.clone();
        let mut old = std::mem::take(&mut self.screens);
        for monitor in monitors {
            let output = if let Some(i) = old.iter().position(|s| s.monitor.key == monitor.key) {
                let mut existing = old.swap_remove(i);
                if existing.monitor != monitor {
                    existing.suspend();
                    existing.monitor = monitor;
                    existing.sleeping = false;
                }
                existing
            } else {
                let mut screen = Screen::new(monitor);
                screen.restore(&self.daily);
                screen
            };
            self.screens.push(output);
        }
        self.selected = self
            .screens
            .iter()
            .position(|s| s.monitor.key == selected)
            .unwrap_or(0);
        self.resize_panorama();
    }
    pub fn any_active(&self) -> bool {
        self.rendering()
            .iter()
            .any(|s| s.wallpaper.is_some() || s.reconnecting())
    }
    fn all_paused(&self) -> bool {
        self.rendering()
            .iter()
            .filter(|s| s.wallpaper.is_some() || s.reconnecting())
            .all(|s| s.paused)
    }
    fn pause_all(&mut self) {
        let paused = !self.all_paused();
        for screen in self.rendering_mut() {
            if screen.wallpaper.is_some() || screen.reconnecting() {
                screen.paused = paused;
            }
        }
    }

    fn apply_all(
        &mut self,
        action: Action,
        mut apply: impl FnMut(&mut Screen) -> Result<(), String>,
    ) -> Vec<String> {
        // Snapshot the selected draft before visiting the first output. The clip
        // is shared in memory; playback, monitor geometry and manual pause stay local.
        let source = self.current();
        let (draft, asset, audio) = (source.draft, source.asset.clone(), source.audio);
        let mut errors = Vec::new();
        for (i, screen) in self.screens.iter_mut().enumerate() {
            let previous = (
                screen.draft,
                screen.asset.clone(),
                screen.audio,
                screen.page,
            );
            if i != self.selected && action == Action::ApplyAll {
                screen.draft = draft;
                screen.asset = asset.clone();
                screen.audio = audio;
                if draft.scene < SCENES.len() {
                    screen.page = draft.scene / PAGE_SIZE;
                }
            }
            if let Err(e) = apply(screen) {
                // A failed attachment should not destroy that screen's pending
                // work. If only persistence failed, keep the visible draft.
                if screen.active().is_none() {
                    (screen.draft, screen.asset, screen.audio, screen.page) = previous;
                }
                errors.push(t::display_error(screen.monitor.number, e));
            }
        }
        self.applied_all_until = if errors.is_empty() && action == Action::ApplyAll {
            Some(Instant::now() + Duration::from_secs(2))
        } else {
            None
        };
        errors
    }

    pub(crate) fn edit(&mut self, action: Action) {
        let screen = self.current_mut();
        let cfg = &mut screen.draft;
        match action {
            Action::Visual(_) | Action::List(_) => (),
            Action::Browse(cmd) => self.catalog.change(cmd),
            Action::Panorama => {
                if let Err(e) = self.open_panorama() {
                    window::message(e);
                }
            }
            Action::Particles => cfg.interaction.particles ^= true,
            Action::Audio => screen.audio = !screen.audio,
            Action::Page(page) => self.current_mut().page = self.catalog.compact_page(page),
            Action::Scene(i) => {
                if i >= SCENES.len() {
                    return;
                }
                screen.page = i / PAGE_SIZE;
                screen.rotation.following = false;
                cfg.scene = i;
                screen.asset = None;
            }
            Action::Preferences => self.preferences = !self.preferences,
            Action::Expand => self.expanded = !self.expanded,
            Action::Toggle(_) => (),
            Action::Edit(_) | Action::Open | Action::Create | Action::Recipe => {}
            Action::Pitch(i) => cfg.pitch = i,
            Action::Fit(i) => cfg.fit = glifo::clip::Fit::ALL[i],
            Action::Profile(i) => (cfg.fps, cfg.pitch) = Settings::PROFILES[i],
            Action::Speed(i) => cfg.speed = i,
            Action::Fps(i) => cfg.fps = i,
            Action::Auto => cfg.auto_pause = !cfg.auto_pause,
            Action::Pause => screen.paused = !screen.paused,
            Action::Remove => screen.remove(),
            Action::Apply => {
                if let Err(e) = screen.apply() {
                    window::message(&e);
                }
            }
            Action::ApplyAll | Action::ApplyEach => {
                let errors = self.apply_all(action, Screen::apply);
                if !errors.is_empty() {
                    window::message(&errors.join("\n"));
                }
            }
            Action::Select(i) => {
                if i < self.screens.len() {
                    self.wide = false;
                    self.selected = i;
                }
            }
        }
    }
}

struct Studio {
    pointer: pointer::Pointer,
    meters: glifo::meters::Meters,
    output: Option<Box<audio::Output>>,
    window: Window,
    panel: Panel,
    displays: Displays,
    preview: Option<Player>,
    preview_covered: bool,
    layout_changed: bool,
}

impl Studio {
    fn edit_project(&mut self, a: Edit) -> std::io::Result<()> {
        if self.displays.busy() {
            return Ok(());
        }
        match a {
            Edit::Enter => {
                if self.displays.editor.is_some() {
                    return Ok(());
                }
                self.displays.editor = Some(Editor::open()?);
                self.preview = None;
                self.panel.release_images()
            }
            Edit::Exit => {
                self.displays.editor = None;
                self.preview = None
            }
            Edit::Export => {
                let Some(editor) = &self.displays.editor else {
                    return Ok(());
                };
                let session = &editor.session;
                if session.project().layers.is_empty() {
                    return Err(std::io::Error::other(t::need_layer()));
                }
                let path = session.folder().join(session.next_name("glifo"));
                let composition = session.composition().clone();
                let (tx, rx) = mpsc::channel();
                self.displays.import = Some((self.displays.current().monitor.key.clone(), rx));
                self.displays.editor = None;
                self.preview = None;
                std::thread::spawn(move || {
                    let _ = tx.send(Asset::export(path, composition));
                });
            }
            _ => {
                if let Some(editor) = &mut self.displays.editor {
                    editor.edit(a, self.window.hwnd)?
                }
            }
        }
        Ok(())
    }

    fn action(&mut self, action: Action) {
        self.displays.applied_all_until = None;
        if !matches!(action, Action::Browse(_)) {
            self.displays.catalog.focus = false;
        }
        if action == Action::Browse(Browse::Home) {
            self.displays.controls = Controls::default();
            self.displays.catalog.refresh();
            let id = self.displays.current().draft.scene;
            self.displays.catalog.reveal(id);
            self.preview = None;
        }
        if matches!(action, Action::Panorama | Action::Page(PAGES)) {
            self.displays.catalog.refresh();
            self.panel.release_images();
        }
        if let Action::Scene(id) = action
            && id >= glifo::settings::CUSTOM
        {
            if !self.displays.busy() {
                let (tx, rx) = mpsc::channel();
                self.displays.import = Some((self.displays.current().monitor.key.clone(), rx));
                std::thread::spawn(move || {
                    let _ = tx.send(
                        Asset::saved(id)
                            .ok_or_else(|| std::io::Error::other(t::invalid_wallpaper())),
                    );
                });
                self.window.refresh = true;
            }
            return;
        }
        if self.displays.controls.dragging.is_some()
            && !matches!(action, Action::Visual(Change::Value(_, _)))
        {
            self.displays.controls.dragging = None;
            unsafe {
                ReleaseCapture();
            }
        }
        if let Action::Visual(cmd) = action {
            let d = &mut self.displays;
            let target = if d.wide {
                d.panorama.as_deref_mut().unwrap()
            } else {
                &mut d.screens[d.selected]
            };
            if let Err(e) = d.controls.change(cmd, target, self.window.hwnd) {
                window::message(&e.to_string())
            }
        } else {
            self.displays.controls.clear();
        }
        if let Action::Toggle(key) = action {
            if let Err(e) = self.displays.daily.toggle(key, self.window.hwnd) {
                window::message(&e.to_string())
            } else if matches!(key, daily::OptionKey::Language(_)) {
                self.displays.daily.language.apply();
                self.displays.catalog.filter();
                self.window.update_language();
            }
            self.window.refresh = true;
            return;
        }
        if self.displays.preferences && !matches!(action, Action::Preferences | Action::Select(_)) {
            self.displays.preferences = false;
        }
        if !matches!(action, Action::List(ListCmd::Type(_))) {
            self.displays.screens[self.displays.selected]
                .rotation
                .typing = None;
        }
        if let Action::List(cmd) = action {
            if cmd == ListCmd::Open {
                self.displays.wide = false;
                self.displays.playlists = true;
                self.displays.editor = None;
                self.displays.controls = Controls::default();
                self.preview = None;
            } else {
                let screen = &mut self.displays.screens[self.displays.selected];
                match screen.edit_list(cmd) {
                    Ok(true) => {
                        if let Err(e) = screen.rotation.save(&screen.monitor.key) {
                            window::message(&e.to_string());
                        }
                    }
                    Ok(false) => (),
                    Err(e) => window::message(&e),
                }
            }
        }
        if let Action::Edit(edit) = action {
            if edit == Edit::Enter {
                self.displays.wide = false;
            }
            if edit == Edit::Exit {
                self.displays.catalog.detail = false;
                self.displays.catalog.refresh();
                self.displays.controls = Controls::default();
            }
            self.displays.playlists = false;
            self.displays.expanded = false;
            if let Err(e) = self.edit_project(edit) {
                window::message(&e.to_string());
            }
            self.window.refresh = true;
            return;
        }
        if matches!(action, Action::Open | Action::Create | Action::Recipe) {
            if self.displays.busy() {
                return;
            }
            match media::Import::pick(
                self.window.hwnd,
                action == Action::Open,
                action == Action::Recipe,
            ) {
                Ok(Some(job)) => {
                    let (tx, rx) = mpsc::channel();
                    self.displays.import = Some((self.displays.current().monitor.key.clone(), rx));
                    std::thread::spawn(move || {
                        let _ = tx.send(job.run());
                    });
                    self.window.refresh = true;
                }
                Err(e) => window::message(&e.to_string()),
                _ => {}
            }
            return;
        }
        let wide = self.displays.wide;
        let source = self.displays.current().asset.as_ref().map(|a| a.id);
        if wide && action == Action::ApplyEach {
            self.displays.wide = false;
        }
        self.displays.edit(action);
        if matches!(
            action,
            Action::Panorama | Action::Browse(Browse::Detail) | Action::Select(_)
        ) && let Some(id) = (action == Action::Panorama && !wide)
            .then_some(source)
            .flatten()
            .or_else(|| self.displays.current().asset.as_ref().map(|a| a.id))
        {
            let page = self.displays.catalog.file_page(id);
            self.displays.current_mut().page = page;
        }
        if wide && action == Action::Apply && self.displays.spanning() {
            self.displays.suspend_individuals();
            self.displays.daily.remember(panorama::KEY, true);
        } else if (wide && action == Action::Remove)
            || (!self.displays.wide
                && matches!(
                    action,
                    Action::Apply
                        | Action::ApplyAll
                        | Action::ApplyEach
                        | Action::List(ListCmd::Toggle)
                )
                && self.displays.screens.iter().any(|s| s.active().is_some()))
        {
            self.displays.end_panorama();
        }
        if matches!(
            action,
            Action::Apply
                | Action::ApplyAll
                | Action::ApplyEach
                | Action::Remove
                | Action::List(ListCmd::Toggle)
        ) {
            self.window.set_tray(self.displays.any_active());
            for (i, screen) in self.displays.screens.iter().enumerate() {
                if (!wide || action == Action::ApplyEach)
                    && (i == self.displays.selected
                        || matches!(action, Action::ApplyAll | Action::ApplyEach))
                    && (action == Action::Remove || screen.active().is_some())
                {
                    self.displays
                        .daily
                        .remember(&screen.monitor.key, action != Action::Remove)
                }
            }
            if let Err(e) = self.displays.daily.save() {
                self.displays.applied_all_until = None;
                window::message(&e.to_string())
            }
        }
        if wide != self.displays.wide {
            self.preview = None;
        }
        if self.displays.editor.is_none()
            && let Some(preview) = &mut self.preview
        {
            let screen = self.displays.current();
            preview.select(screen.draft, &screen.asset);
        }
        self.window.refresh = true;
    }

    fn event(&mut self, msg: &MSG) -> bool {
        if msg.message == WM_QUIT {
            return false;
        }
        if msg.hwnd != self.window.hwnd {
            self.window.dispatch(msg);
            return true;
        }
        match msg.message {
            WM_HOTKEY if self.displays.daily.hotkeys => match msg.wParam as i32 {
                daily::PAUSE => {
                    self.displays.pause_all();
                    self.window.refresh = true
                }
                daily::PANEL => {
                    if !self.window.visible() {
                        self.window.show()
                    } else if self.window.tray_ready {
                        self.window.hide()
                    } else {
                        unsafe {
                            ShowWindow(self.window.hwnd, SW_MINIMIZE);
                        }
                    }
                }
                _ => (),
            },
            glifo::project::PREPARE_MONITOR => {
                // A remote request can only populate a preview. Applying remains a local click.
                if self.window.visible()
                    && !self.displays.busy()
                    && let Some(i) = self
                        .displays
                        .screens
                        .iter()
                        .position(|s| s.monitor.number == msg.wParam)
                    && let Ok(editor) = Editor::open()
                    && editor.session.fingerprint() == msg.lParam
                {
                    self.displays.wide = false;
                    self.displays.selected = i;
                    self.displays.editor = Some(editor);
                    self.action(Action::Edit(Edit::Export));
                }
            }
            window::DISPLAYS_CHANGED => self.layout_changed = true,
            window::CLOSE => {
                if !self.window.tray_ready {
                    return false;
                }
                self.window.hide();
            }
            window::REOPEN => self.window.show(),
            window::TRAY => match msg.lParam as u32 {
                WM_LBUTTONUP => self.window.show(),
                WM_RBUTTONUP => match self.window.menu(self.displays.all_paused()) {
                    1 => self.window.show(),
                    2 => {
                        self.displays.pause_all();
                        self.window.refresh = true;
                    }
                    3 => return false,
                    _ => (),
                },
                _ => (),
            },
            WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP => {
                if msg.message == WM_LBUTTONDOWN
                    && !self.displays.preferences
                    && self.displays.editor.is_none()
                    && let Some(preview) = &mut self.preview
                    && let Some(point) = self
                        .panel
                        .preview_point(msg.lParam as i16 as i32, (msg.lParam >> 16) as i16 as i32)
                {
                    preview.pending = Some(point);
                }
                let hit = self
                    .panel
                    .hit(msg.lParam as i16 as i32, (msg.lParam >> 16) as i16 as i32);
                if msg.message == WM_LBUTTONDOWN
                    || (msg.message == WM_MOUSEMOVE && msg.wParam & 1 == 0)
                {
                    self.displays.controls.dragging = None;
                }
                if msg.message == WM_LBUTTONDOWN
                    && let Some(Action::Visual(Change::Slider(p))) = hit
                {
                    unsafe {
                        SetCapture(self.window.hwnd);
                    }
                    self.displays.controls.dragging = Some(p);
                }
                if let Some(p) = self.displays.controls.dragging {
                    let value = self.panel.slider_value(p, msg.lParam as i16 as i32);
                    if p.value(&self.displays.current().draft.visual) != value {
                        self.action(Action::Visual(Change::Value(p, value)));
                    }
                    if msg.message == WM_LBUTTONUP {
                        self.displays.controls.dragging = None;
                        unsafe {
                            ReleaseCapture();
                        }
                        self.window.refresh = true;
                    }
                    return true;
                }
                if hit != self.panel.hover {
                    self.panel.hover = hit;
                    self.window.refresh = true;
                }
                if msg.message == WM_LBUTTONUP
                    && let Some(a) = hit
                {
                    self.action(a);
                }
                unsafe {
                    SetCursor(LoadCursorW(
                        null_mut(),
                        if hit.is_some() { IDC_HAND } else { IDC_ARROW },
                    ));
                }
            }
            WM_MOUSEWHEEL if self.displays.browsing() => {
                let c = &self.displays.catalog;
                let next = if ((msg.wParam >> 16) as i16) > 0 {
                    c.page.saturating_sub(1)
                } else {
                    c.page + 1
                };
                self.action(Action::Browse(Browse::Page(next)));
            }
            WM_KEYDOWN if self.displays.browsing() && self.displays.catalog.focus => {
                self.window.dispatch(msg)
            }
            WM_CHAR if self.displays.browsing() && self.displays.catalog.focus => {
                if let Some(ch) = char::from_u32(msg.wParam as u32) {
                    self.action(Action::Browse(Browse::Type(ch)))
                }
            }
            WM_KEYDOWN if self.displays.current().rotation.typing.is_some() => {
                self.window.dispatch(msg)
            }
            WM_CHAR if self.displays.current().rotation.typing.is_some() => {
                if let Some(ch) = char::from_u32(msg.wParam as u32) {
                    self.action(Action::List(ListCmd::Type(ch)))
                }
            }
            WM_KEYDOWN if self.displays.controls.input.is_some() => self.window.dispatch(msg),
            WM_CHAR if self.displays.controls.input.is_some() => {
                if let Some(ch) = char::from_u32(msg.wParam as u32) {
                    self.action(Action::Visual(Change::Type(ch)))
                }
            }
            WM_CHAR
                if !self.displays.preferences
                    && self.displays.editor.as_ref().is_some_and(|e| e.typing) =>
            {
                if let Some(ch) = char::from_u32(msg.wParam as u32) {
                    self.action(Action::Edit(Edit::Char(ch)))
                }
            }
            WM_KEYDOWN if self.displays.preferences => {
                if msg.wParam == 0x1b {
                    self.action(Action::Preferences)
                }
            }
            WM_KEYDOWN if self.displays.expanded => {
                if msg.lParam & (1 << 30) == 0 {
                    match msg.wParam {
                        0x1b | 0x0d => self.action(Action::Expand),
                        0x20 => self.action(Action::Pause),
                        _ => (),
                    }
                }
            }
            WM_KEYDOWN if self.displays.editor.is_some() => {
                if self.displays.editor.as_ref().unwrap().typing {
                    self.window.dispatch(msg)
                } else {
                    match msg.wParam {
                        0x5a | 0x59 if unsafe { GetKeyState(VK_CONTROL as i32) } < 0 => self
                            .action(Action::Edit(if msg.wParam == 0x5a {
                                Edit::Undo
                            } else {
                                Edit::Redo
                            })),
                        0x1b => self.action(Action::Edit(Edit::Exit)),
                        0x20 => self.action(Action::Edit(Edit::Play)),
                        0x25 | 0x27 => {
                            let e = self.displays.editor.as_ref().unwrap();
                            let t = if msg.wParam == 0x25 {
                                e.time.saturating_sub(33)
                            } else {
                                e.time + 33
                            };
                            self.action(Action::Edit(Edit::Seek(t)))
                        }
                        _ => self.window.dispatch(msg),
                    }
                }
            }
            WM_KEYDOWN if msg.lParam & (1 << 30) == 0 => match msg.wParam {
                0x25 | 0x27 if self.displays.controls.visible => {
                    if let Some(Action::Visual(Change::Slider(p))) = self.panel.hover {
                        let v = p.value(&self.displays.current().draft.visual);
                        self.action(Action::Visual(Change::Value(
                            p,
                            v + if msg.wParam == 0x25 { -1 } else { 1 },
                        )));
                    }
                }
                0x09 => self.action(Action::Select(
                    (self.displays.selected + 1) % self.displays.screens.len(),
                )),
                0x46 if self.displays.browsing()
                    && unsafe { GetKeyState(VK_CONTROL as i32) } < 0 =>
                {
                    self.action(Action::Browse(Browse::Search))
                }
                0x74 => {
                    self.panel.release_images();
                    self.action(Action::Browse(Browse::Refresh));
                }
                0x31..=0x39 if self.displays.browsing() => {
                    let id = self
                        .displays
                        .catalog
                        .visible()
                        .nth(msg.wParam - 0x31)
                        .map(|e| e.id);
                    if let Some(id) = id {
                        self.action(Action::Scene(id));
                    }
                }
                0x21 | 0x22 if self.displays.browsing() => {
                    let c = &self.displays.catalog;
                    let n = c.pages();
                    self.action(Action::Browse(Browse::Page(
                        (c.page + if msg.wParam == 0x21 { n - 1 } else { 1 }) % n,
                    )));
                }
                0x31..=0x35 => {
                    if let Some(id) = self
                        .displays
                        .catalog
                        .compact_scene(self.displays.current().page, msg.wParam - 0x31)
                    {
                        self.action(Action::Scene(id));
                    }
                }
                0x21 | 0x22 if !self.displays.controls.visible => {
                    let cat = &self.displays.catalog;
                    let page = cat.compact_page(self.displays.current().page);
                    let (base, count) = if page >= PAGES {
                        (PAGES, cat.file_pages())
                    } else {
                        (0, PAGES)
                    };
                    let step = if msg.wParam == 0x21 { count - 1 } else { 1 };
                    self.action(Action::Page(base + (page - base + step) % count));
                }
                0x20 => self.action(Action::Pause),
                0x0d if unsafe { GetKeyState(VK_CONTROL as i32) } < 0 => {
                    self.action(Action::ApplyEach)
                }
                0x0d if self.displays.playlists => self.action(Action::List(ListCmd::Toggle)),
                0x1b if self.displays.playlists => self.action(Action::Edit(Edit::Exit)),
                0x0d => self.action(Action::Apply),
                0x1b if self.displays.controls.live() => {
                    self.action(Action::Visual(Change::Page(false)))
                }
                0x1b if self.displays.catalog.detail && !self.displays.wide => {
                    self.action(Action::Browse(Browse::Home))
                }
                0x1b => {
                    if self.window.tray_ready {
                        self.window.hide();
                    } else {
                        return false;
                    }
                }
                _ => self.window.dispatch(msg),
            },
            _ => self.window.dispatch(msg),
        }
        true
    }

    fn poll_desktop(&mut self) {
        if self
            .displays
            .applied_all_until
            .is_some_and(|until| Instant::now() >= until)
        {
            self.displays.applied_all_until = None;
            self.window.refresh = true;
        }
        if self.window.visible()
            && let Some(editor) = &mut self.displays.editor
            && editor.sync()
        {
            self.window.refresh = true
        }
        if let Some((key, rx)) = self.displays.import.take() {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => self.displays.import = Some((key, rx)),
                Err(_) => window::message(t::interrupted()),
                Ok(Err(e)) => window::message(&e.to_string()),
                Ok(Ok(asset)) => {
                    if let Some(editor) = &mut self.displays.editor {
                        if let Err(e) = editor.add_clip(&asset) {
                            window::message(&e.to_string());
                        }
                    } else if let Some(screen) = self.displays.target_for_import(&key) {
                        screen.rotation.following = false;
                        screen.draft.scene = asset.id;
                        screen.draft.speed = 1;
                        screen.draft.fps = 4;
                        screen.asset = Some(asset);
                        let id = screen.draft.scene;
                        self.displays.catalog.refresh();
                        self.displays.catalog.reveal(id);
                        let page = self.displays.catalog.file_page(id);
                        if let Some(screen) = self.displays.target_for_import(&key) {
                            screen.page = page;
                        }
                        self.panel.release_images();
                        self.preview = None;
                    }
                }
            }
            self.window.refresh = true;
        }
        if std::mem::take(&mut self.layout_changed)
            || unsafe { GetSystemMetrics(SM_CMONITORS) } as usize != self.displays.screens.len()
        {
            let was_active = self.displays.any_active();
            let monitors = desktop::monitors();
            if monitors.is_empty() {
                self.layout_changed = true;
                return;
            }
            self.displays.reconcile(monitors);
            self.preview = None;
            self.window.refresh = true;
            if was_active && !self.displays.any_active() {
                self.window.set_tray(false);
                self.window.show();
            }
        }
        let foreground = desktop::foreground();
        let game =
            self.displays.daily.games && self.displays.any_active() && daily::fullscreen_game();
        self.preview_covered = self.displays.screens.iter().any(|screen| {
            self.window.on_monitor(&screen.monitor) && foreground.covers(&screen.monitor)
        });
        let selected = self.displays.live_index();
        let adaptive = self.displays.daily.adaptive;
        let editing = self.displays.editor.is_some();
        for (i, screen) in self.displays.rendering_mut().iter_mut().enumerate() {
            if screen
                .wallpaper
                .as_ref()
                .is_some_and(|w| !w.surface.valid())
            {
                screen.suspend();
                self.window.refresh = true;
            }
            if screen.reconnect(Instant::now()) {
                self.window.refresh = true;
            }
            if let Some(wall) = &mut screen.wallpaper {
                let coverage = wall
                    .surface
                    .coverage(&foreground, wall.player.settings.auto_pause);
                let sleep = game || (wall.player.settings.auto_pause && coverage == 100);
                let rate = wall.player.settings.effective_fps(coverage, adaptive);
                if screen.sleeping != sleep || wall.player.rate != rate {
                    wall.player.rate = rate;
                    screen.sleeping = sleep;
                    self.window.refresh = true;
                }
            }
            if screen.rotate(Instant::now()) && Some(i) == selected {
                if !editing
                    && screen.rotation.following
                    && let Some(preview) = &mut self.preview
                {
                    preview.advance(screen.draft, &screen.asset, screen.rotation.list.transition);
                }
                self.window.refresh = true;
            }
        }
        if !self.window.tray_ready && self.displays.any_active() {
            self.window.set_tray(true);
            if !self.window.tray_ready && !self.window.visible() {
                self.window.show();
            }
        }
    }

    fn spectrum(&mut self, now: Instant) -> Option<[f32; 32]> {
        let d = &self.displays;
        let selected = d.current();
        let active = d
            .rendering()
            .iter()
            .any(|s| s.audio && !s.paused && !s.sleeping && s.active().is_some())
            || (selected.audio
                && !selected.paused
                && d.editor.is_none()
                && !d.preferences
                && self.window.visible()
                && !(self.preview_covered && selected.draft.auto_pause));
        if !active {
            self.output = None;
            return None;
        }
        let result = if let Some(output) = &mut self.output {
            output.sample(now)
        } else {
            audio::Output::open()
                .and_then(|stream| self.output.insert(Box::new(stream)).sample(now))
        };
        match result {
            Ok(levels) => Some(levels),
            Err(e) => {
                self.output = None;
                if let Some(w) = &mut self.displays.panorama {
                    w.audio = false;
                }
                for screen in &mut self.displays.screens {
                    screen.audio = false
                }
                self.window.refresh = true;
                window::message(&t::no_audio(e));
                None
            }
        }
    }

    fn poll_inputs(&mut self, now: Instant, live: bool) -> glifo::interaction::Readings {
        use glifo::settings::Interaction;
        let d = &self.displays;
        let mut requested = Interaction::default();
        let mut include = |cfg: Interaction| {
            requested.light |= cfg.pointer();
            requested.cpu |= cfg.cpu;
            requested.ram |= cfg.ram;
            requested.gpu |= cfg.gpu;
            requested.clock |= cfg.clock;
        };
        let selected = d.current();
        if self.window.visible()
            && !d.preferences
            && d.editor.is_none()
            && !selected.paused
            && !(self.preview_covered && selected.draft.auto_pause)
        {
            include(selected.draft.interaction);
        }
        for (i, s) in d.rendering().iter().enumerate() {
            if !s.paused
                && !s.sleeping
                && let Some(applied) = s.active()
            {
                include(
                    appearance::live_settings(applied, s.draft, live && Some(i) == d.live_index())
                        .interaction,
                )
            }
        }
        if requested.light {
            self.pointer.poll(self.window.hwnd, &self.panel)
        } else {
            self.pointer = Default::default()
        }
        self.meters.sample(now, requested)
    }

    fn draw(&mut self, now: Instant, mut wake: Instant) -> Instant {
        let spectrum = self.spectrum(now);
        // Render first, then submit back-to-back. Displays with the same limit
        // share the earliest next wake even after a pause or separate Apply.
        let mut deadlines = [None::<Instant>; FPS.len()];
        let live = self.displays.controls.live()
            && !self.displays.preferences
            && self.displays.editor.is_none()
            && self.window.visible();
        let readings = self.poll_inputs(now, live);
        let selected = self.displays.live_index();
        for (i, screen) in self.displays.rendering_mut().iter_mut().enumerate() {
            if let Some(wall) = &mut screen.wallpaper {
                let cfg = appearance::live_settings(
                    wall.applied,
                    screen.draft,
                    live && Some(i) == selected,
                );
                wall.player.configure(cfg);
                let idle = screen.paused || screen.sleeping;
                let (cursor, click) = self.pointer.local(&screen.monitor);
                wall.pending = wall.player.tick_input(
                    now,
                    idle,
                    Input {
                        readings,
                        cursor,
                        click,
                        spectrum: spectrum.filter(|_| screen.audio),
                        ..Default::default()
                    },
                ) || wall.surface.needs_paint();
                if !idle {
                    let next = &mut deadlines[wall.player.rate];
                    *next = Some(next.unwrap_or(wall.player.next).min(wall.player.next));
                    wake = wake.min(wall.player.next);
                }
            }
        }
        for screen in self.displays.rendering_mut() {
            if let Some(wall) = &mut screen.wallpaper {
                if !screen.paused && !screen.sleeping {
                    wall.player.next = deadlines[wall.player.rate].unwrap();
                }
                if wall.pending {
                    wall.surface.present(&mut wall.player.frame);
                }
            }
        }
        if self.window.visible() {
            if self.displays.preferences {
                if self.window.refresh {
                    let preview = self
                        .preview
                        .get_or_insert_with(|| Player::new(Settings::default(), 1152, 648));
                    self.window
                        .paint(&mut self.panel, &preview.frame, &self.displays);
                }
                return wake;
            }
            if let Some(e) = &mut self.displays.editor {
                let preview = self.preview.get_or_insert_with(|| {
                    self.window.refresh = true;
                    Player::with_frame(Settings::default(), Frame::new(1280, 720, 4))
                });
                let idle = self.preview_covered;
                let paint = e.tick(now, &mut preview.frame, self.window.refresh, idle);
                wake = e.wake(wake, idle);
                if paint {
                    self.window
                        .paint(&mut self.panel, &preview.frame, &self.displays)
                }
                return wake;
            }
            let screen = self.displays.current();
            let (w, h) = self.displays.preview_size();
            if self
                .preview
                .as_ref()
                .is_some_and(|p| (p.frame.width, p.frame.height) != (w, h))
            {
                self.preview = None;
            }
            let preview = self.preview.get_or_insert_with(|| {
                self.window.refresh = true;
                let mut p = Player::new(screen.draft, w, h);
                p.set_asset(screen.asset.clone());
                p
            });
            let idle = screen.paused || (self.preview_covered && screen.draft.auto_pause);
            if preview.tick_input(
                now,
                idle,
                Input {
                    readings,
                    cursor: self.pointer.preview,
                    spectrum: spectrum.filter(|_| screen.audio),
                    ..Default::default()
                },
            ) || self.window.refresh
            {
                self.window
                    .paint(&mut self.panel, &preview.frame, &self.displays);
            }
            if !idle {
                wake = wake.min(preview.next);
            }
        } else if self.preview.take().is_some() {
            self.panel.release_images();
        }
        wake
    }
}

pub fn run(window: Window, prefs: daily::Daily) {
    let panel = Panel::new(window.scale);
    let Some(displays) = Displays::new(desktop::monitors()) else {
        window::message(t::no_monitor());
        return;
    };
    let mut studio = Studio {
        pointer: Default::default(),
        meters: Default::default(),
        output: None,
        window,
        panel,
        preview: None,
        preview_covered: false,
        layout_changed: false,
        displays,
    };
    studio.displays.daily = prefs;
    if studio.displays.daily.hotkeys
        && let Err(e) = daily::register(studio.window.hwnd)
    {
        studio.displays.daily.hotkeys = false;
        window::message(&e.to_string());
    }
    let login = std::env::args_os().any(|flag| flag == "--login");
    let prefs = &studio.displays.daily;
    for screen in &mut studio.displays.screens {
        screen.restore(prefs);
    }
    studio.displays.restore_panorama();
    studio.window.set_tray(studio.displays.any_active());
    if !login || !studio.window.tray_ready {
        studio.window.show();
    }
    let mut poll = Instant::now();
    loop {
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if !studio.event(&msg) {
                if studio.displays.daily.hotkeys {
                    daily::unregister(studio.window.hwnd)
                }
                return;
            }
        }
        let now = Instant::now();
        if now >= poll {
            studio.poll_desktop();
            poll = now + Duration::from_millis(500);
        }
        let wake = studio.draw(Instant::now(), poll);
        let ms = wake
            .saturating_duration_since(Instant::now())
            .as_micros()
            .div_ceil(1000) as u32;
        unsafe {
            MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) struct TestClip(std::path::PathBuf);
    impl Drop for TestClip {
        fn drop(&mut self) {
            std::fs::remove_file(&self.0).unwrap();
            std::fs::remove_dir(self.0.parent().unwrap()).unwrap();
        }
    }
    pub(crate) fn media_preview(d: &mut Displays, frame: &mut Frame) -> Option<TestClip> {
        use std::fs;
        let tmp = std::env::temp_dir().join(format!(
            "glifo-layout-clip-{}-{}",
            std::process::id(),
            d.wide
        ));
        let fixture = std::env::var_os("GLIFO_MEDIA_FIXTURE").map(std::path::PathBuf::from);
        let file = tmp.join("Horizonte.glifo");
        if fixture.is_none() {
            fs::create_dir(&tmp).unwrap();
            let mut clip = glifo::clip::Clip::new(160, 60).unwrap();
            clip.push(
                1000,
                &(0..9600)
                    .map(|i| {
                        if (i / 160 + i % 160) % 9 == 0 {
                            0x40ff8855
                        } else {
                            0x2b3399ee
                        }
                    })
                    .collect::<Vec<_>>(),
            )
            .unwrap();
            clip.save(&file).unwrap();
        }
        let path = fixture.as_ref().unwrap_or(&file);
        d.catalog.scan(path.parent());
        let id = media::id(path);
        let page = d.catalog.file_page(id);
        let asset = Arc::new(Asset {
            name: path.file_stem().unwrap().to_string_lossy().into_owned(),
            clip: glifo::clip::Clip::load(path).unwrap(),
            id,
        });
        let screen = d.current_mut();
        screen.draft.scene = id;
        screen.asset = Some(asset.clone());
        screen.page = page;
        d.edit(Action::Fit(1));
        assert_eq!(d.current().draft.fit, glifo::clip::Fit::Cover);
        asset.clip.render_fit(frame, 0, d.current().draft.fit);
        d.catalog.reveal(id);
        fixture.is_none().then(|| TestClip(file))
    }
    pub(crate) fn two_displays() -> Displays {
        let mut displays = Displays::new(
            (0..2)
                .map(|i| Monitor {
                    key: format!("test-{i}"),
                    number: i + 1,
                    primary: i == 0,
                    x: 1920 * i as i32,
                    y: 0,
                    width: 1920,
                    height: 1080,
                })
                .collect(),
        )
        .unwrap();
        for screen in &mut displays.screens {
            screen.draft = Settings::default();
            screen.page = 0;
        }
        displays
    }

    #[test]
    fn apply_all_broadcasts_the_selected_draft_in_both_directions() {
        let mut d = two_displays();
        d.screens[0].paused = true;
        d.edit(Action::Select(1));
        d.edit(Action::Scene(11));
        d.edit(Action::Pitch(1));
        d.edit(Action::Speed(2));
        d.edit(Action::Fps(3));
        d.edit(Action::Audio);
        d.screens[1].draft.visual.glow = 70;
        d.screens[1].draft.interaction.ripple = true;
        let expected = d.current().draft;
        let mut players = [
            Player::new(Settings::default(), 320, 180),
            Player::new(
                Settings {
                    scene: 5,
                    ..Settings::default()
                },
                480,
                270,
            ),
        ];
        for selected in [1, 0] {
            d.edit(Action::Select(selected));
            let mut applied = Vec::new();
            let errors = d.apply_all(Action::ApplyAll, |screen| {
                let player = &mut players[screen.monitor.number - 1];
                player.select(screen.draft, &screen.asset);
                applied.push(screen.monitor.key.clone());
                assert!(screen.audio);
                Ok(())
            });
            assert!(errors.is_empty());
            assert_eq!(applied, ["test-0", "test-1"]);
            assert!(d.applied_all_until.is_some());
            assert!(d.screens.iter().all(|s| s.draft == expected && s.page == 2));
            assert!(
                players
                    .iter()
                    .all(|p| p.settings == expected && p.frame.pitch() == 9)
            );
            assert_eq!(d.selected, selected);
            assert!(d.screens[0].paused && !d.screens[1].paused);
        }
        d.edit(Action::Scene(1));
        assert_eq!(d.screens[1].draft, expected);
    }

    #[test]
    fn apply_all_shares_the_import_even_when_an_old_clip_has_the_same_id() {
        fn asset(color: u32) -> Arc<Asset> {
            let mut clip = glifo::clip::Clip::new(1, 1).unwrap();
            clip.push(1000, &[color]).unwrap();
            Arc::new(Asset {
                name: "gato".into(),
                clip,
                id: glifo::settings::CUSTOM,
            })
        }
        let mut d = two_displays();
        let new = asset(0x40ff8800);
        d.screens[0].draft.scene = new.id;
        d.screens[0].asset = Some(new.clone());
        let mut player = Player::new(d.current().draft, 320, 180);
        player.set_asset(Some(asset(0x4000ff00)));
        player.tick(Instant::now(), true);
        let old = player.frame.pixels().to_vec();
        assert!(
            d.apply_all(Action::ApplyAll, |s| {
                if s.monitor.number == 2 {
                    player.select(s.draft, &s.asset)
                }
                Ok(())
            })
            .is_empty()
        );
        assert!(
            d.screens
                .iter()
                .all(|s| Arc::ptr_eq(s.asset.as_ref().unwrap(), &new))
        );
        assert!(player.tick(Instant::now(), true));
        assert_ne!(old, player.frame.pixels());
        d.edit(Action::Scene(4));
        assert!(d.apply_all(Action::ApplyAll, |_| Ok(())).is_empty());
        assert!(
            d.screens
                .iter()
                .all(|s| s.asset.is_none() && s.draft.scene == 4)
        );
    }

    #[test]
    fn apply_each_keeps_separate_wallpapers() {
        let mut d = two_displays();
        d.edit(Action::Scene(8));
        d.edit(Action::Select(1));
        d.edit(Action::Scene(13));
        let mut applied = Vec::new();
        assert!(
            d.apply_all(Action::ApplyEach, |s| {
                applied.push(s.draft.scene);
                Ok(())
            })
            .is_empty()
        );
        assert_eq!(applied, [8, 13]);
    }

    #[test]
    fn apply_all_reports_the_failing_screen_and_keeps_its_draft() {
        let mut d = two_displays();
        d.edit(Action::Select(1));
        d.edit(Action::Scene(13));
        let mut visits = 0;
        let errors = d.apply_all(Action::ApplyAll, |s| {
            visits += 1;
            if s.monitor.number == 1 {
                Err("falha".to_owned())
            } else {
                Ok(())
            }
        });
        assert_eq!(visits, 2);
        assert_eq!(errors, ["Tela 1 — falha"]);
        assert!(d.applied_all_until.is_none());
        assert_eq!(d.screens[0].draft, Settings::default());
        assert_eq!(d.screens[1].draft.scene, 13);
    }

    #[test]
    fn audio_is_session_only_and_works_on_other_scenes() {
        let mut d = two_displays();
        let mut player = Player::new(Settings::default(), 640, 360);
        let now = Instant::now();
        player.tick(now, true);
        let original = player.frame.pixels().to_vec();
        player.dirty = true;
        player.tick_input(
            now,
            true,
            Input {
                spectrum: Some([0.8; 32]),
                ..Default::default()
            },
        );
        assert_ne!(original, player.frame.pixels());
        d.edit(Action::Audio);
        assert!(d.current().audio);
        d.edit(Action::Audio);
        let eq = SCENES.iter().position(|s| *s == Scene::Equalizer).unwrap();
        d.edit(Action::Scene(eq));
        d.edit(Action::Audio);
        assert!(d.current().audio && !d.screens[1].audio);
        let mut frame = Frame::new(640, 360, 4);
        Scene::Equalizer.render_with_audio(&mut frame, 1., Some(&[0.; 32]));
        let silent = frame.pixels().to_vec();
        Scene::Equalizer.render_with_audio(&mut frame, 1., Some(&[1.; 32]));
        assert_ne!(silent, frame.pixels());
        d.edit(Action::Audio);
        assert!(!d.current().audio);
    }
    #[test]
    fn browsing_keeps_each_monitors_scene_and_page_independent() {
        let mut d = two_displays();
        for i in 0..SCENES.len() {
            let original = d.current().draft;
            d.edit(Action::Page(i / PAGE_SIZE));
            assert_eq!(original, d.current().draft);
            d.edit(Action::Scene(i));
            assert_eq!(d.current().draft.scene, i);
            assert_eq!(d.current().page, i / PAGE_SIZE);
        }
        d.edit(Action::Select(1));
        assert_eq!(d.current().page, 0);
        assert_eq!(d.current().draft, Settings::default());
        d.edit(Action::Select(0));
        assert_eq!(d.current().page, PAGES - 1);
    }

    #[test]
    fn performance_presets_only_change_the_selected_draft_rate_and_pitch() {
        let mut d = two_displays();
        d.edit(Action::Speed(2));
        d.edit(Action::Profile(0));
        assert_eq!(
            (
                d.current().draft.fps,
                d.current().draft.pitch,
                d.current().draft.speed
            ),
            (0, 1, 2)
        );
        assert_eq!(d.screens[1].draft, Settings::default());
        d.edit(Action::Profile(2));
        assert_eq!((d.current().draft.fps, d.current().draft.pitch), (4, 0));
    }
    #[test]
    fn restore_does_not_apply_a_fallback_for_missing_profiles() {
        let mut d = two_displays();
        let mut m = d.screens[1].monitor.clone();
        m.key = format!("unsaved-{}", std::process::id());
        d.daily.restore = true;
        d.daily.remember(&m.key, true);
        d.reconcile(vec![m]);
        assert!(!d.any_active());
    }
    #[test]
    fn recovery_preserves_applied_scene_until_removed() {
        let mut d = two_displays();
        let screen = &mut d.screens[0];
        let saved = screen.draft;
        screen.draft.scene = 2;
        let mut job = Retry::new(saved, None);
        let now = Instant::now();
        for _ in 0..10 {
            job.defer(now)
        }
        assert_eq!(job.next - now, Duration::from_secs(30));
        screen.retry = Some(job);
        assert!(!screen.reconnect(now));
        assert_eq!(screen.retry.as_ref().unwrap().cfg.scene, 0);
        assert!(d.any_active());
        d.edit(Action::Remove);
        assert!(!d.any_active());
        assert_eq!(d.current().draft.scene, 2);
    }
    #[test]
    fn changing_layout_preserves_selection_and_drafts_by_device() {
        let mut d = two_displays();
        d.edit(Action::Select(1));
        d.edit(Action::Scene(4));
        let first = d.screens[0].monitor.clone();
        let mut second = d.screens[1].monitor.clone();
        second.x = -1920;
        d.reconcile(vec![second.clone(), first.clone()]);
        assert_eq!(d.selected, 0);
        assert_eq!(d.current().monitor, second);
        assert_eq!(d.current().draft.scene, 4);
        d.reconcile(vec![first.clone()]);
        assert_eq!(d.current().monitor, first);
        assert_eq!(d.current().draft, Settings::default());
        assert_eq!(d.screens.len(), 1);
    }
    #[test]
    fn edits_and_pauses_are_independent() {
        let mut d = two_displays();
        d.edit(Action::Scene(1));
        d.edit(Action::Pause);
        d.edit(Action::Select(1));
        d.edit(Action::Scene(4));
        d.edit(Action::Pitch(2));
        d.edit(Action::Fps(0));
        d.edit(Action::Auto);
        assert!(!d.current().paused);
        let secondary = d.current().draft;
        d.edit(Action::Select(0));
        assert!(d.current().paused);
        assert_eq!(
            d.current().draft,
            Settings {
                scene: 1,
                ..Default::default()
            }
        );
        d.edit(Action::Remove);
        d.edit(Action::Select(1));
        assert_eq!(d.current().draft, secondary);
    }

    #[test]
    #[ignore = "requires a Windows desktop"]
    fn hidden_studio_lifecycle() {
        let mut window = Window::open().unwrap().expect("Glifo already open");
        let hwnd = window.hwnd;
        assert!(!window.visible());
        let mut panel = Panel::new(window.scale);
        let displays = two_displays();
        let mut preview = Player::new(displays.current().draft, 1152, 648);
        preview.tick(Instant::now(), false);
        window.paint(&mut panel, &preview.frame, &displays);
        let mut studio = Studio {
            pointer: Default::default(),
            meters: Default::default(),
            output: None,
            window,
            panel,
            preview: Some(preview),
            preview_covered: false,
            layout_changed: false,
            displays,
        };
        let scale = studio.window.scale;
        let mouse = |message, x: i32, y: i32| MSG {
            hwnd,
            message,
            wParam: usize::from(message != WM_LBUTTONUP),
            lParam: (((y as f32 * scale).round() as isize) << 16)
                | (x as f32 * scale).round() as isize,
            ..Default::default()
        };
        assert!(studio.event(&mouse(WM_LBUTTONUP, 750, 35)));
        assert!(studio.displays.wide);
        assert!(!studio.displays.any_active());
        let (w, h) = studio.displays.current().preview_size();
        studio.preview = Some(Player::new(studio.displays.current().draft, w, h));
        studio.window.paint(
            &mut studio.panel,
            &studio.preview.as_ref().unwrap().frame,
            &studio.displays,
        );
        assert!(studio.event(&mouse(WM_LBUTTONUP, 367, 35)));
        assert!(!studio.displays.wide);
        assert!(studio.displays.playlists);
        studio.preview = Some(Player::new(studio.displays.current().draft, 1152, 648));
        studio.window.paint(
            &mut studio.panel,
            &studio.preview.as_ref().unwrap().frame,
            &studio.displays,
        );
        assert_eq!(
            studio
                .panel
                .hit((650. * scale) as i32, (550. * scale) as i32),
            Some(Action::List(ListCmd::Add))
        );
        assert!(studio.event(&mouse(WM_LBUTTONUP, 250, 35)));
        assert!(!studio.displays.playlists);
        studio.preview = Some(Player::new(studio.displays.current().draft, 1152, 648));
        studio.window.paint(
            &mut studio.panel,
            &studio.preview.as_ref().unwrap().frame,
            &studio.displays,
        );
        assert!(studio.displays.browsing());
        assert_eq!(studio.displays.preview_size(), (768, 432));
        assert!(studio.event(&mouse(WM_LBUTTONUP, 450, 114)));
        assert!(studio.displays.catalog.focus);
        for ch in "orbita\r".chars() {
            assert!(studio.event(&MSG {
                hwnd,
                message: WM_CHAR,
                wParam: ch as usize,
                ..Default::default()
            }));
        }
        assert!(!studio.displays.catalog.focus);
        assert!(!studio.displays.any_active());
        assert!(studio.event(&MSG {
            hwnd,
            message: WM_KEYDOWN,
            wParam: 0x31,
            ..Default::default()
        }));
        assert_eq!(studio.displays.current().draft.scene, 0);
        studio.action(Action::Browse(Browse::Clear));
        for (key, scene) in [(0x39, 5), (0x31, 0)] {
            assert!(studio.event(&MSG {
                hwnd,
                message: WM_KEYDOWN,
                wParam: key,
                ..Default::default()
            }));
            assert_eq!(studio.displays.current().draft.scene, scene);
        }
        assert!(studio.event(&mouse(WM_LBUTTONUP, 950, 522)));
        assert!(!studio.displays.browsing());
        assert_eq!(studio.displays.preview_size(), (1152, 648));
        studio.window.paint(
            &mut studio.panel,
            &studio.preview.as_ref().unwrap().frame,
            &studio.displays,
        );
        assert!(studio.event(&mouse(WM_LBUTTONUP, 1066, 132)));
        assert!(studio.displays.controls.interactive);
        studio.window.paint(
            &mut studio.panel,
            &studio.preview.as_ref().unwrap().frame,
            &studio.displays,
        );
        assert!(studio.event(&mouse(WM_LBUTTONUP, 1085, 251)));
        assert!(studio.displays.current().draft.interaction.ripple);
        assert!(studio.event(&mouse(WM_LBUTTONDOWN, 404, 308)));
        let (x, y) = studio.preview.as_ref().unwrap().pending.unwrap();
        assert!((x - 0.5).abs() < 0.01 && (y - 0.5).abs() < 0.01);
        assert!(studio.event(&mouse(WM_LBUTTONUP, 969, 132)));
        assert!(studio.displays.controls.visible);
        studio.window.paint(
            &mut studio.panel,
            &studio.preview.as_ref().unwrap().frame,
            &studio.displays,
        );
        assert!(studio.event(&mouse(WM_LBUTTONDOWN, 950, 335)));
        assert!(studio.event(&mouse(WM_MOUSEMOVE, 1024, 335)));
        assert!((74..=76).contains(&studio.displays.current().draft.visual.glow));
        assert!(studio.event(&mouse(WM_LBUTTONUP, 1090, 335)));
        assert_eq!(studio.displays.current().draft.visual.glow, 100);
        assert!(studio.displays.controls.dragging.is_none());
        assert!(studio.event(&mouse(WM_LBUTTONUP, 180, 653)));
        assert!(studio.displays.current().draft.visual.palette.is_some());
        assert!(studio.event(&mouse(WM_LBUTTONUP, 1050, 37)));
        assert_eq!(studio.displays.selected, 1);
        assert_eq!(studio.displays.current().draft, Settings::default());
        assert_eq!(studio.displays.screens[0].draft.visual.glow, 100);
        for key in [0x1b, 0x22, 0x22, 0x35] {
            assert!(studio.event(&MSG {
                hwnd,
                message: WM_KEYDOWN,
                wParam: key,
                ..Default::default()
            }));
        }
        assert_eq!(studio.displays.current().draft.scene, 14);
        assert!(studio.output.is_none());
        for key in [0x22, 0x31, 0x35] {
            assert!(studio.event(&MSG {
                hwnd,
                message: WM_KEYDOWN,
                wParam: key,
                ..Default::default()
            }));
        }
        assert_eq!(
            SCENES[studio.displays.current().draft.scene],
            Scene::SixSeven
        );
        for key in [0x22, 0x32, 0x35, 0x20] {
            assert!(studio.event(&MSG {
                hwnd,
                message: WM_KEYDOWN,
                wParam: key,
                ..Default::default()
            }));
        }
        assert_eq!(studio.displays.current().draft.scene, 4);
        assert!(studio.displays.current().paused);
        assert!(!studio.displays.any_active());
        let now = Instant::now();
        let wake = now + Duration::from_millis(500);
        assert_eq!(studio.draw(now, wake), wake);
        assert!(studio.preview.is_none());
        unsafe {
            SendMessageW(hwnd, WM_CLOSE, 0, 0);
            let mut msg = MSG::default();
            assert_ne!(
                PeekMessageW(&mut msg, hwnd, window::CLOSE, window::CLOSE, PM_REMOVE),
                0
            );
            assert!(!studio.event(&msg));
            drop(studio);
            assert_eq!(IsWindow(hwnd), 0);
        }
    }
    #[test]
    fn ronin_animates_leaves_even_with_a_single_frame_portrait() {
        assert_eq!(SCENES[16], Scene::Ronin);
        let cfg = Settings {
            scene: 16,
            ..Default::default()
        };
        let mut player = Player::new(cfg, 960, 540);
        let start = player.last;
        assert!(player.tick(start, false));
        let first = player.frame.pixels().to_vec();
        assert!(player.tick(start + Duration::from_millis(60), false));
        assert!(first != player.frame.pixels());
        assert_eq!(player.last_frame, None);
        assert!(!player.tick(start + Duration::from_millis(120), true));
        let path = std::env::current_exe()
            .unwrap()
            .with_file_name("Scenes")
            .join("Ronin.glifo");
        if !path.exists() {
            assert!(!cfg.uses_clip());
            return;
        }
        let clip = Scene::Ronin.local_clip().unwrap();
        assert!(cfg.uses_clip());
        assert_eq!(clip.size(), (272, 120));
        assert!(matches!(clip.count(), 1 | 16));
        let mut cover = Frame::new(288, 162, 3);
        clip.render(&mut cover, if clip.count() == 1 { 0 } else { 10 });
        assert_eq!(Scene::Ronin.poster(288, 162).pixels(), cover.pixels());
    }

    #[test]
    fn six_seven_uses_one_library_entry_and_skips_repeated_clip_frames() {
        let scene = SCENES.iter().position(|s| *s == Scene::SixSeven).unwrap();
        let cfg = Settings {
            scene,
            ..Default::default()
        };
        let mut player = Player::new(cfg, 960, 540);
        let start = player.last;
        assert!(player.tick(start, false));
        let path = std::env::current_exe()
            .unwrap()
            .with_file_name("Scenes")
            .join("Six Seven.glifo");
        if !path.exists() {
            assert!(!cfg.uses_clip());
            assert!(player.tick(start + Duration::from_millis(60), false));
            return;
        }
        let clip = Scene::SixSeven.local_clip().unwrap();
        assert!(cfg.uses_clip());
        assert_eq!((clip.count(), clip.duration()), (9, 1260));
        assert_eq!(player.last_frame, Some(0));
        assert!(!player.tick(start + Duration::from_millis(80), false));
        assert!(player.tick(start + Duration::from_millis(160), false));
        assert_eq!(player.last_frame, Some(1));
        let mut cover = Frame::new(288, 162, 3);
        clip.render(&mut cover, 7);
        assert_eq!(Scene::SixSeven.poster(288, 162).pixels(), cover.pixels());
    }

    #[test]
    fn stills_sleep_until_a_toggle_movement_or_click_and_redraw_after_waves() {
        let mut p = Player::new(Settings::default(), 320, 180);
        let mut clip = glifo::clip::Clip::new(1, 1).unwrap();
        clip.push(1000, &[0x40402010]).unwrap();
        p.set_asset(Some(Arc::new(Asset {
            name: "still".into(),
            clip,
            id: glifo::settings::CUSTOM,
        })));
        let t = Instant::now();
        let time = |ms: u64| t + Duration::from_millis(ms);
        assert!(p.tick(t, false));
        let active = Input {
            spectrum: Some([0.8; 32]),
            ..Default::default()
        };
        assert!(p.tick_input(time(10), false, active));
        assert!(!p.tick_input(time(65), false, active));
        assert!(p.tick(time(70), false));
        let mut cfg = p.settings;
        cfg.interaction.ripple = true;
        cfg.interaction.light = true;
        p.configure(cfg);
        let cursor = Input {
            cursor: Some((0.3, 0.5)),
            ..Default::default()
        };
        assert!(p.tick_input(time(100), false, cursor));
        assert!(!p.tick_input(time(160), false, cursor));
        assert!(!p.tick_input(
            time(161),
            false,
            Input {
                click: cursor.cursor,
                ..cursor
            }
        ));
        assert!(p.tick_input(time(225), false, cursor));
        assert!(p.tick_input(time(1400), false, cursor));
        assert!(!p.tick_input(time(1500), false, cursor));
    }
    #[test]
    fn static_clip_does_not_delay_next_animation() {
        let mut clip = glifo::clip::Clip::new(1, 1).unwrap();
        clip.push(1000, &[0x40ff0000]).unwrap();
        let mut p = Player::new(Settings::default(), 320, 180);
        p.set_asset(Some(Arc::new(Asset {
            name: "still".into(),
            clip,
            id: glifo::settings::CUSTOM,
        })));
        let t = Instant::now();
        assert!(p.tick(t, false));
        assert!(!p.tick(t + Duration::from_secs(1), false));
        p.rate = 0;
        let original = p.frame.pixels().to_vec();
        let mut customized = p.settings;
        customized.visual.palette = Some(appearance::palettes()[0].1.map(glifo::visual::Color));
        p.configure(customized);
        assert_eq!(p.rate, 0);
        let still = t + Duration::from_secs(1);
        assert!(p.tick(still, true));
        assert_ne!(p.frame.pixels(), original);
        assert!(!p.tick(still, true));
        p.configure(Settings::default());
        assert!(p.tick(still, true));
        assert_eq!(p.frame.pixels(), original);
        p.rate = p.settings.fps;
        p.set_asset(None);
        let t = Instant::now();
        assert!(p.tick(t, false));
        assert!(p.tick(t + Duration::from_millis(50), false));
    }

    #[test]
    fn pause_skips_frames_but_allows_edits() {
        let mut p = Player::new(Settings::default(), 320, 180);
        let t = Instant::now();
        assert!(p.tick(t, false));
        assert!(!p.tick(t + Duration::from_millis(10), false));
        let stamp = p.time;
        assert!(!p.tick(t + Duration::from_secs(2), true));
        p.configure(Settings {
            pitch: 2,
            ..p.settings
        });
        assert!(p.tick(t + Duration::from_secs(3), true));
        assert_eq!(stamp, p.time);
        assert_eq!(p.frame.pitch(), 12);
    }
}

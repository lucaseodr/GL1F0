use super::media;
use glifo::{Frame, project::*};
use std::{
    io,
    time::{Duration, Instant},
};
use windows_sys::Win32::Foundation::HWND;

pub const COLORS: [u32; 8] = [
    0xffffff, 0x79f2c2, 0x66c9ff, 0xab90ff, 0xf598dc, 0xff6a76, 0xffb664, 0xffea8c,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Enter,
    Exit,
    New,
    Open,
    Save,
    Export,
    Undo,
    Redo,
    Play,
    Seek(u32),
    Duration(i32),
    Key,
    Add(Kind),
    Select(usize),
    Move(i32),
    Delete,
    Toggle,
    Color(u32),
    Effect,
    Adjust(usize, i32),
    Type,
    Char(char),
}
pub struct Editor {
    pub session: Session,
    pub selected: usize,
    pub time: u32,
    pub playing: bool,
    pub typing: bool,
    pub status: String,
    history: Vec<Project>,
    redo: Vec<Project>,
    grid: Vec<u32>,
    last: Instant,
    next: Instant,
}
impl Editor {
    pub fn open() -> io::Result<Self> {
        Self::from_folder(media::folder()?)
    }
    pub(crate) fn from_folder(folder: std::path::PathBuf) -> io::Result<Self> {
        let session = Session::open(folder)?;
        let now = Instant::now();
        Ok(Self {
            selected: session.project().layers.len().saturating_sub(1),
            session,
            time: 0,
            playing: true,
            typing: false,
            status: "Salvamento automático".into(),
            history: vec![],
            redo: vec![],
            grid: vec![],
            last: now,
            next: now,
        })
    }
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn layer(&self) -> Option<&Layer> {
        self.session.project().layers.get(self.selected)
    }
    fn reset(&mut self) {
        self.time = 0;
        self.last = Instant::now();
        self.typing = false;
        self.selected = self.session.project().layers.len().saturating_sub(1);
    }
    pub fn sync(&mut self) -> bool {
        let old = self.session.project().clone();
        match self.session.sync() {
            Ok(false) => false,
            Ok(true) => {
                self.remember(old);
                self.reset();
                self.status = "Atualizado pelo projeto externo".into();
                true
            }
            Err(e) => {
                let s = e.to_string();
                if s == self.status {
                    return false;
                }
                self.status = s;
                true
            }
        }
    }
    fn remember(&mut self, p: Project) {
        if self.history.len() >= 32 {
            self.history.remove(0);
        }
        self.history.push(p);
        self.redo.clear();
    }
    pub fn tick(&mut self, now: Instant, frame: &mut Frame, refresh: bool, idle: bool) -> bool {
        if idle || !self.playing {
            self.last = now
        }
        if !refresh && (!self.playing || idle || now < self.next) {
            return false;
        }
        if now >= self.next {
            self.time = (self.time
                + now
                    .saturating_duration_since(self.last)
                    .as_millis()
                    .min(120) as u32)
                % self.session.project().duration_ms;
            self.last = now;
            self.next = now + Duration::from_millis(33);
        }
        self.session
            .composition()
            .preview(self.time, &mut self.grid, frame);
        true
    }
    pub fn wake(&self, deadline: Instant, idle: bool) -> Instant {
        if self.playing && !idle {
            deadline.min(self.next)
        } else {
            deadline
        }
    }
    pub fn add_clip(&mut self, asset: &media::Asset) -> io::Result<()> {
        let mut p = self.session.project().clone();
        if !p.layers.iter().any(|l| l.kind == Kind::Clip)
            && asset.clip.count() > 1
            && p.layers.iter().all(|l| l.keys.is_empty())
        {
            p.duration_ms = asset.clip.duration().clamp(100, MAX_MS);
        }
        p.layers.push(Layer {
            kind: Kind::Clip,
            source: format!("{}.glifo", asset.name),
            ..Default::default()
        });
        self.replace(p)?;
        self.reset();
        self.status = "Mídia adicionada".into();
        Ok(())
    }
    fn replace(&mut self, p: Project) -> io::Result<()> {
        let old = self.session.project().clone();
        self.session.commit(p)?;
        self.remember(old);
        Ok(())
    }
    pub fn edit(&mut self, a: Edit, hwnd: HWND) -> io::Result<()> {
        use Edit::*;
        let mut p = self.session.project().clone();
        self.status = "Salvamento automático".into();
        if !matches!(a, Char(_) | Type) {
            self.typing = false
        }
        let mut selected = self.selected;
        match a {
            New => {
                self.replace(Project::default())?;
                self.reset();
                return Ok(());
            }
            Open => {
                let types: Vec<_> = "Projetos ASCII\0*.glifo-project\0\0"
                    .encode_utf16()
                    .collect();
                if let Some(path) = media::choose(
                    hwnd,
                    &types,
                    windows_sys::core::w!("Abrir projeto"),
                    self.session.folder(),
                ) {
                    self.replace(read_project(&path)?)?;
                    self.reset()
                }
                return Ok(());
            }
            Save => {
                let name = self.session.next_name("glifo-project");
                self.session.snapshot(&name)?;
                self.status = format!("Salvo • {name}");
                return Ok(());
            }
            Undo | Redo => {
                let (from, to) = if a == Undo {
                    (&mut self.history, &mut self.redo)
                } else {
                    (&mut self.redo, &mut self.history)
                };
                if let Some(last) = from.last() {
                    self.session.commit(last.clone())?;
                    from.pop();
                    to.push(p);
                    self.reset();
                }
                return Ok(());
            }
            Select(i) => {
                if i < p.layers.len() {
                    self.selected = i
                }
                return Ok(());
            }
            Play => {
                self.playing = !self.playing;
                self.last = Instant::now();
                return Ok(());
            }
            Seek(t) => {
                self.time = t.min(p.duration_ms - 1);
                self.playing = false;
                return Ok(());
            }
            Duration(delta) => {
                p.duration_ms = p
                    .duration_ms
                    .saturating_add_signed(delta)
                    .clamp(100, MAX_MS);
            }
            Add(kind) => {
                let mut layer = Layer {
                    kind,
                    ..Default::default()
                };
                match kind {
                    Kind::Text => {
                        layer.color = COLORS[1];
                        layer.pose.scale = 160;
                        self.typing = true;
                        self.playing = false
                    }
                    Kind::Drawing => {
                        layer.pose.scale = 300;
                        self.typing = true;
                        self.playing = false
                    }
                    Kind::Stars => layer.color = COLORS[2],
                    Kind::Particles => layer.color = COLORS[3],
                    _ => (),
                }
                selected = p.layers.len();
                p.layers.push(layer)
            }
            _ => {
                let duration = p.duration_ms;
                let count = p.layers.len();
                let Some(layer) = p.layers.get_mut(selected) else {
                    return Ok(());
                };
                match a {
                    Move(delta) => {
                        let i = selected
                            .saturating_add_signed(delta as isize)
                            .min(count - 1);
                        p.layers.swap(i, selected);
                        selected = i
                    }
                    Delete => {
                        p.layers.remove(selected);
                        selected = selected.min(p.layers.len().saturating_sub(1))
                    }
                    Toggle => layer.visible = !layer.visible,
                    Color(c) => layer.color = c,
                    Effect => {
                        use glifo::project::Effect::*;
                        layer.effect = match layer.effect {
                            None => Float,
                            Float => Pulse,
                            Pulse => None,
                        }
                    }
                    Type => {
                        self.typing = !self.typing;
                        self.playing = false;
                        return Ok(());
                    }
                    Char(ch) if self.typing => {
                        if ch == '\u{8}' {
                            layer.source.pop();
                        } else if ch == '\r' && layer.kind == Kind::Drawing {
                            layer.source.push('\n')
                        } else if ch == '\r' || ch == '\u{1b}' {
                            self.typing = false;
                            return Ok(());
                        } else if (layer.kind == Kind::Drawing
                            && ch.is_ascii()
                            && glifo::clip::GLYPHS.contains(&(ch as u8)))
                            || (layer.kind == Kind::Text
                                && (ch.is_ascii_alphanumeric() || " .-+*#@".contains(ch)))
                        {
                            layer.source.push(ch)
                        } else {
                            return Ok(());
                        }
                    }
                    Key => {
                        self.playing = false;
                        if self.time == 0 {
                            self.status = "Início • posição base".into();
                            return Ok(());
                        }
                        if let Some(i) = layer.keys.iter().position(|k| k.ms == self.time) {
                            layer.keys.remove(i);
                        } else {
                            layer.set_key(self.time, layer.at(self.time, duration))
                        }
                    }
                    Adjust(field, d) => {
                        let key = if self.playing || self.time == 0 {
                            0
                        } else {
                            self.time
                        };
                        let mut pose = layer.at(key, duration);
                        match field {
                            0 => pose.x = (pose.x + d).clamp(-320, 320),
                            1 => pose.y = (pose.y + d).clamp(-120, 120),
                            2 => pose.scale = (pose.scale + d).clamp(10, 300),
                            _ => pose.opacity = (pose.opacity + d).clamp(0, 100),
                        }
                        layer.set_key(key, pose);
                        if key != 0 {
                            self.status = format!("Chave • {key} ms")
                        }
                    }
                    _ => return Ok(()),
                }
            }
        }
        if p != *self.session.project() {
            self.replace(p)?;
        }
        self.selected = selected;
        self.time %= self.session.project().duration_ms;
        Ok(())
    }
}
#[test]
fn edit_and_reopen_project() {
    use Edit::*;
    let folder = std::env::temp_dir().join(format!("glifo-edit-{}", std::process::id()));
    let mut e = Editor::from_folder(folder.clone()).unwrap();
    for a in [
        Add(Kind::Stars),
        Add(Kind::Text),
        Char('A'),
        Char('B'),
        Char('\r'),
        Seek(500),
        Adjust(0, 4),
        Undo,
        Redo,
    ] {
        e.edit(a, std::ptr::null_mut()).unwrap()
    }
    drop(e);
    let e = Editor::from_folder(folder.clone()).unwrap();
    assert_eq!(e.session.project().layers.len(), 2);
    assert_eq!(e.layer().unwrap().source, "AB");
    assert_eq!(e.layer().unwrap().keys[0].pose.x, 4);
    for n in [LIVE, "Studio.lock"] {
        std::fs::remove_file(folder.join(n)).unwrap()
    }
    std::fs::remove_dir(folder).unwrap()
}

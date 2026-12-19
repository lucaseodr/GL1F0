use super::*;
use glifo::playlist::{INTERVALS, Transition};

pub const ROWS: usize = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Open,
    Add,
    Favorite(usize),
    Only,
    Move(usize, usize),
    Delete(usize),
    Preview(usize),
    Mode(Mode),
    Interval(usize),
    Transition(Transition),
    Page(usize),
    Time(usize),
    Type(char),
    Toggle,
    Next,
}

impl Rotation {
    fn edit_time(&mut self, ch: char) -> Result<bool, String> {
        let Some((i, text)) = &mut self.typing else {
            return Ok(false);
        };
        match ch {
            '\u{1b}' => self.typing = None,
            '\u{8}' => {
                text.pop();
            }
            '0'..='9' if text.len() < 4 => text.push(ch),
            '\r' => {
                let n = text.parse::<u16>().unwrap_or(9999);
                if text.len() != 4 || n >= 2400 || n % 100 >= 60 {
                    return Err("Digite quatro números entre 0000 e 2359.".into());
                }
                if !self.list.set_time(*i, n / 100 * 60 + n % 100) {
                    return Err("Já existe uma cena nesse horário.".into());
                }
                self.typing = None;
                return Ok(true);
            }
            _ => (),
        }
        Ok(false)
    }
}

impl Screen {
    fn start_list(&mut self) -> Result<(), String> {
        let before = (self.draft, self.asset.clone(), self.page);
        if !self.restore_list() {
            return Err("Adicione uma cena disponível à playlist.".into());
        }
        if let Err(e) = self.attach() {
            (self.draft, self.asset, self.page) = before;
            return Err(e);
        }
        self.paused = false;
        self.rotation.list.enabled = true;
        self.rotation.following = true;
        self.save_draft()
    }
    fn stop_list(&mut self) -> Result<(), String> {
        self.rotation.list.enabled = false;
        self.rotation.pending = None;
        self.rotation.force = false;
        if let Some(cfg) = self.active().or_else(|| self.retry.as_ref().map(|r| r.cfg)) {
            cfg.save_for(&self.monitor.key).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    /// Return true only when persisted metadata changed.
    pub(in crate::studio) fn edit_list(&mut self, cmd: Command) -> Result<bool, String> {
        let r = &mut self.rotation;
        let list = &mut r.list;
        match cmd {
            Command::Open => return Ok(false),
            Command::Toggle => {
                if list.enabled {
                    self.stop_list()?;
                } else {
                    self.start_list()?;
                }
                return Ok(true);
            }
            Command::Next => {
                if list.enabled && list.mode != Mode::Schedule {
                    r.force = true;
                    r.following = true;
                }
                return Ok(false);
            }
            Command::Add => {
                let name = self.name().to_owned();
                let r = &mut self.rotation;
                if let Some(i) = r.list.index(self.draft.scene) {
                    r.page = i / ROWS;
                    return Ok(false);
                }
                let i = r
                    .list
                    .add(self.draft.scene, &name)
                    .ok_or("A playlist já tem 64 cenas.")?;
                r.page = i / ROWS;
            }
            Command::Page(i) => {
                r.page = i.min(list.tracks.len().saturating_sub(1) / ROWS);
                return Ok(false);
            }
            Command::Preview(i) => {
                if let Some(t) = list.tracks.get(i) {
                    let (scene, asset) = resolve(vec![t.scene], self.asset.clone())
                        .ok_or("Arquivo indisponível na pasta Wallpapers.")?;
                    r.following = self
                        .wallpaper
                        .as_ref()
                        .is_some_and(|w| w.applied.scene == scene);
                    self.preview_track(scene, asset);
                }
                return Ok(false);
            }
            Command::Time(i) => {
                r.typing = Some((i, String::new()));
                return Ok(false);
            }
            Command::Type(ch) => {
                if !r.edit_time(ch)? {
                    return Ok(false);
                }
            }
            Command::Mode(m) => list.mode = m,
            Command::Interval(i) if i < INTERVALS.len() => list.interval = i,
            Command::Transition(t) => {
                list.transition = t;
                return Ok(true);
            }
            Command::Favorite(i) if i < list.tracks.len() => list.tracks[i].favorite ^= true,
            Command::Only => {
                if !list.tracks.iter().any(|t| t.favorite) {
                    return Err("Marque uma estrela na lista primeiro.".into());
                }
                list.favorites_only ^= true;
            }
            Command::Move(i, j) if i < list.tracks.len() && j < list.tracks.len() => {
                list.tracks.swap(i, j);
                r.page = j / ROWS;
            }
            Command::Delete(i) if i < list.tracks.len() => {
                list.tracks.remove(i);
                r.page = r.page.min(list.tracks.len().saturating_sub(1) / ROWS);
            }
            _ => return Ok(false),
        }
        let r = &mut self.rotation;
        if !r.list.tracks.iter().any(|t| t.favorite) {
            r.list.favorites_only = false;
        }
        r.reset(minute());
        if r.list.enabled {
            if r.list.tracks.is_empty() {
                self.stop_list()?;
            } else {
                let active = self.wallpaper.as_ref().map(|w| w.applied.scene);
                r.force =
                    r.list.mode == Mode::Schedule
                        || !r.list.tracks.iter().any(|t| {
                            Some(t.scene) == active && (!r.list.favorites_only || t.favorite)
                        });
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editing_and_filtering_one_playlist_leaves_the_other_alone() {
        let mut d = crate::studio::tests::two_displays();
        let s = &mut d.screens[0];
        for i in 0..7 {
            s.draft.scene = i;
            assert!(s.edit_list(Command::Add).unwrap());
            assert!(!s.edit_list(Command::Add).unwrap());
        }
        assert_eq!(s.rotation.page, 1);
        s.edit_list(Command::Move(5, 4)).unwrap();
        assert_eq!(s.rotation.page, 0);
        s.edit_list(Command::Favorite(4)).unwrap();
        s.edit_list(Command::Only).unwrap();
        assert_eq!(s.rotation.choices(None, 0), [5]);
        s.edit_list(Command::Delete(4)).unwrap();
        assert!(!s.rotation.list.favorites_only);
        s.edit_list(Command::Preview(1)).unwrap();
        assert_eq!(s.draft.scene, 1);
        assert!(d.screens[1].rotation.list.tracks.is_empty());
    }
    #[test]
    fn time_editor_validates_hours_minutes_and_duplicates() {
        let mut d = crate::studio::tests::two_displays();
        let s = &mut d.screens[0];
        s.edit_list(Command::Add).unwrap();
        s.rotation.list.add(2, "B");
        for text in ["2360", "2400", "0300", "18", "1845"] {
            s.edit_list(Command::Time(0)).unwrap();
            for ch in text.chars() {
                assert!(!s.edit_list(Command::Type(ch)).unwrap());
            }
            assert_eq!(s.edit_list(Command::Type('\r')).is_ok(), text == "1845");
        }
        assert_eq!(s.rotation.list.tracks[0].minute, 1125);
        assert!(s.rotation.typing.is_none());
    }
}

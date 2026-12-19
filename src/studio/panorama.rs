//! The virtual display owns its own draft. Physical profiles and playlist
//! metadata stay untouched while their native windows are suspended.
use super::*;
use glifo::panorama::Rect;

pub(super) const KEY: &str = "desktop-panorama";

fn monitor(screens: &[Screen]) -> Option<Monitor> {
    if screens.len() < 2 {
        return None;
    }
    let b = Rect::bounds(screens.iter().map(|s| s.monitor.rect()))?;
    Some(Monitor {
        key: KEY.into(),
        number: 0,
        primary: false,
        x: b.x,
        y: b.y,
        width: b.width,
        height: b.height,
    })
}

impl Screen {
    pub fn preview_size(&self) -> (usize, usize) {
        if self.members.is_empty() {
            return (1152, 648);
        }
        let (w, h) = (self.monitor.width as f64, self.monitor.height as f64);
        let scale = (1920. / w)
            .min(1080. / h)
            .min((1_050_000. / (w * h)).sqrt())
            .min(1.);
        (
            (w * scale).round().max(12.) as usize,
            (h * scale).round().max(18.) as usize,
        )
    }
    fn running(&self) -> bool {
        self.wallpaper.is_some() || self.reconnecting()
    }
}

impl Displays {
    pub fn spanning(&self) -> bool {
        self.panorama.as_deref().is_some_and(Screen::running)
    }
    pub(super) fn rendering(&self) -> &[Screen] {
        if let Some(w) = self.panorama.as_deref().filter(|s| s.running()) {
            std::slice::from_ref(w)
        } else {
            &self.screens
        }
    }
    pub(super) fn rendering_mut(&mut self) -> &mut [Screen] {
        if let Some(w) = self.panorama.as_deref_mut().filter(|s| s.running()) {
            std::slice::from_mut(w)
        } else {
            &mut self.screens
        }
    }
    pub(super) fn live_index(&self) -> Option<usize> {
        match (self.wide, self.spanning()) {
            (true, true) => Some(0),
            (false, false) => Some(self.selected),
            _ => None,
        }
    }
    pub(super) fn target_for_import(&mut self, key: &str) -> Option<&mut Screen> {
        if key == KEY {
            self.panorama.as_deref_mut()
        } else {
            self.screens.iter_mut().find(|s| s.monitor.key == key)
        }
    }
    pub(crate) fn current_mut(&mut self) -> &mut Screen {
        if self.wide {
            self.panorama.as_deref_mut().unwrap()
        } else {
            &mut self.screens[self.selected]
        }
    }
    pub(super) fn open_panorama(&mut self) -> Result<(), &'static str> {
        if self.panorama.is_none() {
            let bounds=monitor(&self.screens).ok_or("Panorama requer pelo menos duas telas estendidas e uma área de até 108 milhões de pixels.")?;
            let mut span = Screen::new(bounds);
            if Settings::saved(KEY).is_none() {
                let source = &self.screens[self.selected];
                span.draft = source.draft;
                span.draft.interaction.particles = !source.draft.uses_clip();
                span.asset = source.asset.clone();
                span.page = source.page;
                span.audio = source.audio;
            }
            span.members = self.screens.iter().map(|s| s.monitor.clone()).collect();
            self.panorama = Some(Box::new(span));
        }
        self.wide = true;
        Ok(())
    }
    pub(super) fn restore_panorama(&mut self) {
        if self.daily.restore
            && self.daily.monitors.iter().any(|k| k == KEY)
            && self.open_panorama().is_ok()
        {
            let span = self.panorama.as_deref_mut().unwrap();
            span.restore(&self.daily);
            self.wide = span.running() && self.editor.is_none() && !self.playlists;
            if span.running() {
                self.suspend_individuals();
            }
        }
    }
    pub(super) fn resize_panorama(&mut self) {
        let Some(bounds) = monitor(&self.screens) else {
            self.panorama = None;
            self.wide = false;
            return;
        };
        if let Some(span) = self.panorama.as_deref_mut() {
            if !span
                .members
                .iter()
                .eq(self.screens.iter().map(|s| &s.monitor))
            {
                span.suspend();
                span.members = self.screens.iter().map(|s| s.monitor.clone()).collect();
                span.monitor = bounds;
            }
        } else if self.daily.restore && self.daily.monitors.iter().any(|k| k == KEY) {
            self.restore_panorama();
        }
    }
    pub(super) fn suspend_individuals(&mut self) {
        for s in &mut self.screens {
            s.suspend();
            s.rotation.freeze();
        }
    }
    pub(super) fn end_panorama(&mut self) {
        if let Some(span) = self.panorama.as_deref_mut() {
            span.remove();
        }
        self.wide = false;
        self.daily.remember(KEY, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn virtual_edits_do_not_overwrite_individual_drafts_or_playlists() {
        let mut d = crate::studio::tests::two_displays();
        d.screens[0].rotation.list.add(7, "Matrix");
        d.screens[0].rotation.list.enabled = true;
        d.screens[0].retry = Some(Retry::new(d.screens[0].draft, None));
        d.open_panorama().unwrap();
        assert_eq!(d.current().preview_size(), (1920, 540));
        assert_eq!(d.current().monitor.width, 3840);
        d.edit(Action::Scene(10));
        d.edit(Action::Pitch(1));
        assert_eq!(d.current().draft.scene, 10);
        assert_eq!(d.screens[0].draft, Settings::default());
        assert_eq!(d.rendering().len(), 2);
        d.current_mut().retry = Some(Retry::new(d.current().draft, None));
        d.suspend_individuals();
        assert_eq!(d.rendering().len(), 1);
        assert_eq!(d.live_index(), Some(0));
        d.edit(Action::Select(1));
        assert_eq!(d.live_index(), None);
        assert!(d.spanning());
        d.end_panorama();
        assert_eq!(d.rendering().len(), 2);
        assert!(d.screens[0].rotation.list.enabled);
        assert!(d.screens[0].reconnecting());
        assert_eq!(d.screens[0].rotation.list.tracks[0].scene, 7);
    }
    #[test]
    fn stacked_layout_and_unplug_restore_valid_selection() {
        let mut d = crate::studio::tests::two_displays();
        d.open_panorama().unwrap();
        let a = d.screens[0].monitor.clone();
        let mut b = d.screens[1].monitor.clone();
        b.x = 0;
        b.y = -1080;
        d.reconcile(vec![b, a.clone()]);
        assert!(d.wide);
        assert_eq!(d.current().monitor.y, -1080);
        assert_eq!(d.current().monitor.height, 2160);
        assert_eq!(d.current().members.len(), 2);
        d.reconcile(vec![a]);
        assert!(!d.wide);
        assert!(!d.spanning());
        assert_eq!(d.current().monitor.number, 1);
        assert!(d.open_panorama().is_err());
    }
}

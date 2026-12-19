//! One player and one source grid, with a native surface per physical display.
use super::*;
use crate::panorama::Rect;

impl Monitor {
    pub fn rect(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
}

struct Tile {
    surface: Surface,
    frame: Frame,
    offset: (usize, usize),
    covered: bool,
}

pub struct Output {
    single: Option<Box<Surface>>,
    tiles: Vec<Tile>,
    refresh: bool,
}

impl Output {
    pub fn open(
        monitor: &Monitor,
        members: &[Monitor],
        pitch: usize,
    ) -> Result<(Self, Frame), &'static str> {
        if members.is_empty() {
            let surface = Box::new(Surface::on(monitor)?);
            let frame = surface.frame(pitch);
            return Ok((
                Self {
                    single: Some(surface),
                    tiles: Vec::new(),
                    refresh: false,
                },
                frame,
            ));
        }
        let host = host(true).ok_or("Camada de fundo do Explorer indisponível.")?;
        Self::span(members, pitch, |m| Surface::attach(&host, m, true))
    }

    fn span(
        members: &[Monitor],
        pitch: usize,
        mut attach: impl FnMut(&Monitor) -> Result<Surface, &'static str>,
    ) -> Result<(Self, Frame), &'static str> {
        let bounds = Rect::bounds(members.iter().map(Monitor::rect))
            .ok_or("Área do panorama inválida ou muito grande.")?;
        let mut tiles = Vec::with_capacity(members.len());
        for m in members {
            let surface = attach(m)?;
            let frame = surface.frame(pitch);
            tiles.push(Tile {
                surface,
                frame,
                offset: bounds.offset(m.rect()),
                covered: false,
            });
        }
        let frame = Frame::for_grid(bounds.width as usize, bounds.height as usize, pitch);
        Ok((
            Self {
                single: None,
                tiles,
                refresh: true,
            },
            frame,
        ))
    }

    pub fn valid(&self) -> bool {
        self.single.as_ref().is_none_or(|s| s.valid())
            && self.tiles.iter().all(|t| t.surface.valid())
    }
    pub fn needs_paint(&self) -> bool {
        self.refresh
            || self.single.as_ref().is_some_and(|s| s.needs_paint())
            || self
                .tiles
                .iter()
                .any(|t| !t.covered && t.surface.needs_paint())
    }
    // The least covered monitor sets the shared frame rate. Covered surfaces
    // skip transfers and receive the latest frame on wake, including stills.
    pub fn coverage(&mut self, fg: &Foreground, auto: bool) -> u32 {
        if let Some(surface) = &self.single {
            return fg.coverage(surface.monitor());
        }
        let mut least = 100;
        for tile in &mut self.tiles {
            let coverage = fg.coverage(tile.surface.monitor());
            least = least.min(coverage);
            let covered = auto && coverage == 100;
            self.refresh |= tile.covered && !covered;
            tile.covered = covered;
        }
        least
    }
    pub fn present(&mut self, frame: &mut Frame) {
        if let Some(surface) = &mut self.single {
            surface.present(frame);
            return;
        }
        for tile in &mut self.tiles {
            if !tile.covered {
                frame.copy_region(&mut tile.frame, tile.offset);
                tile.surface.present(&mut tile.frame);
            }
        }
        self.refresh = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires an existing Windows desktop layer"]
    fn hidden_panorama_uses_one_grid_and_independent_surfaces() {
        let host = host(false).unwrap();
        let monitors = monitors();
        let (mut output, mut source) =
            Output::span(&monitors, 6, |m| Surface::attach(&host, m, false)).unwrap();
        assert_eq!(output.tiles.len(), monitors.len());
        assert!(source.pixels().is_empty());
        assert!(output.valid());
        for pitch in [6, 12, 9] {
            if source.pitch() != pitch {
                source.change_pitch(pitch);
            }
            crate::scenes::Scene::Tokyo.render(&mut source, 1.);
            output.present(&mut source);
            for t in &output.tiles {
                assert_eq!(t.frame.pitch(), pitch);
                assert_eq!(unsafe { IsWindowVisible(t.surface.hwnd) }, 0);
            }
        }
        println!(
            "{} outputs, {} x {} virtual pixels",
            output.tiles.len(),
            source.width,
            source.height
        );
    }
}

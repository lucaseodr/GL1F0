use super::{PAGE_SIZE, PAGES, SCENES, media};
use glifo::i18n::t;
use glifo::{Frame, clip::Clip};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

pub const COUNT: usize = 9;
pub fn groups() -> [&'static str; 6] {
    [
        t::all(),
        t::space(),
        t::landscapes(),
        t::abstract_art(),
        "Anime",
        t::my_files(),
    ]
}
pub const FILES: usize = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Browse {
    Group(usize),
    Page(usize),
    Search,
    Type(char),
    Clear,
    Detail,
    Home,
    Refresh,
}

pub struct Entry {
    pub id: usize,
    pub name: String,
    pub group: usize,
    path: Option<PathBuf>,
}
impl Entry {
    pub fn display_name(&self) -> &str {
        SCENES
            .get(self.id)
            .map_or(&self.name, |scene| scene.display_name())
    }
    pub fn poster(&self) -> Frame {
        let Some(path) = &self.path else {
            return SCENES[self.id].poster(288, 162);
        };
        let mut f = Frame::new(288, 162, 3);
        if let Ok(c) = Clip::poster(path) {
            c.render(&mut f, 0);
        }
        f
    }
}

#[derive(Default)]
pub struct Catalog {
    pub detail: bool,
    pub query: String,
    pub focus: bool,
    pub group: usize,
    pub page: usize,
    pub revision: usize,
    entries: Vec<Entry>,
    aliases: HashMap<usize, usize>,
    results: Vec<usize>,
}

fn key(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}

impl Catalog {
    pub fn new() -> Self {
        let mut c = Self::default();
        c.refresh();
        c
    }
    pub fn refresh(&mut self) {
        self.scan(media::folder().ok().as_deref())
    }
    pub(super) fn scan(&mut self, dir: Option<&Path>) {
        self.entries.clear();
        self.aliases.clear();
        for id in [0, 10, 6, 7, 15, 16, 9, 8, 5, 1, 3, 4, 12, 13, 14, 11, 2] {
            let group = match id {
                0 | 5 | 6 | 8 => 1,
                3 | 4 | 9 | 10 | 11 => 2,
                15 | 16 => 4,
                _ => 3,
            };
            self.entries.push(Entry {
                id,
                name: SCENES[id].name().to_string(),
                group,
                path: None,
            });
        }
        if let Some(files) = dir.and_then(|p| p.read_dir().ok()) {
            for item in files.flatten() {
                let path = item.path();
                if !path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("glifo"))
                    || !item.file_type().is_ok_and(|t| t.is_file())
                {
                    continue;
                }
                self.entries.push(Entry {
                    id: media::id(&path),
                    name: path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    group: FILES,
                    path: Some(path),
                });
            }
            // Older imports added " (2)", " (3)" etc. Hide only verified
            // byte-for-byte copies. Keep the files for saved profiles and projects.
            let mut paths: HashMap<String, (PathBuf, usize)> = HashMap::new();
            self.entries[SCENES.len()..].sort_by_key(|e| e.name.len());
            self.entries.retain(|e| {
                let Some(path) = &e.path else { return true };
                let mut name = e.name.as_str();
                while let Some((base, number)) =
                    name.strip_suffix(')').and_then(|n| n.rsplit_once(" ("))
                {
                    if !number.parse::<usize>().is_ok_and(|n| n >= 2) {
                        break;
                    }
                    if let Some((original, id)) = paths.get(&base.to_lowercase())
                        && media::same_content(path, original).unwrap_or(false)
                    {
                        self.aliases.insert(e.id, *id);
                        return false;
                    }
                    name = base;
                }
                paths.insert(e.name.to_lowercase(), (path.clone(), e.id));
                true
            });
            self.entries[SCENES.len()..].sort_by_cached_key(|e| key(&e.name));
        }
        self.filter()
    }
    pub(super) fn filter(&mut self) {
        self.results.clear();
        let q = key(self.query.trim());
        self.results.extend(
            self.entries
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    (self.group == 0 || e.group == self.group)
                        && (q.is_empty()
                            || key(&e.name).contains(&q)
                            || (e.group != FILES && key(e.display_name()).contains(&q))
                            || (e.id == 15 && q == "67"))
                })
                .map(|(i, _)| i),
        );
        self.page = 0;
        self.revision += 1;
    }
    // Compact views use fixed procedural pages followed by the same local files,
    // independent of search and category filters in the main gallery.
    pub fn files(&self) -> &[Entry] {
        self.entries.get(SCENES.len()..).unwrap_or_default()
    }
    pub fn file_pages(&self) -> usize {
        self.files().len().div_ceil(PAGE_SIZE).max(1)
    }
    pub fn file_page(&self, id: usize) -> usize {
        let id = self.canonical(id);
        PAGES + self.files().iter().position(|e| e.id == id).unwrap_or(0) / PAGE_SIZE
    }
    pub fn compact_page(&self, page: usize) -> usize {
        page.min(PAGES + self.file_pages() - 1)
    }
    pub fn compact_scene(&self, page: usize, slot: usize) -> Option<usize> {
        let page = self.compact_page(page);
        if page >= PAGES {
            self.files()
                .get((page - PAGES) * PAGE_SIZE + slot)
                .map(|e| e.id)
        } else {
            let index = page * PAGE_SIZE + slot;
            (index < SCENES.len()).then_some(index)
        }
    }
    pub fn canonical(&self, id: usize) -> usize {
        self.aliases.get(&id).copied().unwrap_or(id)
    }
    pub fn reveal(&mut self, id: usize) {
        let id = self.canonical(id);
        if id >= glifo::settings::CUSTOM && !self.results.iter().any(|&i| self.entries[i].id == id)
        {
            self.group = FILES;
            self.query.clear();
            self.filter();
        }
        let Some(pos) = self.results.iter().position(|&i| self.entries[i].id == id) else {
            return;
        };
        self.page = pos / COUNT;
    }
    pub fn count(&self) -> usize {
        self.results.len()
    }
    pub fn pages(&self) -> usize {
        self.count().div_ceil(COUNT).max(1)
    }
    pub fn visible(&self) -> impl Iterator<Item = &Entry> {
        self.results
            .iter()
            .skip(self.page * COUNT)
            .take(COUNT)
            .map(|&i| &self.entries[i])
    }
    pub fn change(&mut self, cmd: Browse) {
        use Browse::*;
        if !matches!(cmd, Search | Type(_) | Clear) {
            self.focus = false;
        }
        match cmd {
            Home => self.detail = false,
            Detail => self.detail = true,
            Refresh => self.refresh(),
            Search => self.focus = true,
            Page(i) => self.page = i.min(self.pages() - 1),
            Group(g) => {
                self.group = g;
                if g == FILES {
                    self.refresh()
                } else {
                    self.filter()
                }
            }
            Clear => {
                self.query.clear();
                self.filter();
            }
            Type(c) if self.focus => {
                match c {
                    '\r' | '\u{1b}' => {
                        self.focus = false;
                        return;
                    }
                    '\u{8}' => {
                        self.query.pop();
                    }
                    c if !c.is_control() && self.query.chars().count() < 36 => self.query.push(c),
                    _ => return,
                }
                self.filter()
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_cover_every_scene_and_search_ignores_accents() {
        assert_eq!(key("Constelação de Órion"), "constelacao de orion");
        let mut c = Catalog::default();
        c.scan(None);
        assert_eq!(c.count(), SCENES.len());
        c.change(Browse::Page(9));
        assert_eq!(c.visible().count(), SCENES.len() - COUNT);
        c.change(Browse::Search);
        for ch in "IRIS".chars() {
            c.change(Browse::Type(ch));
        }
        assert_eq!(c.visible().next().unwrap().id, 1);
        c.change(Browse::Clear);
        for ch in "67".chars() {
            c.change(Browse::Type(ch));
        }
        assert_eq!(c.visible().next().unwrap().name, "Six Seven");
        c.change(Browse::Clear);
        for (name, id) in [
            ("singularity", 5),
            ("singularidade", 5),
            ("toquio", 10),
            ("tokyo", 10),
        ] {
            c.query = name.to_owned();
            c.filter();
            assert_eq!(c.visible().next().unwrap().id, id);
        }
        c.change(Browse::Clear);
        let mut ids = Vec::new();
        for g in 1..FILES {
            c.change(Browse::Group(g));
            ids.extend(c.visible().map(|e| e.id));
        }
        ids.sort_unstable();
        assert_eq!(ids, (0..SCENES.len()).collect::<Vec<_>>());
    }
    #[test]
    fn catalog_lists_custom_media_without_copying_or_decoding_all_frames() {
        let dir = std::env::temp_dir().join(format!("glifo-gallery-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("estrela.GLIFO");
        let mut clip = Clip::new(1, 1).unwrap();
        clip.push(100, &[0x40ffffff]).unwrap();
        clip.save(&path).unwrap();
        let mut c = Catalog {
            group: FILES,
            ..Default::default()
        };
        c.scan(Some(&dir));
        let e = c.visible().next().unwrap();
        assert_eq!(e.name, "estrela");
        assert_eq!(e.id, media::id(&path));
        assert!(e.poster().pixels().contains(&0xffffff));
        assert_eq!(dir.read_dir().unwrap().count(), 1);
        let duplicate = dir.join("estrela (2).glifo");
        std::fs::copy(&path, &duplicate).unwrap();
        let different = dir.join("estrela (3).glifo");
        let mut other = Clip::new(1, 1).unwrap();
        other.push(101, &[0x40ffffff]).unwrap();
        other.save(&different).unwrap();
        c.scan(Some(&dir));
        assert_eq!(c.count(), 2);
        assert_eq!(c.canonical(media::id(&duplicate)), media::id(&path));
        assert_eq!(c.canonical(media::id(&different)), media::id(&different));
        c.change(Browse::Group(1));
        assert_eq!(c.compact_scene(PAGES, 0), Some(media::id(&path)));
        assert_eq!(c.compact_scene(PAGES, 1), Some(media::id(&different)));
        assert_eq!(c.compact_scene(PAGES, 2), None);
        assert_eq!(c.file_page(media::id(&duplicate)), PAGES);
        c.reveal(media::id(&duplicate));
        assert_eq!(c.visible().next().unwrap().id, media::id(&path));
        assert_eq!(dir.read_dir().unwrap().count(), 3);
        std::fs::remove_file(duplicate).unwrap();
        std::fs::remove_file(different).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}

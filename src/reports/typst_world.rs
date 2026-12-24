use chrono::{Datelike, Local, Timelike};
use std::collections::HashMap;
use std::sync::OnceLock;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::syntax::{FileId, Source, VirtualPath};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, World};

pub static FONT_REGULAR: &[u8] = include_bytes!("../../assets/fonts/IBMPlexSansArabic-Regular.ttf");
pub static FONT_MEDIUM: &[u8] = include_bytes!("../../assets/fonts/IBMPlexSansArabic-Medium.ttf");
pub static FONT_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/IBMPlexSansArabic-SemiBold.ttf");
pub static FONT_BOLD: &[u8] = include_bytes!("../../assets/fonts/IBMPlexSansArabic-Bold.ttf");

struct CachedFonts {
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    library: LazyHash<Library>,
}

static SHARED_ASSETS: OnceLock<CachedFonts> = OnceLock::new();

fn shared_assets() -> &'static CachedFonts {
    SHARED_ASSETS.get_or_init(|| {
        let mut book = FontBook::new();
        let mut fonts = Vec::new();
        for bytes in [FONT_REGULAR, FONT_MEDIUM, FONT_SEMIBOLD, FONT_BOLD] {
            let buffer = Bytes::new(bytes.to_vec());
            for font in Font::iter(buffer) {
                book.push(font.info().clone());
                fonts.push(font);
            }
        }
        CachedFonts {
            book: LazyHash::new(book),
            fonts,
            library: LazyHash::new(Library::default()),
        }
    })
}

/// Pure in-memory Typst World backed by embedded IBM Plex Sans Arabic fonts
/// and dynamic virtual assets (logo, signature, stamp, QR SVG).
pub struct LabTypstWorld {
    main_id: FileId,
    source: Source,
    files: HashMap<FileId, Bytes>,
}

impl LabTypstWorld {
    pub fn new(markup: String, virtual_files: Vec<(String, Vec<u8>)>) -> Self {
        let main_id = FileId::new(None, VirtualPath::new("main.typ"));
        let source = Source::new(main_id, markup);
        let mut files = HashMap::new();
        for (name, data) in virtual_files {
            let id = FileId::new(None, VirtualPath::new(&name));
            files.insert(id, Bytes::new(data));
        }
        Self {
            main_id,
            source,
            files,
        }
    }
}

impl World for LabTypstWorld {
    fn library(&self) -> &LazyHash<Library> {
        &shared_assets().library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &shared_assets().book
    }

    fn main(&self) -> FileId {
        self.main_id
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main_id {
            Ok(self.source.clone())
        } else {
            Err(FileError::NotFound(id.vpath().as_rootless_path().into()))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files
            .get(&id)
            .cloned()
            .ok_or_else(|| FileError::NotFound(id.vpath().as_rootless_path().into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        shared_assets().fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        let now = Local::now();
        Datetime::from_ymd_hms(
            now.year(),
            now.month() as u8,
            now.day() as u8,
            now.hour() as u8,
            now.minute() as u8,
            now.second() as u8,
        )
    }
}

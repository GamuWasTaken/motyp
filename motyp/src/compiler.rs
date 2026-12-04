use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

use crate::error::Warning;

use super::Error;

use typst::{
    Library, LibraryExt, World,
    diag::{FileResult, SourceDiagnostic},
    foundations::{Bytes, Datetime, Dict, Duration, IntoValue, Label, NativeElement, Value},
    introspection::{Introspector, MetadataElem},
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::{LazyHash, PicoStr},
};
use typst_kit::{
    datetime::Time,
    downloader::SystemDownloader,
    files::{FileStore, FsRoot, SystemFiles},
    fonts::{FontSource, FontStore},
    packages::SystemPackages,
};
use typst_layout::PagedDocument;

#[derive(Debug, Default)]
pub struct Config {
    pub data: Vec<(String, String)>,
    pub input: PathBuf,
    pub frame: u32,
}
impl From<&super::Tool> for Config {
    fn from(value: &super::Tool) -> Self {
        Self {
            frame: value.frame,
            input: value.input.clone(),
            data: value.config.inputs.clone(),
        }
    }
}
impl TryFrom<&super::Tool> for Compiler {
    type Error = Error;

    fn try_from(value: &super::Tool) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

pub struct CompiledFrame {
    pub id: u32,
    pub document: PagedDocument,
}
impl CompiledFrame {
    pub const CONTINUE_MARKER: &str = "motyp_continue";
    pub fn has_continue_marker(&self) -> bool {
        self.document
            .introspector()
            .query(&MetadataElem::ELEM.select())
            .iter()
            .any(|content| match content.get_by_name("value") {
                Ok(Value::Str(text)) => text.as_str() == Self::CONTINUE_MARKER,
                _ => false,
            })
    }
}

pub struct Compiler {
    pub(crate) config: Config,
    pub(crate) warnings: Vec<Warning>,
    library: LazyHash<Library>,
    fonts: FontStore,
    files: FileStore<SystemFiles>,
    main: FileId,
    time: Time,
}
impl Compiler {
    pub fn new(config: impl Into<Config>) -> Result<Self, Error> {
        let config = config.into();
        let root = config
            .input
            .parent()
            .filter(|p| !p.is_empty())
            .unwrap_or(Path::new("."))
            .to_path_buf();

        let file_name = config
            .input
            .file_name()
            .and_then(OsStr::to_str)
            .ok_or(Error::bad_input_path(&config.input))?;

        let main = RootedPath::new(
            VirtualRoot::Project,
            VirtualPath::new(file_name).map_err(Error::input_not_found)?,
        )
        .intern();

        let files = FileStore::new(SystemFiles::new(
            FsRoot::new(root),
            SystemPackages::new(SystemDownloader::new("motyp")),
        ));
        files.source(main).map_err(Error::input_not_readable)?;

        let library = LazyHash::new(
            Library::builder()
                .with_inputs(Dict::from_iter(config.data.iter().map(|(key, val)| {
                    (key.as_str().into(), Value::Str(val.as_str().into()))
                })))
                .build(),
        );

        let time = Time::system();

        let mut fonts = FontStore::new();
        fonts.extend(
            typst_kit::fonts::system()
                .filter_map(|(source, info)| source.load().map(|font| (font, info))),
        );
        fonts.extend(typst_kit::fonts::embedded());

        Ok(Self {
            config,
            library,
            fonts,
            files,
            main,
            time,
            warnings: Default::default(),
        })
    }

    pub fn compile(&mut self, frame: u32) -> Result<CompiledFrame, Error> {
        self.config.frame = frame;
        let warned = typst::compile::<PagedDocument>(self);
        let document = warned
            .output
            .map_err(|e| Error::Typst(format_typst_errors(&e)))?;

        self.warnings
            .extend(warned.warnings.into_iter().map(Warning::Typst));

        if document.pages().len() != 1 {
            self.warnings.push(Warning::IgnoredPages(self.config.frame));
        }

        Ok(CompiledFrame {
            document,
            id: self.config.frame,
        })
    }

    pub fn frames(&mut self) -> impl Iterator<Item = Result<CompiledFrame, Error>> {
        (self.config.frame..).map_while(|i| {
            let compiled = self.compile(i);
            match &compiled {
                Ok(frame) if frame.has_continue_marker() => Some(compiled),
                Err(_) => Some(compiled),
                Ok(_) => None,
            }
        })
    }

    pub fn get_meta(frame: &CompiledFrame, label: &str) -> Option<Value> {
        let searcher = frame.document.introspector();
        let width = searcher
            .query_label(Label::new(PicoStr::intern(label))?)
            .ok()?
            .to_packed::<MetadataElem>()?;

        Some(width.clone().into_value())
    }

    pub const FRAME_FILE: &str = "motyp_frame";
    pub fn is_frame_file(id: FileId) -> bool {
        matches!(id.root(), VirtualRoot::Project)
            && id.vpath().file_name() == Some(Self::FRAME_FILE)
    }
}
// TODO move this to the error module (Typst could wrap SourceDiagnostic??)
fn format_typst_errors(errors: &[SourceDiagnostic]) -> String {
    errors
        .iter()
        .map(|e| {
            let mut message = e.message.to_string();
            for hint in &e.hints {
                message.push_str("\nhint: ");
                message.push_str(&hint.v);
            }
            message
        })
        .collect::<Vec<_>>()
        .join("\n")
}
impl World for Compiler {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if Self::is_frame_file(id) {
            Ok(Source::new(id, self.config.frame.to_string()))
        } else {
            self.files.source(id)
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if Self::is_frame_file(id) {
            Ok(Bytes::from_string(self.config.frame.to_string()))
        } else {
            self.files.file(id)
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.time.today(offset)
    }
}

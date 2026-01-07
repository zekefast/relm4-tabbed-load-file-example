use derive_more::From;
use relm4::gtk;
use relm4::gtk::prelude::TextBufferExt;
use std::collections::LinkedList;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Debug, From)]
pub(crate) enum Error {
    #[from]
    Load(LoadError),
}

#[derive(Debug, From)]
pub(crate) enum LoadError {
    #[from]
    Path(PathLoadError),
    #[from]
    FileName(FileNameLoadError),
    #[from]
    TextBuf(TextBufLoadError),
}

#[derive(Debug)]
pub(crate) enum FileNameLoadError {
    AbsentFileNameInPath(PathBuf),
    InvalidUnicodeCharsInFileName(PathBuf, OsString),
}

#[derive(Debug)]
pub(crate) enum TextBufLoadError {
    IO(PathBuf, std::io::Error),
}

#[derive(Debug)]
pub(crate) enum PathLoadError {
    InvalidUnicodeCharsInPath(PathBuf),
}

type Result<T> = core::result::Result<T, Error>;

pub(crate) struct OpenFileEntry {
    pub(crate) path: String,
    pub(crate) file_name: String,
    pub(crate) text_buf: gtk::TextBuffer,
}

pub(crate) type OpenFileEntries = LinkedList<OpenFileEntry>;

impl OpenFileEntry {
    pub(crate) fn load(path: impl AsRef<Path>) -> core::result::Result<Self, LoadError> {
        let path: String = Self::load_path(&path)?;
        let file_name = Self::load_file_name(&path)?;
        let text_buf = Self::load_text_buf(&path)?;

        Ok(Self {
            path,
            file_name,
            text_buf,
        })
    }

    fn load_path(path: impl AsRef<Path>) -> core::result::Result<String, PathLoadError> {
        Ok(path
            .as_ref()
            .to_str()
            .ok_or_else(|| PathLoadError::InvalidUnicodeCharsInPath(path.as_ref().to_owned()))?
            .to_owned()
        )
    }

    fn load_file_name(path: impl AsRef<Path>) -> core::result::Result<String, FileNameLoadError> {
        path.as_ref()
            .file_name()
            .ok_or_else(|| FileNameLoadError::AbsentFileNameInPath(path.as_ref().to_owned()))?
            .to_owned()
            .into_string()
            .map_err(|invalid_file_name| {
                FileNameLoadError::InvalidUnicodeCharsInFileName(
                    path.as_ref().to_owned(),
                    invalid_file_name,
                )
            })
    }

    fn load_text_buf(
        path: impl AsRef<Path>,
    ) -> core::result::Result<gtk::TextBuffer, TextBufLoadError> {
        let text_buf = gtk::TextBuffer::new(None);
        text_buf.set_text(
            &std::fs::read_to_string(&path)
                .map_err(|err| TextBufLoadError::IO(path.as_ref().to_owned(), err))?,
        );

        Ok(text_buf)
    }
}

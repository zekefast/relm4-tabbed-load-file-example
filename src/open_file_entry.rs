use derive_more::From;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
#[derive(Debug, From)]
pub(crate) enum Error {
    #[from]
    Load(LoadError),
}

#[derive(Debug, From)]
pub(crate) enum LoadError {
    #[allow(dead_code)]
    #[from]
    Path(PathLoadError),
    #[allow(dead_code)]
    #[from]
    FileName(FileNameLoadError),
    #[allow(dead_code)]
    #[from]
    Content(ContentLoadError),
}

#[derive(Debug)]
pub(crate) enum FileNameLoadError {
    #[allow(dead_code)]
    AbsentFileNameInPath(PathBuf),
    #[allow(dead_code)]
    InvalidUnicodeCharsInFileName(PathBuf, OsString),
}

#[derive(Debug)]
pub(crate) enum ContentLoadError {
    #[allow(dead_code)]
    IO(PathBuf, std::io::Error),
}

#[derive(Debug)]
pub(crate) enum PathLoadError {
    #[allow(dead_code)]
    InvalidUnicodeCharsInPath(PathBuf),
}

#[allow(dead_code)]
type Result<T> = core::result::Result<T, Error>;

pub(crate) struct OpenFileEntry {
    pub(crate) path: OpenFilePath,
    pub(crate) file_name: String,
    pub(crate) content: String,
}

pub(crate) type OpenFilePath = String;

// GOTCHA: Set AdditionalPayload to () by default, so users of OpenFileEntries can omit generic
//    parameter when they have no payload to store.
pub(crate) type OpenFileEntries<AdditionalPayload = ()> = HashMap<OpenFilePath, (OpenFileEntry, AdditionalPayload)>;

impl OpenFileEntry {
    pub(crate) fn load(path: impl AsRef<Path>) -> core::result::Result<Self, LoadError> {
        let path: String = Self::load_path(&path)?;
        let file_name = Self::load_file_name(&path)?;
        let content = Self::load_content(&path)?;

        Ok(Self {
            path,
            file_name,
            content,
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

    fn load_content(
        path: impl AsRef<Path>,
    ) -> core::result::Result<String, ContentLoadError> {
        std::fs::read_to_string(&path)
            .map_err(|err| ContentLoadError::IO(path.as_ref().to_owned(), err))
    }
}

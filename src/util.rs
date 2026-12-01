use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};

pub fn bytes_to_path(mut bytes: Vec<u8>) -> PathBuf {
    if bytes.last() == Some(&0) {
        bytes.pop();
    }

    PathBuf::from(OsString::from_vec(bytes))
}

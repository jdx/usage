//! The `~`, `~user`, `$VAR` and `${VAR}` a path being completed can start with.
//!
//! Shells hand `complete-word` the word as typed, so these are looked up here — and only
//! looked up. A candidate keeps the spelling that was typed, which the shell expands when the
//! line runs.

use std::env;
use std::ffi::OsString;
use std::path::{PathBuf, is_separator};

/// A word that starts with something a shell would replace by a directory.
#[derive(Debug)]
pub(crate) struct Expansion<'a> {
    /// The typed prefix and the separators after it: `~/`, `${HOME}/`, or a lone `~`.
    pub prefix: &'a str,
    /// The directory the prefix stands for.
    pub dir: PathBuf,
    /// What follows the prefix, relative to `dir`.
    pub rest: &'a str,
}

impl<'a> Expansion<'a> {
    /// `None` when the word has no such prefix, or it names nothing: an unset or empty
    /// variable, an unknown user.
    ///
    /// A variable counts only once a separator follows it. Without one the name may still be
    /// half typed, and completing it is the shell's business.
    pub fn of(word: &'a str) -> Option<Self> {
        let end = word.find(is_separator);
        let first = &word[..end.unwrap_or(word.len())];
        let dir = if let Some(user) = first.strip_prefix('~') {
            if user.is_empty() {
                env::home_dir()?
            } else {
                user_home(user)?
            }
        } else {
            end?;
            let name = first.strip_prefix('$')?;
            let name = match name.strip_prefix('{') {
                Some(braced) => braced.strip_suffix('}')?,
                None => name,
            };
            PathBuf::from(variable(name)?)
        };
        let rest = word[first.len()..].trim_start_matches(is_separator);
        Some(Self {
            prefix: &word[..word.len() - rest.len()],
            dir,
            rest,
        })
    }
}

fn variable(name: &str) -> Option<OsString> {
    let mut chars = name.chars();
    let starts = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    if !starts || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    env::var_os(name).filter(|value| !value.is_empty())
}

/// The home directory of another user, from the system's user database.
///
/// `getpwnam_r` rather than `/etc/passwd`, which on macOS and on hosts backed by a directory
/// service does not list the people who log in.
#[cfg(unix)]
fn user_home(name: &str) -> Option<PathBuf> {
    use std::ffi::{CStr, CString};
    use std::os::unix::ffi::OsStringExt;

    // Also what keeps a prefix left unquoted on insertion free of shell metacharacters.
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        return None;
    }
    let name = CString::new(name).ok()?;
    let mut buffer: Vec<libc::c_char> = vec![0; 1024];
    loop {
        // SAFETY: `passwd` is a plain C struct that `getpwnam_r` fills in, and all-zero is a
        // valid value of its integers and pointers.
        let mut record: libc::passwd = unsafe { std::mem::zeroed() };
        let mut found = std::ptr::null_mut();
        // SAFETY: every pointer is to a live local, and the length is the buffer's own.
        let status = unsafe {
            libc::getpwnam_r(
                name.as_ptr(),
                &mut record,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            )
        };
        if status == libc::ERANGE && buffer.len() < 1 << 20 {
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }
        if status != 0 || found.is_null() || record.pw_dir.is_null() {
            return None;
        }
        // SAFETY: on success `pw_dir` is a NUL-terminated string inside `buffer`, which is
        // still alive here.
        let dir = unsafe { CStr::from_ptr(record.pw_dir) };
        return Some(OsString::from_vec(dir.to_bytes().to_vec()).into());
    }
}

#[cfg(not(unix))]
fn user_home(_name: &str) -> Option<PathBuf> {
    None
}

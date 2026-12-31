//! Opens module files safely: only if a trusted key signed their manifest
//! and the file matches it, read-only, immutable, and only if they're in a
//! format this app understands.
//!
//! This is the only place that opens modules, so every module the app reads
//! has passed these checks.

use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::core::error::{ModuleError, Result};
use crate::core::integrity::manifest::{self, Manifest, ModuleKind, Sidecars};
use crate::core::integrity::lexicon_tree;
use crate::core::integrity::pins;
use crate::core::integrity::trust::{self, Trust};

/// The basic Bible module format version (`module.formatVersion`).
pub const SUPPORTED_FORMAT_VERSION: i64 = 2;

/// The Bible module format versions this app reads. Format 3 is format 2
/// whose words may also carry `morph` (a grammar tag) and several Strong's
/// numbers in `strong`; the generator writes it only for modules that use
/// them, so an older app refuses such a module as too new instead of
/// computing a different content root.
pub const SUPPORTED_FORMAT_VERSIONS: &[i64] = &[SUPPORTED_FORMAT_VERSION, 3];

/// The lexicon module format version this app reads. Each kind of module
/// counts its format versions separately
/// (bible-nav-modules/docs/lexicon-format.md).
pub const LEXICON_FORMAT_VERSION: i64 = 1;

/// Tables every lexicon module has.
const LEXICON_TABLES: [&str; 3] = ["module", "entries", "lookups"];

/// Tables every format-2 module has.
const REQUIRED_TABLES: [&str; 7] = [
    "module",
    "testaments",
    "books",
    "chapters",
    "paragraphs",
    "verses",
    "headings",
];

/// An open, checked module.
///
/// The connection is private, so other code can only reach it through
/// `conn()`, which hands out a shared reference (`&Connection`). That lets
/// callers run queries but not close or replace the connection.
pub struct ModuleDb {
    conn: Connection,
    /// Whether it matched a pinned text or lexicon (`pins.rs`).
    pinned: bool,
    kind: ModuleKind,
    /// For a lexicon, what it can be found by, such as "strong:H", from its
    /// signed manifest.
    lookups: Vec<String>,
    /// The module's id, version and file SHA-256, from its signed manifest:
    /// what a search index built from it is named after and checked against.
    id: String,
    version: String,
    file_sha256: String,
}

impl ModuleDb {
    /// Opens a module, after checking it against the signed manifest beside
    /// it with the keys this app trusts now (`trust.rs`).
    pub fn open(path: &Path) -> Result<Self> {
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self::open_checked(
            path,
            &manifest::sidecars(path),
            &file_name,
            &trust::current(),
        )
    }

    /// Opens a module whose manifest may be elsewhere, such as a bundled
    /// module being unpacked under a temporary name. `file_name` is the name
    /// its manifest must give.
    ///
    /// The manifest, its signature, and the file's SHA-256 are checked
    /// before SQLite reads the file, so a damaged or altered file never
    /// reaches the database engine. Then it opens read-only and immutable:
    /// `immutable=1` tells SQLite the file never changes, so it never creates
    /// journal or lock files next to it. That keeps modules usable on
    /// read-only media such as a thumb drive.
    pub fn open_checked(
        path: &Path,
        sidecars: &Sidecars,
        file_name: &str,
        trust: &Trust,
    ) -> Result<Self> {
        let manifest =
            manifest::verify(path, sidecars, file_name, trust, SUPPORTED_FORMAT_VERSIONS)?;
        let uri = format!("{}?immutable=1", file_uri(path));
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = Connection::open_with_flags(uri, flags)?;
        let kind = manifest.module_kind();
        pins::check_kind(&manifest)?;
        let pinned = match kind {
            ModuleKind::Bible => {
                check_format(&conn, manifest.module.format_version)?;
                check_identity(&conn, &manifest)?;
                pins::check_text(&conn, &manifest, pins::PINNED_EDITIONS)?.is_some()
            }
            ModuleKind::Lexicon => {
                check_lexicon_format(&conn)?;
                check_identity(&conn, &manifest)?;
                let roots = lexicon_tree::check_roots(&conn, &manifest)?;
                pins::check_pinned_lexicon(&manifest, &roots.content, pins::PINNED_LEXICONS)?
                    .is_some()
            }
        };
        let id = manifest.module.id.clone();
        let version = manifest.module.version.clone();
        let file_sha256 = manifest.file.sha256.to_ascii_lowercase();
        let lookups = manifest
            .entries
            .map(|entries| entries.lookups)
            .unwrap_or_default();
        Ok(Self {
            conn,
            pinned,
            kind,
            lookups,
            id,
            version,
            file_sha256,
        })
    }

    /// A Bible or a lexicon.
    pub fn kind(&self) -> ModuleKind {
        self.kind
    }

    /// For a lexicon, what it can be found by, such as "strong:H".
    pub fn lookups(&self) -> &[String] {
        &self.lookups
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// The module's id, as its signed manifest gives it.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The module's version, as its signed manifest gives it.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The SHA-256 of the module file (lower-case hex), which was checked
    /// against the signed manifest when the module opened.
    pub fn file_sha256(&self) -> &str {
        &self.file_sha256
    }

    /// Whether this app pins this module: its text, or a lexicon's whole
    /// content, is exactly the one this app knows.
    pub fn is_pinned(&self) -> bool {
        self.pinned
    }
}

/// Rejects files that aren't Bible modules of a format this app reads, or
/// whose format isn't the one their manifest gives, with a reason a person
/// can read.
fn check_format(conn: &Connection, manifest_format: i64) -> Result<()> {
    for table in REQUIRED_TABLES {
        let exists: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
            [table],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(ModuleError::Unsupported(format!(
                "the {table} table is missing"
            )));
        }
    }

    let has_version: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('module') WHERE name = 'formatVersion')",
        [],
        |row| row.get(0),
    )?;
    if !has_version {
        return Err(ModuleError::Unsupported(
            "it has no format version, so it predates format 1".into(),
        ));
    }

    let version: i64 = conn.query_row("SELECT formatVersion FROM module", [], |row| row.get(0))?;
    if !SUPPORTED_FORMAT_VERSIONS.contains(&version) {
        return Err(ModuleError::Unsupported(format!(
            "format version {version} isn't supported (this app reads versions {SUPPORTED_FORMAT_VERSIONS:?})"
        )));
    }
    if version != manifest_format {
        return Err(ModuleError::Untrusted(format!(
            "it has format version {version}, but its manifest says {manifest_format}"
        )));
    }
    Ok(())
}

/// Rejects files that aren't lexicon modules of the format this app reads.
fn check_lexicon_format(conn: &Connection) -> Result<()> {
    for table in LEXICON_TABLES {
        let exists: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
            [table],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(ModuleError::Unsupported(format!(
                "the {table} table is missing"
            )));
        }
    }
    let (version, module_type): (i64, String) =
        conn.query_row("SELECT formatVersion, moduleType FROM module", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
    if module_type != "lexicon" {
        return Err(ModuleError::Untrusted(format!(
            "its manifest says it's a lexicon, but the module says it's a {module_type}"
        )));
    }
    if version != LEXICON_FORMAT_VERSION {
        return Err(ModuleError::Unsupported(format!(
            "lexicon format version {version} isn't supported (this app reads version {LEXICON_FORMAT_VERSION})"
        )));
    }
    Ok(())
}

/// Checks the module says it's the module its manifest names.
fn check_identity(conn: &Connection, manifest: &Manifest) -> Result<()> {
    let (id, version): (Option<String>, String) =
        conn.query_row("SELECT fetchId, version FROM module", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
    if id.as_deref() != Some(manifest.module.id.as_str()) || version != manifest.module.version {
        return Err(ModuleError::Untrusted(format!(
            "it says it's {} {version}, but its manifest is for {} {}",
            id.unwrap_or_default(),
            manifest.module.id,
            manifest.module.version
        )));
    }
    Ok(())
}

/// Turns a file path into a SQLite URI, so that options like `immutable` can
/// be added. Anything with a special meaning in a URI, such as a space, `#`,
/// or `?`, is percent-encoded so it stays part of the path.
fn file_uri(path: &Path) -> String {
    let bytes = path.as_os_str().as_encoded_bytes();
    let mut uri = String::from("file:");
    let mut rest = bytes;

    // Windows drive paths like C:\Bible become file:/C:/Bible.
    if cfg!(windows) && bytes.len() >= 2 && bytes[1] == b':' {
        uri.push('/');
        uri.push(bytes[0] as char);
        uri.push(':');
        rest = &bytes[2..];
    }

    for &byte in rest {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                uri.push(byte as char)
            }
            b'\\' if cfg!(windows) => uri.push('/'),
            _ => uri.push_str(&format!("%{byte:02X}")),
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::test_support::{copy_module, fixture_path, kjv, sign_copy, test_key};

    /// Signs `path` with the test key as `id` `version`, then opens it.
    fn open_signed(path: &Path, id: &str, version: &str) -> Result<ModuleDb> {
        sign_copy(path, id, version, SUPPORTED_FORMAT_VERSION, &test_key());
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        ModuleDb::open_checked(
            path,
            &manifest::sidecars(path),
            &name,
            &Trust::only(&[test_key().verifying_key()]),
        )
    }

    fn fake_module(sql: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tst-1.0.0.db");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(sql).unwrap();
        drop(conn);
        (dir, path)
    }

    #[test]
    fn opens_the_bundled_kjv() {
        let db = kjv();
        let version: i64 = db
            .conn()
            .query_row("SELECT formatVersion FROM module", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SUPPORTED_FORMAT_VERSION);
    }

    #[test]
    fn is_read_only() {
        let db = kjv();
        let result = db.conn().execute("DELETE FROM verses", []);
        assert!(result.is_err(), "writing to a module should fail");
    }

    #[test]
    fn refuses_a_copy_with_one_byte_changed() {
        let dir = tempfile::tempdir().unwrap();
        let copy = copy_module(&fixture_path(), dir.path());
        let mut bytes = std::fs::read(&copy).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 1;
        std::fs::write(&copy, bytes).unwrap();
        let error = ModuleDb::open(&copy).err().expect("should be refused");
        assert!(error.to_string().contains("damaged or altered"), "{error}");
    }

    #[test]
    fn refuses_a_module_without_its_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let copy = dir.path().join(fixture_path().file_name().unwrap());
        std::fs::copy(fixture_path(), &copy).unwrap();
        let error = ModuleDb::open(&copy).err().expect("should be refused");
        assert!(error.to_string().contains("is missing"), "{error}");
    }

    #[test]
    fn refuses_a_module_that_is_not_what_its_manifest_names() {
        let dir = tempfile::tempdir().unwrap();
        let copy = dir.path().join("grc_tr-1.0.0.db");
        std::fs::copy(fixture_path(), &copy).unwrap();
        let error = open_signed(&copy, "grc_tr", "1.0.0")
            .err()
            .expect("should be refused");
        assert!(
            error
                .to_string()
                .contains("but its manifest is for grc_tr 1.0.0"),
            "{error}"
        );
    }

    #[test]
    fn opens_paths_with_spaces_and_uri_characters() {
        let dir = tempfile::tempdir().unwrap();
        let odd = dir.path().join("my Bible #1 ?copy%.db");
        std::fs::copy(fixture_path(), &odd).unwrap();
        let version: String = kjv()
            .conn()
            .query_row("SELECT version FROM module", [], |row| row.get(0))
            .unwrap();
        open_signed(&odd, "eng_kjv", &version).expect("odd file names should open");
    }

    #[test]
    fn rejects_old_format_modules() {
        let (_dir, path) = fake_module(
            "CREATE TABLE module (name TEXT);
             CREATE TABLE books (id INTEGER);
             CREATE TABLE chapters (id INTEGER);
             CREATE TABLE verses (id INTEGER);",
        );
        let error = open_signed(&path, "tst", "1.0.0")
            .err()
            .expect("old format should be rejected");
        assert!(error.to_string().contains("table is missing"), "{error}");
    }

    #[test]
    fn rejects_unknown_format_versions() {
        let (_dir, path) = fake_module(&format_module(4));
        let error = open_signed(&path, "tst", "1.0.0")
            .err()
            .expect("version 4 should be rejected");
        assert!(
            error
                .to_string()
                .contains("format version 4 isn't supported"),
            "{error}"
        );
    }

    #[test]
    fn rejects_a_format_its_manifest_does_not_give() {
        // Format 3 is read, but this manifest says 2.
        let (_dir, path) = fake_module(&format_module(3));
        let error = open_signed(&path, "tst", "1.0.0")
            .err()
            .expect("a format that differs from the manifest's should be rejected");
        assert!(
            error.to_string().contains("but its manifest says 2"),
            "{error}"
        );
    }

    fn format_module(version: i64) -> String {
        format!(
            "CREATE TABLE module (formatVersion INTEGER, fetchId TEXT, version TEXT);
             INSERT INTO module VALUES ({version}, 'tst', '1.0.0');
             CREATE TABLE testaments (id INTEGER);
             CREATE TABLE books (id INTEGER);
             CREATE TABLE chapters (id INTEGER);
             CREATE TABLE paragraphs (id INTEGER);
             CREATE TABLE verses (id INTEGER);
             CREATE TABLE headings (id INTEGER);"
        )
    }

    #[test]
    fn rejects_files_that_are_not_databases() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes-1.0.0.db");
        std::fs::write(&path, "not a database, just some text that is long enough").unwrap();
        assert!(open_signed(&path, "notes", "1.0.0").is_err());
    }

    #[test]
    fn encodes_special_characters_in_uris() {
        let uri = file_uri(Path::new("/tmp/a b#c?d%e.db"));
        assert_eq!(uri, "file:/tmp/a%20b%23c%3Fd%25e.db");
    }
}

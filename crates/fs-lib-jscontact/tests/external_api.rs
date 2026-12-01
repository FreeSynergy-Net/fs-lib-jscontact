//! The public API as another crate sees it: no crate-private access, no struct literals of
//! `#[non_exhaustive]` types.

use fs_lib_jscontact::card::EmailAddress;
use fs_lib_jscontact::{Card, Error, ImportedCard, Importer, Issue, Original, Result};

struct MiniImporter;

impl Importer for MiniImporter {
    fn media_type(&self) -> &'static str {
        "text/plain"
    }

    fn import(&self, text: &str) -> Result<Vec<Result<ImportedCard>>> {
        if text.is_empty() {
            return Err(Error::Invalid(vec![Issue::new("/", "empty input")]));
        }
        Ok(text
            .lines()
            .map(|line| {
                let card = Card::new(
                    "individual",
                    line,
                    format!("urn:uuid:{line}"),
                    "2026-12-01T10:00:00Z",
                );
                let original = Original::new(self.media_type(), line.as_bytes());
                Ok(ImportedCard::new(card, Some(original)))
            })
            .collect())
    }
}

#[test]
fn an_importer_written_outside_the_crate_works() {
    let items = MiniImporter.import("Amara\nBob").unwrap();
    assert_eq!(items.len(), 2);
    let first = items[0].as_ref().unwrap();
    assert_eq!(first.original.as_ref().unwrap().bytes, b"Amara");
    assert_eq!(first.original.as_ref().unwrap().media_type, "text/plain");
    assert!(
        MiniImporter
            .import_each("A")
            .unwrap()
            .next()
            .unwrap()
            .is_ok()
    );
}

#[test]
fn an_importer_reports_problems_through_issue_new() {
    match MiniImporter.import("") {
        Err(Error::Invalid(issues)) => {
            assert_eq!(issues.len(), 1);
            assert_eq!(issues[0].path, "/");
            assert_eq!(issues[0].message, "empty input");
            assert_eq!(issues[0].to_string(), "/: empty input");
        }
        other => panic!("expected Error::Invalid, got {other:?}"),
    }
}

#[test]
fn a_sub_object_is_built_by_default_and_field_assignment() {
    let mut email = EmailAddress::default();
    email.address = "amara@example.org".into();
    email.pref = Some(1);
    assert_eq!(email.address, "amara@example.org");
    assert_eq!(email.pref, Some(1));
}

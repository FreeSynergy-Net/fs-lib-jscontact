//! The [`Importer`] and [`Exporter`] contracts.
//!
//! Pattern: Strategy + Adapter — the repository depends on these traits only; every foreign
//! format (vCard now, CardDAV / CSV later) is an adapter implementing them.

use crate::card::Card;
use crate::error::Result;

/// The untouched source of one imported card, kept byte for byte.
///
/// Pattern: none (plain value) — media type and bytes, nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Original {
    /// Media type of the source, e.g. `text/vcard`.
    pub media_type: String,
    /// The raw bytes.
    pub bytes: Vec<u8>,
}

impl Original {
    /// An original of the given media type and raw bytes.
    pub fn new(media_type: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Original {
            media_type: media_type.into(),
            bytes: bytes.into(),
        }
    }
}

/// A card read from a foreign format, with the untouched source text when there is one.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ImportedCard {
    /// The converted, validated card.
    pub card: Card,
    /// The source text of this card, if the format has a text form worth keeping.
    pub original: Option<Original>,
}

impl ImportedCard {
    /// An imported card with its untouched source, if there is one.
    pub fn new(card: Card, original: Option<Original>) -> Self {
        ImportedCard { card, original }
    }
}

/// Pattern: Strategy — reads cards from the text of one foreign format (each format is an adapter).
pub trait Importer: Send + Sync {
    /// Media type this importer reads (e.g. `text/vcard`).
    fn media_type(&self) -> &'static str;

    /// Parse `text` into cards. One entry per source item; items that cannot be converted are
    /// `Err` and reported by the caller, never silently dropped. `Err` for the whole call means
    /// the text is unusable as a whole.
    fn import(&self, text: &str) -> Result<Vec<Result<ImportedCard>>>;

    /// [`Importer::import`], one item at a time, so a large file does not stand in memory as cards.
    fn import_each<'a>(&'a self, text: &'a str) -> Result<ImportItems<'a>> {
        Ok(Box::new(self.import(text)?.into_iter()))
    }
}

/// The items of a file, as they are read.
pub type ImportItems<'a> = Box<dyn Iterator<Item = Result<ImportedCard>> + Send + 'a>;

/// Pattern: Strategy — writes one card as text of one foreign format (each format is an adapter).
pub trait Exporter: Send + Sync {
    /// Media type this exporter produces.
    fn output_media_type(&self) -> &'static str;

    /// The card as text of this format.
    fn export(&self, card: &Card) -> Result<String>;
}

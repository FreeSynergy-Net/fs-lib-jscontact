//! The `sub_object!` macro: the skeleton every JSContact sub-object shares.
//!
//! Pattern: Template method (macro form) — `@type`, typed members and a flattened `extra` map for
//! lossless round trips are fixed here; each object only lists its own members.

macro_rules! sub_object {
    // `labelled`: the object also has the three members RFC 9553 gives every contact point and resource, after its own.
    (labelled $(#[$m:meta])* $name:ident { $( $(#[$fm:meta])* $f:ident : $t:ty ),* $(,)? }) => {
        $crate::card::sub_object::sub_object!($(#[$m])* $name {
            $( $(#[$fm])* $f: $t, )*
            #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
            contexts: std::collections::BTreeMap<String, bool>,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pref: Option<u32>,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            label: Option<String>,
        });
    };
    ($(#[$m:meta])* $name:ident { $( $(#[$fm:meta])* $f:ident : $t:ty ),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
        #[non_exhaustive]
        #[serde(default)]
        pub struct $name {
            #[serde(rename = "@type", default, skip_serializing_if = "Option::is_none")]
            pub type_: Option<String>,
            $( $(#[$fm])* pub $f: $t, )*
            #[serde(flatten)]
            pub extra: $crate::card::Extra,
        }
    };
}

pub(super) use sub_object;

use crate::cards::ParserCard;
use lazy_static::lazy_static;
use regex::Regex;

pub fn path_to_string(path: Vec<String>) -> String {
    path.join(" >> ")
}

pub fn field_type_name_is_balance(type_name: &str) -> bool {
    (type_name == "Balance")
        || (type_name == "T::Balance")
        || (type_name == "BalanceOf<T>")
        || (type_name == "ExtendedBalance")
        || (type_name == "BalanceOf<T, I>")
        || (type_name == "DepositBalance")
        || (type_name == "PalletBalanceOf<T>")
}

pub fn field_type_name_is_account(type_name: &str) -> bool {
    (type_name == "AccountId32") || (type_name == "AccountId20")
}

/// Whether a field is a `remark`, whose bytes are free-form user text.
///
/// In FRAME, `System::remark`, `System::remark_with_event` and
/// `pallet_remark::store` all name their `Vec<u8>` argument `remark`.
/// Metadata has no "text" type for `Vec<u8>`, so the field name is the only
/// signal. It is matched in any pallet, and only applies to a byte sequence or
/// array; any other type under that name is decoded as usual.
///
/// The bytes never decide whether a field is text: guessing text from content
/// on the signing screen would let a payload choose how it is displayed. How a
/// remark is shown is decided by [`text_or_hex_card`].
pub fn field_name_is_remark(field_name: &str) -> bool {
    field_name == "remark"
}

/// Card for the bytes of a `remark` (see [`field_name_is_remark`]), the same in
/// both decoders: text when the bytes are valid UTF-8 and nothing in them can
/// hide or reorder what the user reads (see `HIDES_OR_REORDERS_TEXT`),
/// otherwise hex, as any other byte blob.
pub fn text_or_hex_card(bytes: Vec<u8>) -> ParserCard {
    match String::from_utf8(bytes) {
        Ok(text) if !HIDES_OR_REORDERS_TEXT.is_match(&text) => ParserCard::Text(text),
        Ok(text) => ParserCard::Default(bytes_to_display(text.as_bytes())),
        Err(error) => ParserCard::Default(bytes_to_display(error.as_bytes())),
    }
}

lazy_static! {
    /// Characters a signing screen must not show as text, by Unicode property:
    /// control characters including line breaks (`Cc`), format characters such
    /// as bidirectional overrides, zero-width characters and tags (`Cf`), line
    /// and paragraph separators (`Zl`, `Zp`), and characters that render as
    /// nothing (`Default_Ignorable_Code_Point`). Variation selectors are allowed:
    /// they only pick a glyph style, e.g. the emoji style of a heart symbol.
    static ref HIDES_OR_REORDERS_TEXT: Regex = Regex::new(
        r"[\p{Cc}\p{Cf}\p{Zl}\p{Zp}[\p{Default_Ignorable_Code_Point}--\p{Variation_Selector}]]"
    )
    .expect("constructed from checked static value");
}

/// How a byte blob (`Vec<u8>`, `[u8; N]`) is shown on the signing screen in
/// both decoders: `0x`-prefixed lowercase hex, as other Polkadot tools show
/// hashes and bytes, so the user can compare it with what they expect to sign.
pub fn bytes_to_display(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(bytes))
}

pub fn field_type_name_is_call(type_name: &str) -> bool {
    (type_name == "Call") || (type_name == "RuntimeCall")
}

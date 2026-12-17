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

/// Fields whose bytes are user text, shown as a text card (both decoders).
pub fn field_name_is_text(field_name: &str) -> bool {
    field_name == "remark"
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

//! The wallet commands that messages tell the user to run, spelled once so a
//! rename of one command cannot strand advice in the vault, the store, the
//! Bankr client and the wallet commands.

pub const SETUP: &str = "hyperliquid setup";
pub const SET_DEFAULT: &str = "hyperliquid account set-default <WALLET>";
pub const WALLET_CREATE: &str = "hyperliquid wallet create";
pub const WALLET_IMPORT: &str = "hyperliquid wallet import";
pub const WALLET_IMPORT_MNEMONIC: &str = "hyperliquid wallet import-mnemonic";
pub const WALLET_LOGIN: &str = "hyperliquid wallet login";

/// Back a wallet up before deleting it.
pub fn wallet_export(wallet: &str) -> String {
    format!("hyperliquid wallet export {wallet}")
}

/// Remove a wallet the CLI could not roll back.
pub fn wallet_delete(wallet: &str) -> String {
    format!("hyperliquid wallet delete {wallet}")
}

/// Revoke the API wallet an approval created, on the network it ran on.
pub fn api_wallet_revoke(name: Option<&str>, testnet: bool) -> String {
    let network = if testnet { " --testnet" } else { "" };
    let target = name.map_or_else(
        || " --unnamed".to_string(),
        |name| format!(" --name {}", shell_arg(name)),
    );
    format!("hyperliquid{network} api-wallet revoke{target}")
}

/// Quote `value` for a POSIX shell only when it is not a plain word.
fn shell_arg(value: &str) -> String {
    let plain = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':'));
    if plain {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_wallet_revoke_names_the_agent_and_the_network() {
        assert_eq!(
            api_wallet_revoke(Some("bot"), false),
            "hyperliquid api-wallet revoke --name bot"
        );
        assert_eq!(
            api_wallet_revoke(None, true),
            "hyperliquid --testnet api-wallet revoke --unnamed"
        );
    }

    #[test]
    fn api_wallet_revoke_quotes_a_name_a_shell_would_split() {
        assert_eq!(
            api_wallet_revoke(Some("my bot"), false),
            "hyperliquid api-wallet revoke --name 'my bot'"
        );
        assert_eq!(
            api_wallet_revoke(Some("it's"), false),
            "hyperliquid api-wallet revoke --name 'it'\\''s'"
        );
    }
}

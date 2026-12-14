//! The wallet commands that messages tell the user to run, spelled once so a
//! rename of one command cannot strand advice in the vault, the store, the
//! Bankr client and the wallet commands.

use std::path::Path;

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

/// A non-secret signer selector a revoke hint can repeat. Private keys and
/// passwords are never part of one.
#[derive(Debug, Clone, Copy)]
pub enum RevokeSigner<'a> {
    Account(&'a str),
    Ows(&'a str),
    Keystore(&'a Path),
    Bankr,
}

impl RevokeSigner<'_> {
    fn argument(self) -> String {
        match self {
            Self::Account(selector) => format!("--account={}", shell_arg(selector)),
            Self::Ows(selector) => format!("--ows-signer={}", shell_arg(selector)),
            Self::Keystore(path) => {
                format!("--keystore={}", shell_arg(&path.to_string_lossy()))
            }
            Self::Bankr => "--bankr".to_string(),
        }
    }
}

/// Revoke the API wallet an approval created, on the network it ran on.
pub fn api_wallet_revoke(
    name: Option<&str>,
    testnet: bool,
    signer: Option<RevokeSigner<'_>>,
) -> String {
    let network = if testnet { " --testnet" } else { "" };
    let target = name.map_or_else(
        || " --unnamed".to_string(),
        |name| format!(" --name={}", shell_arg(name)),
    );
    let signer = signer.map_or_else(String::new, |signer| format!(" {}", signer.argument()));
    format!("hyperliquid{network} api-wallet revoke{target}{signer}")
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
            api_wallet_revoke(Some("bot"), false, None),
            "hyperliquid api-wallet revoke --name=bot"
        );
        assert_eq!(
            api_wallet_revoke(None, true, None),
            "hyperliquid --testnet api-wallet revoke --unnamed"
        );
    }

    #[test]
    fn api_wallet_revoke_quotes_a_name_a_shell_would_split() {
        assert_eq!(
            api_wallet_revoke(Some("my bot"), false, None),
            "hyperliquid api-wallet revoke --name='my bot'"
        );
        assert_eq!(
            api_wallet_revoke(Some("it's"), false, None),
            "hyperliquid api-wallet revoke --name='it'\\''s'"
        );
    }

    #[test]
    fn api_wallet_revoke_keeps_a_name_that_starts_with_a_hyphen_a_value() {
        assert_eq!(
            api_wallet_revoke(Some("-bot"), false, None),
            "hyperliquid api-wallet revoke --name=-bot"
        );
    }

    #[test]
    fn api_wallet_revoke_repeats_a_non_secret_signer_selector() {
        assert_eq!(
            api_wallet_revoke(Some("bot"), false, Some(RevokeSigner::Account("alice"))),
            "hyperliquid api-wallet revoke --name=bot --account=alice"
        );
        assert_eq!(
            api_wallet_revoke(Some("bot"), true, Some(RevokeSigner::Ows("my wallet"))),
            "hyperliquid --testnet api-wallet revoke --name=bot --ows-signer='my wallet'"
        );
        assert_eq!(
            api_wallet_revoke(
                Some("bot"),
                false,
                Some(RevokeSigner::Keystore(Path::new("/tmp/my key")))
            ),
            "hyperliquid api-wallet revoke --name=bot --keystore='/tmp/my key'"
        );
        assert_eq!(
            api_wallet_revoke(Some("bot"), false, Some(RevokeSigner::Bankr)),
            "hyperliquid api-wallet revoke --name=bot --bankr"
        );
    }
}

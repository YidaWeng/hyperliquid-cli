mod support;

use std::collections::BTreeSet;

use hyperliquid_cli::commands;
use serde_json::json;

use support::{json_command, run_json};

#[test]
fn schema_group_lookup_returns_child_schemas() {
    let schemas = run_json(json_command().args([
        "--select",
        "command,description",
        "--max-results",
        "2",
        "schema",
        "subscribe",
    ]));
    let rows = schemas.as_array().unwrap();

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["command"], "hyperliquid subscribe trades");
    assert!(rows[0].get("description").is_some());
}

#[test]
fn schema_leaf_lookup_still_returns_single_schema_object() {
    let schema = run_json(json_command().args(["schema", "account", "portfolio"]));

    assert_eq!(schema["command"], "hyperliquid account portfolio <ADDRESS>");
    assert_eq!(schema["command_path"], json!(["account", "portfolio"]));
}

/// Every arg a command's spec declares secret is marked in the flat argument
/// contract and `writeOnly` in the derived JSON schema; nothing else is. The
/// one declaration in `CommandSpec` is what both markers report.
#[test]
fn secret_inputs_are_marked_write_only_and_nothing_else_is() {
    let mut marked = BTreeSet::new();
    for contract in commands::registry().commands() {
        let key = contract.command_key();
        let entry = serde_json::to_value(contract).unwrap();
        let args = entry["args"].as_array().unwrap();
        let json_schema = contract.json_schema();
        let properties = json_schema["properties"].as_object().unwrap();
        for input in &contract.inputs {
            let declared = contract.spec.arg(&input.id).is_some_and(|arg| arg.secret);
            let marker = declared.then_some(json!(true));
            let arg = args
                .iter()
                .find(|arg| arg["id"] == input.id.as_str())
                .unwrap();
            assert_eq!(
                arg.get("secret"),
                marker.as_ref(),
                "{key}: {} secret marker",
                input.id
            );
            assert_eq!(
                properties.get(input.id.as_str()).unwrap().get("writeOnly"),
                marker.as_ref(),
                "{key}: {} writeOnly",
                input.id
            );
            if declared {
                marked.insert(format!("{key} {}", input.id));
            }
        }
    }
    for expected in [
        "account add private_key",
        "wallet import private_key",
        "wallet import-mnemonic mnemonic",
        "wallet login api_key",
    ] {
        assert!(
            marked.contains(expected),
            "missing secret input {expected}: {marked:?}"
        );
    }
}

#[test]
fn schema_prints_the_secret_markers() {
    let schema = run_json(json_command().args(["schema", "account", "add"]));
    let args = schema["args"].as_array().unwrap();

    let private_key = args.iter().find(|arg| arg["id"] == "private_key").unwrap();
    assert_eq!(private_key["secret"], true);
    assert_eq!(
        schema["json_schema"]["properties"]["private_key"]["writeOnly"],
        true
    );

    let alias = args.iter().find(|arg| arg["id"] == "alias").unwrap();
    assert!(alias.get("secret").is_none(), "{alias}");
    assert!(
        schema["json_schema"]["properties"]["alias"]
            .get("writeOnly")
            .is_none()
    );
}

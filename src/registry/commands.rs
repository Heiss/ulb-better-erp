//! Commands of the registry itself.

use serde_json::{Value, json};
use ulb_core::registry as rules;

use super::{Call, Command, CommandFuture, Method, all_switches, bundles, commands};

inventory::submit! {
    Command {
        bundle: rules::CORE,
        name: "core.registry.show",
        method: Method::Get,
        path: "/api/registry",
        status: 200,
        description: "Lists the feature bundles with their switches and every command with its REST route. \
            Readable by every signed-in account.",
        input_schema: || json!({ "type": "object", "additionalProperties": false }),
        run: show,
    }
}

fn show(_call: Call) -> CommandFuture {
    Box::pin(async move {
        let switches = all_switches().await?;
        let bundles: Vec<Value> = bundles()
            .into_iter()
            .map(|bundle| {
                let spaces: Vec<Value> = switches
                    .iter()
                    .filter(|switch| switch.bundle == bundle.key && switch.space != rules::INSTANCE)
                    .map(|switch| json!({ "space_id": switch.space, "on": switch.enabled }))
                    .collect();
                json!({
                    "key": bundle.key,
                    "description": bundle.description,
                    "depends_on": bundle.depends_on,
                    "on": rules::is_on(bundle.key, None, &switches, &super::depends_on),
                    // The bundle that keeps it off: itself or a dependency (#268).
                    "off_by": rules::first_off(bundle.key, None, &switches, &super::depends_on),
                    "spaces": spaces,
                })
            })
            .collect();
        let commands: Vec<Value> = commands()
            .into_iter()
            .map(|command| {
                json!({
                    "name": command.name,
                    "bundle": command.bundle,
                    "method": command.method.as_str(),
                    "path": command.path,
                    "description": command.description,
                })
            })
            .collect();
        Ok(json!({ "bundles": bundles, "commands": commands }))
    })
}

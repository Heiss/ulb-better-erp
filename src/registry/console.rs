//! Operator commands for the switches. Changing a switch over REST or MCP
//! needs the operator role of #9; until then only the console can.

use laravel::console::{Console, command};

use super::{bundles, set_switch};

/// Switch a feature bundle on or off for the instance or one space.
#[command("bundle:switch")]
pub async fn switch(
    /// Key of the bundle, as `bundle:list` shows it.
    bundle: String,
    /// `on` or `off`.
    state: String,
    /// Space id; without it the switch is for the whole instance.
    #[arg(long)]
    space: Option<u64>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let enabled = match state.as_str() {
        "on" => true,
        "off" => false,
        _ => {
            console.error(format!("state must be `on` or `off`, not `{state}`"));
            return Ok(1);
        }
    };
    if !bundles().iter().any(|entry| entry.key == bundle) {
        console.error(format!("no bundle `{bundle}`; the core has no switch"));
        return Ok(1);
    }
    let space = space.unwrap_or(ulb_core::registry::INSTANCE);
    set_switch(&bundle, space, enabled).await?;
    let scope = if space == ulb_core::registry::INSTANCE {
        "the instance".to_owned()
    } else {
        format!("space {space}")
    };
    console.success(format!("Bundle `{bundle}` is {state} for {scope}."));
    Ok(0)
}

/// List the feature bundles and their stored switches.
#[command("bundle:list")]
pub async fn list(console: &mut Console) -> laravel::Result<()> {
    let switches = super::all_switches().await?;
    for bundle in bundles() {
        let instance = ulb_core::registry::first_off(bundle.key, None, &switches, &super::depends_on);
        let spaces: Vec<String> = switches
            .iter()
            .filter(|switch| switch.bundle == bundle.key && switch.space != ulb_core::registry::INSTANCE)
            .map(|switch| format!("space {}: {}", switch.space, if switch.enabled { "on" } else { "off" }))
            .collect();
        console.line(format!(
            "{} {} {}{}",
            bundle.key,
            match &instance {
                None => "on".to_owned(),
                Some(off) if off == bundle.key => "off".to_owned(),
                Some(dependency) => format!("off (needs {dependency})"),
            },
            bundle.description,
            if spaces.is_empty() {
                String::new()
            } else {
                format!(" ({})", spaces.join(", "))
            }
        ));
    }
    Ok(())
}

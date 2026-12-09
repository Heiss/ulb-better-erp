//! Permission keys of the organisation (#9, `okf/architecture/roles.md`).
//! Each key is declared here and checked by the organisation commands.

use crate::roles::PermissionEntry;

/// Add organisation levels; a level can change visibility, so root only.
pub const KINDS_MANAGE: &str = "org.kinds.manage";
/// Create, rename, move and delete units in the scope.
pub const UNITS_MANAGE: &str = "org.units.manage";
/// Create a unit of an isolated level (an institute): it hides its data
/// from its peers, so it needs a key of its own.
pub const UNITS_ISOLATE: &str = "org.units.isolate";
/// Add and remove members of units in the scope.
pub const MEMBERS_MANAGE: &str = "org.members.manage";
/// See the persons of units in the scope beyond the own units (RCH-02).
pub const PEOPLE_VIEW: &str = ulb_core::org::roles::PEOPLE_VIEW;
/// Release data of units in the scope to other units, and withdraw it.
pub const SHARES_MANAGE: &str = "org.shares.manage";

inventory::submit! {
    PermissionEntry {
        key: KINDS_MANAGE,
        root_only: true,
        description: "Add organisation levels (only on roles of the root unit).",
    }
}
inventory::submit! {
    PermissionEntry {
        key: UNITS_MANAGE,
        root_only: false,
        description: "Create, rename, move and delete organisation units in the scope.",
    }
}
inventory::submit! {
    PermissionEntry {
        key: UNITS_ISOLATE,
        root_only: false,
        description: "Create units of an isolated level (an institute) in the scope.",
    }
}
inventory::submit! {
    PermissionEntry {
        key: MEMBERS_MANAGE,
        root_only: false,
        description: "Add people to units in the scope and remove them.",
    }
}
inventory::submit! {
    PermissionEntry {
        key: PEOPLE_VIEW,
        root_only: false,
        description: "See who works in the units of the scope, beyond one's own units (RCH-02).",
    }
}
inventory::submit! {
    PermissionEntry {
        key: SHARES_MANAGE,
        root_only: false,
        description: "Release data of units in the scope to other units and withdraw releases.",
    }
}

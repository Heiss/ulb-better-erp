use std::collections::BTreeSet;

use super::*;
use crate::org::{Kind, Share, Unit};

const ROOT: UnitId = 1;
const DIVISION: UnitId = 2;
const DEPARTMENT: UnitId = 3;
const TEAM_A: UnitId = 4;
const TEAM_B: UnitId = 5;
const INSTITUTE_1: UnitId = 7;
const INSTITUTE_1_TEAM: UnitId = 8;
const INSTITUTE_2: UnitId = 9;

const UNITS_MANAGE: &str = "org.units.manage";
const KINDS_MANAGE: &str = "org.kinds.manage";

fn kind(key: &str, isolated: bool) -> Kind {
    Kind {
        key: key.into(),
        label: key.into(),
        isolated,
        owns_services: false,
    }
}

fn unit(id: UnitId, parent: Option<UnitId>, kind: &str) -> Unit {
    Unit {
        id,
        parent,
        kind: kind.into(),
    }
}

/// Root, a division with a department and two teams, two institutes.
fn tree_with(shares: Vec<Share>) -> OrgTree {
    OrgTree::new(
        vec![
            kind("directorate", false),
            kind("division", false),
            kind("department", false),
            kind("team", false),
            kind("institute", true),
        ],
        vec![
            unit(ROOT, None, "directorate"),
            unit(DIVISION, Some(ROOT), "division"),
            unit(DEPARTMENT, Some(DIVISION), "department"),
            unit(TEAM_A, Some(DEPARTMENT), "team"),
            unit(TEAM_B, Some(DEPARTMENT), "team"),
            unit(INSTITUTE_1, Some(ROOT), "institute"),
            unit(INSTITUTE_1_TEAM, Some(INSTITUTE_1), "team"),
            unit(INSTITUTE_2, Some(ROOT), "institute"),
        ],
        shares,
    )
    .unwrap()
}

fn tree() -> OrgTree {
    tree_with(Vec::new())
}

fn catalogue() -> Catalogue {
    Catalogue::new([
        Permission {
            key: ROLES_MANAGE,
            root_only: false,
        },
        Permission {
            key: ROLES_ASSIGN,
            root_only: false,
        },
        Permission {
            key: UNITS_MANAGE,
            root_only: false,
        },
        Permission {
            key: PEOPLE_VIEW,
            root_only: false,
        },
        Permission {
            key: KINDS_MANAGE,
            root_only: true,
        },
    ])
    .unwrap()
}

fn set(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

fn grant(scope: UnitId, owner: UnitId, keys: &[&str]) -> Grant {
    Grant {
        scope,
        owner,
        permissions: set(keys),
    }
}

fn actor(units: &[UnitId], grants: Vec<Grant>) -> Actor {
    Actor {
        units: units.to_vec(),
        grants,
    }
}

const ALL: [&str; 5] = [ROLES_MANAGE, ROLES_ASSIGN, UNITS_MANAGE, PEOPLE_VIEW, KINDS_MANAGE];

/// Assigning as the application does it: rights first, then the assignee.
impl Actor {
    fn check_assign(
        &self,
        tree: &OrgTree,
        owner: UnitId,
        permissions: &BTreeSet<String>,
        scope: UnitId,
        assignee_units: &[UnitId],
    ) -> Result<(), RoleError> {
        self.check_assignment_rights(tree, owner, permissions, scope)?;
        check_assignee(tree, scope, assignee_units)
    }
}

fn administrator() -> Actor {
    actor(&[ROOT], vec![grant(ROOT, ROOT, &ALL)])
}

/// Head of the department: everything except root-only keys, for the
/// department.
fn department_head() -> Actor {
    actor(
        &[DEPARTMENT],
        vec![grant(
            DEPARTMENT,
            ROOT,
            &[ROLES_MANAGE, ROLES_ASSIGN, UNITS_MANAGE, PEOPLE_VIEW],
        )],
    )
}

/// Head of institute 1, with a role owned by the institute.
fn institute_head() -> Actor {
    actor(
        &[INSTITUTE_1],
        vec![grant(
            INSTITUTE_1,
            INSTITUTE_1,
            &[ROLES_MANAGE, ROLES_ASSIGN, UNITS_MANAGE, PEOPLE_VIEW],
        )],
    )
}

#[test]
fn permission_keys_follow_the_naming_rule() {
    for good in ["a.b", "org.members.manage", "core.roles_x.assign", "x1.y2"] {
        assert!(permission_key_is_valid(good), "{good}");
    }
    let too_long = format!("a.{}", "b".repeat(63));
    for bad in [
        "", "ab", "abc", ".ab", "ab.", "a..b", "Org.x", "org-x.y", "org x.y", "org.ü", &too_long,
    ] {
        assert!(!permission_key_is_valid(bad), "{bad}");
    }
    assert!(permission_key_is_valid(&format!("a.{}", "b".repeat(62))));
}

#[test]
fn role_names_are_trimmed_short_and_printable() {
    assert!(role_name_is_valid("Abteilungsleitung"));
    assert!(role_name_is_valid("x"));
    assert!(role_name_is_valid(&"ä".repeat(100)));
    for bad in ["", " ", " Leitung", "Leitung ", "a\nb", "a\u{7}b", &"a".repeat(101)] {
        assert!(!role_name_is_valid(bad), "{bad:?}");
    }
}

#[test]
fn the_catalogue_refuses_bad_and_duplicate_keys() {
    let bad = Permission {
        key: "nodot",
        root_only: false,
    };
    assert_eq!(
        Catalogue::new([bad]).unwrap_err(),
        RoleError::InvalidPermissionKey("nodot".into())
    );
    let one = Permission {
        key: "a.b",
        root_only: false,
    };
    assert_eq!(
        Catalogue::new([one, one]).unwrap_err(),
        RoleError::DuplicatePermission("a.b".into())
    );
    let catalogue = catalogue();
    assert_eq!(catalogue.iter().count(), 5);
    assert!(catalogue.get(KINDS_MANAGE).unwrap().root_only);
    assert!(catalogue.get("org.unknown").is_none());
}

#[test]
fn a_role_holds_only_declared_keys_and_root_only_keys_only_on_the_root() {
    let tree = tree();
    let catalogue = catalogue();
    assert_eq!(catalogue.check_role(&tree, ROOT, &set(&ALL)), Ok(()));
    assert_eq!(
        catalogue.check_role(&tree, DIVISION, &set(&[KINDS_MANAGE])),
        Err(RoleError::RootOnly(KINDS_MANAGE.into()))
    );
    assert_eq!(
        catalogue.check_role(&tree, ROOT, &set(&["org.invented"])),
        Err(RoleError::UnknownPermission("org.invented".into()))
    );
    assert_eq!(catalogue.check_role(&tree, DIVISION, &set(&[])), Ok(()));
}

#[test]
fn a_permission_holds_for_the_scope_and_everything_below() {
    let tree = tree();
    let head = department_head();
    for target in [DEPARTMENT, TEAM_A, TEAM_B] {
        assert!(head.holds(&tree, UNITS_MANAGE, target), "{target}");
    }
    for target in [ROOT, DIVISION, INSTITUTE_1, INSTITUTE_1_TEAM, INSTITUTE_2, 99] {
        assert!(!head.holds(&tree, UNITS_MANAGE, target), "{target}");
    }
    assert!(!head.holds(&tree, KINDS_MANAGE, DEPARTMENT));
    assert_eq!(
        head.require(&tree, KINDS_MANAGE, DEPARTMENT),
        Err(RoleError::Forbidden(KINDS_MANAGE.into()))
    );
    assert_eq!(head.require(&tree, UNITS_MANAGE, TEAM_A), Ok(()));
}

#[test]
fn a_plain_member_holds_nothing() {
    let tree = tree();
    let member = actor(&[TEAM_A], Vec::new());
    for key in ALL {
        assert!(!member.holds(&tree, key, TEAM_A), "{key}");
    }
}

#[test]
fn roles_never_widen_visibility() {
    let tree = tree();
    // An institute member who somehow got an assignment at the root (for
    // example stored before they left the central part) cannot use it.
    let stray = actor(&[INSTITUTE_2], vec![grant(ROOT, ROOT, &ALL)]);
    for target in [ROOT, DIVISION, TEAM_A, INSTITUTE_1] {
        assert!(!stray.holds(&tree, UNITS_MANAGE, target), "{target}");
    }
    // Inside their own institute the scope is invisible to them, so the
    // assignment does not apply there either.
    assert!(!stray.holds(&tree, UNITS_MANAGE, INSTITUTE_2));
    // A user without any unit sees nothing and holds nothing.
    let nobody = actor(&[], vec![grant(ROOT, ROOT, &ALL)]);
    assert!(!nobody.holds(&tree, UNITS_MANAGE, ROOT));
}

#[test]
fn a_role_takes_effect_only_inside_its_owner() {
    let tree = tree();
    // Stored assignment of an institute role outside the institute.
    let outside = actor(&[ROOT], vec![grant(DIVISION, INSTITUTE_1, &[UNITS_MANAGE])]);
    assert!(!outside.holds(&tree, UNITS_MANAGE, DIVISION));
    assert!(!outside.holds(&tree, UNITS_MANAGE, TEAM_A));
}

#[test]
fn a_released_unit_is_visible_but_not_managed_without_a_grant_there() {
    let tree = tree_with(vec![Share {
        from: INSTITUTE_1,
        to: INSTITUTE_2,
    }]);
    let head_2 = actor(&[INSTITUTE_2], vec![grant(INSTITUTE_2, ROOT, &[UNITS_MANAGE])]);
    assert!(tree.can_see(&head_2.units, INSTITUTE_1));
    assert!(!head_2.holds(&tree, UNITS_MANAGE, INSTITUTE_1));
    assert!(head_2.holds(&tree, UNITS_MANAGE, INSTITUTE_2));
}

#[test]
fn a_release_lets_read_but_never_makes_a_person_eligible_to_manage() {
    let tree = tree_with(vec![Share {
        from: INSTITUTE_1,
        to: INSTITUTE_2,
    }]);
    assert!(tree.can_see(&[INSTITUTE_2], INSTITUTE_1));
    assert!(!reaches(&tree, &[INSTITUTE_2], INSTITUTE_1));
    assert_eq!(
        check_assignee(&tree, INSTITUTE_1, &[INSTITUTE_2]),
        Err(RoleError::AssigneeCannotSee(INSTITUTE_1))
    );
    // A grant stored for the released unit does not apply either.
    let outsider = actor(&[INSTITUTE_2], vec![grant(INSTITUTE_1, ROOT, &[UNITS_MANAGE])]);
    assert!(!outsider.holds(&tree, UNITS_MANAGE, INSTITUTE_1));
}

#[test]
fn members_reach_their_subtree_and_their_domain() {
    let tree = tree();
    assert!(reaches(&tree, &[INSTITUTE_1], INSTITUTE_1_TEAM));
    assert!(reaches(&tree, &[INSTITUTE_1_TEAM], INSTITUTE_1));
    assert!(reaches(&tree, &[TEAM_A], DIVISION));
    assert!(!reaches(&tree, &[TEAM_A], INSTITUTE_1));
    assert!(!reaches(&tree, &[99], TEAM_A));
    assert!(!reaches(&tree, &[ROOT], 99));
}

#[test]
fn the_administrator_is_who_manages_and_assigns_at_the_root() {
    let tree = tree();
    assert!(administrator().administers(&tree));
    assert!(!department_head().administers(&tree));
    let half = actor(&[ROOT], vec![grant(ROOT, ROOT, &[ROLES_MANAGE])]);
    assert!(!half.administers(&tree));
    let other_half = actor(&[ROOT], vec![grant(ROOT, ROOT, &[ROLES_ASSIGN])]);
    assert!(!other_half.administers(&tree));
    let split = actor(
        &[ROOT],
        vec![grant(ROOT, ROOT, &[ROLES_MANAGE]), grant(ROOT, ROOT, &[ROLES_ASSIGN])],
    );
    assert!(split.administers(&tree));
    let empty = OrgTree::new(Vec::new(), Vec::new(), Vec::new()).unwrap();
    assert!(!administrator().administers(&empty));
}

#[test]
fn at_least_one_administrator_stays() {
    let tree = tree();
    let admin = administrator();
    let head = department_head();
    assert_eq!(check_administrator_left(&tree, [&head, &admin]), Ok(()));
    assert_eq!(
        check_administrator_left(&tree, [&head]),
        Err(RoleError::LastAdministrator)
    );
    assert_eq!(
        check_administrator_left(&tree, std::iter::empty()),
        Err(RoleError::LastAdministrator)
    );
}

#[test]
fn defining_a_role_needs_the_manage_right_and_every_key_of_the_role() {
    let tree = tree();
    let catalogue = catalogue();
    let head = department_head();
    assert_eq!(
        head.check_define(&tree, &catalogue, DEPARTMENT, &set(&[PEOPLE_VIEW, UNITS_MANAGE])),
        Ok(())
    );
    assert_eq!(head.check_define(&tree, &catalogue, TEAM_A, &set(&[])), Ok(()));
    // Not above the own scope.
    assert_eq!(
        head.check_define(&tree, &catalogue, DIVISION, &set(&[])),
        Err(RoleError::Forbidden(ROLES_MANAGE.into()))
    );
    // Root-only key on a lower role.
    assert_eq!(
        head.check_define(&tree, &catalogue, DEPARTMENT, &set(&[KINDS_MANAGE])),
        Err(RoleError::RootOnly(KINDS_MANAGE.into()))
    );
    // A key the user does not hold.
    let lesser = actor(&[TEAM_A], vec![grant(TEAM_A, ROOT, &[ROLES_MANAGE])]);
    assert_eq!(
        lesser.check_define(&tree, &catalogue, TEAM_A, &set(&[PEOPLE_VIEW, UNITS_MANAGE])),
        Err(RoleError::Escalation(vec![PEOPLE_VIEW.into(), UNITS_MANAGE.into()]))
    );
    assert_eq!(
        lesser.check_define(&tree, &catalogue, TEAM_A, &set(&["x.unknown"])),
        Err(RoleError::UnknownPermission("x.unknown".into()))
    );
}

#[test]
fn changing_a_role_needs_every_key_before_and_after() {
    let tree = tree();
    let catalogue = catalogue();
    let lesser = actor(
        &[DEPARTMENT],
        vec![grant(DEPARTMENT, ROOT, &[ROLES_MANAGE, PEOPLE_VIEW])],
    );
    // Adding a key they hold.
    assert_eq!(
        lesser.check_change(&tree, &catalogue, DEPARTMENT, &set(&[]), &set(&[PEOPLE_VIEW])),
        Ok(())
    );
    // Adding a key they lack.
    assert_eq!(
        lesser.check_change(&tree, &catalogue, DEPARTMENT, &set(&[]), &set(&[UNITS_MANAGE])),
        Err(RoleError::Escalation(vec![UNITS_MANAGE.into()]))
    );
    // Taking away a key they lack (would weaken a role a higher unit set up).
    assert_eq!(
        lesser.check_change(&tree, &catalogue, DEPARTMENT, &set(&[UNITS_MANAGE]), &set(&[])),
        Err(RoleError::Escalation(vec![UNITS_MANAGE.into()]))
    );
    assert_eq!(
        lesser.check_change(&tree, &catalogue, DIVISION, &set(&[]), &set(&[])),
        Err(RoleError::Forbidden(ROLES_MANAGE.into()))
    );
    assert_eq!(
        administrator().check_change(&tree, &catalogue, DEPARTMENT, &set(&[]), &set(&[KINDS_MANAGE])),
        Err(RoleError::RootOnly(KINDS_MANAGE.into()))
    );
}

#[test]
fn assigning_stays_inside_scope_owner_and_the_own_permissions() {
    let tree = tree();
    let head = department_head();
    let role = set(&[UNITS_MANAGE, PEOPLE_VIEW]);
    assert_eq!(head.check_assign(&tree, ROOT, &role, TEAM_A, &[TEAM_A]), Ok(()));
    assert_eq!(
        head.check_assign(&tree, DEPARTMENT, &role, DEPARTMENT, &[TEAM_A]),
        Ok(())
    );
    // Outside the own scope.
    assert_eq!(
        head.check_assign(&tree, ROOT, &role, DIVISION, &[DIVISION]),
        Err(RoleError::Forbidden(ROLES_ASSIGN.into()))
    );
    // A role of a team cannot be used for the whole department.
    assert_eq!(
        head.check_assign(&tree, TEAM_A, &role, DEPARTMENT, &[DEPARTMENT]),
        Err(RoleError::OutsideOwner {
            owner: TEAM_A,
            scope: DEPARTMENT
        })
    );
    // More than the assigner holds: the administrator role.
    assert_eq!(
        head.check_assign(&tree, ROOT, &set(&ALL), TEAM_A, &[TEAM_A]),
        Err(RoleError::Escalation(vec![KINDS_MANAGE.into()]))
    );
    // Someone from an institute cannot see the team.
    assert_eq!(
        head.check_assign(&tree, ROOT, &role, TEAM_A, &[INSTITUTE_1]),
        Err(RoleError::AssigneeCannotSee(TEAM_A))
    );
    // Someone without any unit.
    assert_eq!(
        head.check_assign(&tree, ROOT, &role, TEAM_A, &[]),
        Err(RoleError::AssigneeCannotSee(TEAM_A))
    );
}

#[test]
fn an_institute_cannot_reach_the_centre_or_another_institute() {
    let tree = tree();
    let head = institute_head();
    let role = set(&[PEOPLE_VIEW]);
    assert_eq!(
        head.check_assign(&tree, INSTITUTE_1, &role, INSTITUTE_1_TEAM, &[INSTITUTE_1_TEAM]),
        Ok(())
    );
    for scope in [ROOT, DIVISION, TEAM_A, INSTITUTE_2] {
        assert_eq!(
            head.check_assign(&tree, ROOT, &role, scope, &[scope]),
            Err(RoleError::Forbidden(ROLES_ASSIGN.into())),
            "{scope}"
        );
        assert!(!head.holds(&tree, PEOPLE_VIEW, scope), "{scope}");
    }
    // A role of the institute is unusable in the other institute, even for
    // the administrator.
    assert_eq!(
        administrator().check_assign(&tree, INSTITUTE_1, &role, INSTITUTE_2, &[INSTITUTE_2]),
        Err(RoleError::OutsideOwner {
            owner: INSTITUTE_1,
            scope: INSTITUTE_2
        })
    );
    // The centre manages the institutes (central editing, ORG-01).
    assert_eq!(
        administrator().check_assign(&tree, INSTITUTE_1, &role, INSTITUTE_1_TEAM, &[INSTITUTE_1]),
        Ok(())
    );
}

#[test]
fn revoking_needs_the_same_rights_as_assigning() {
    let tree = tree();
    let head = department_head();
    assert_eq!(
        head.check_assignment_rights(&tree, ROOT, &set(&[PEOPLE_VIEW]), TEAM_B),
        Ok(())
    );
    // The department cannot strip the administrator role a higher unit gave
    // someone in a team.
    assert_eq!(
        head.check_assignment_rights(&tree, ROOT, &set(&ALL), TEAM_B),
        Err(RoleError::Escalation(vec![KINDS_MANAGE.into()]))
    );
    assert_eq!(
        head.check_assignment_rights(&tree, ROOT, &set(&[]), DIVISION),
        Err(RoleError::Forbidden(ROLES_ASSIGN.into()))
    );
}

#[test]
fn errors_read_well() {
    assert_eq!(
        RoleError::Escalation(vec!["a.b".into(), "c.d".into()]).to_string(),
        "you cannot hand out permissions you do not hold here: a.b, c.d"
    );
    assert_eq!(
        RoleError::Forbidden("a.b".into()).to_string(),
        "missing permission `a.b`"
    );
    assert_eq!(
        RoleError::OutsideOwner { owner: 1, scope: 2 }.to_string(),
        "role of unit 1 cannot be assigned for unit 2 outside its subtree"
    );
    assert!(RoleError::LastAdministrator.to_string().contains("no administrator"));
    assert!(RoleError::AssigneeCannotSee(4).to_string().contains("unit 4"));
    assert!(RoleError::RootOnly("a.b".into()).to_string().contains("root"));
    assert!(RoleError::UnknownPermission("a.b".into()).to_string().contains("a.b"));
    assert!(
        RoleError::DuplicatePermission("a.b".into())
            .to_string()
            .contains("twice")
    );
    assert!(RoleError::InvalidPermissionKey("x".into()).to_string().contains("`x`"));
}

// RCH-02: who sees the persons of a unit (#163) -------------------------------

#[test]
fn members_see_the_persons_of_their_own_unit_only() {
    let tree = tree();
    let worker = actor(&[TEAM_A], Vec::new());
    assert!(worker.sees_persons_of(&tree, TEAM_A));
    assert!(!worker.sees_persons_of(&tree, TEAM_B));
    assert!(!worker.sees_persons_of(&tree, DEPARTMENT));
    let department = actor(&[DEPARTMENT], Vec::new());
    assert!(
        !department.sees_persons_of(&tree, TEAM_A),
        "membership above is not enough"
    );
}

#[test]
fn the_level_above_sees_persons_only_with_the_key() {
    let tree = tree();
    let plain = actor(&[DIVISION], vec![grant(DIVISION, ROOT, &[ROLES_MANAGE, ROLES_ASSIGN])]);
    assert!(!plain.sees_persons_of(&tree, TEAM_A));
    let viewer = actor(&[DIVISION], vec![grant(DIVISION, ROOT, &[PEOPLE_VIEW])]);
    assert!(viewer.sees_persons_of(&tree, TEAM_A));
    assert!(
        !viewer.sees_persons_of(&tree, INSTITUTE_1),
        "the key holds only in its scope"
    );
}

#[test]
fn a_release_shows_persons_to_the_receiving_unit_and_below_only() {
    let tree = tree_with(vec![Share {
        from: INSTITUTE_1,
        to: INSTITUTE_2,
    }]);
    let receiver = actor(&[INSTITUTE_2], Vec::new());
    assert!(receiver.sees_persons_of(&tree, INSTITUTE_1));
    assert!(
        receiver.sees_persons_of(&tree, INSTITUTE_1_TEAM),
        "a release covers the units below"
    );
    let giver = actor(&[INSTITUTE_1], Vec::new());
    assert!(!giver.sees_persons_of(&tree, INSTITUTE_2), "a release has a direction");
    let below_giver = actor(&[INSTITUTE_1_TEAM], Vec::new());
    assert!(!below_giver.sees_persons_of(&tree, INSTITUTE_2));
    let to_team = tree_with(vec![Share {
        from: TEAM_A,
        to: INSTITUTE_1,
    }]);
    let institute_team = actor(&[INSTITUTE_1_TEAM], Vec::new());
    assert!(
        institute_team.sees_persons_of(&to_team, TEAM_A),
        "members below the receiver read too"
    );
    assert!(!institute_team.sees_persons_of(&to_team, TEAM_B));
    let team_b = actor(&[TEAM_B], Vec::new());
    assert!(!team_b.sees_persons_of(&to_team, TEAM_A), "only the receiver reads");
    assert!(
        !institute_team.sees_persons_of(&to_team, DEPARTMENT),
        "the unit above the released one stays hidden"
    );
}

#[test]
fn a_person_is_visible_through_any_of_their_units() {
    let tree = tree();
    let worker = actor(&[TEAM_A], Vec::new());
    assert!(worker.sees_person(&tree, &[TEAM_B, TEAM_A]));
    assert!(!worker.sees_person(&tree, &[TEAM_B]));
}

#[test]
fn a_person_without_a_unit_is_visible_only_with_the_key_at_the_root() {
    let tree = tree();
    let admin = actor(&[ROOT], vec![grant(ROOT, ROOT, &[PEOPLE_VIEW])]);
    assert!(admin.sees_person(&tree, &[]));
    let division = actor(&[DIVISION], vec![grant(DIVISION, ROOT, &[PEOPLE_VIEW])]);
    assert!(!division.sees_person(&tree, &[]));
    assert!(!actor(&[ROOT], Vec::new()).sees_person(&tree, &[]));
    let empty = OrgTree::new(Vec::new(), Vec::new(), Vec::new()).unwrap();
    assert!(!admin.sees_person(&empty, &[]), "no root, nobody");
}

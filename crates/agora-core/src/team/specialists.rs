//! ADR-0185. Definitions and assignments belong to the same writer and version
//! as the base team. A slot never falls back to another agent of the base role.
use super::{AgentIdentity, Role, RunId, TeamApplied, TeamError, TeamState};
use crate::text::is_hidden;
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::UnicodeNormalization;

pub const MAX_DEFINITIONS: usize = 32;
pub const ICONS: &[&str] = &[
    "code", "check", "board", "chat", "stack", "palette", "search", "branch", "pencil", "gauge",
    "flow", "files",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Revision {
    /// Team version at creation. Never recycled, including after deletion.
    pub id: u64,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    pub name: String,
    pub icon: String,
    pub base: Role,
    pub instructions: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub role: Revision,
    pub run: RunId,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Catalogue {
    definitions: BTreeMap<u64, (u64, Definition)>,
    pub(super) assignments: BTreeMap<AgentIdentity, Assignment>,
    /// ADR-0188 (fork): the owner's own instructions for a built-in role in this project, beside Agora's.
    role_texts: BTreeMap<Role, String>,
}

/// ADR-0188: the longest project text for one built-in role.
pub const MAX_ROLE_TEXT_BYTES: usize = 8192;

/// ADR-0188: a role's project text is plain text: not empty, at most [`MAX_ROLE_TEXT_BYTES`], no control character but a line
/// break or tab, no hidden character.
pub fn role_text_ok(text: &str) -> bool {
    !text.trim().is_empty()
        && text.len() <= MAX_ROLE_TEXT_BYTES
        && !text
            .chars()
            .any(|c| (c.is_control() && !matches!(c, '\n' | '\t')) || is_hidden(c))
}

pub enum Change {
    Create(Definition),
    Edit(Revision, Definition),
    Delete(Revision),
    Assign(AgentIdentity, Assignment),
    Clear(AgentIdentity, Assignment),
    /// ADR-0188: set (`Some`) or clear (`None`) the project's own text for a built-in role.
    RoleText(Role, Option<String>),
}

fn folded(name: &str) -> String {
    name.nfkc()
        .map(|c| if matches!(c, 'İ' | 'ı') { 'i' } else { c })
        .flat_map(char::to_lowercase)
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
        .collect()
}

impl Catalogue {
    fn validate(&self, id: u64, definition: &Definition) -> Result<(), TeamError> {
        let name = &definition.name;
        if name.chars().take(49).count() > 48 || definition.instructions.len() > 8192 {
            return Err(TeamError::InvalidChange);
        }
        let key = folded(name);
        let text = &definition.instructions;
        if definition.base == Role::Leader
            || !ICONS.contains(&definition.icon.as_str())
            || name.trim() != name
            || key.is_empty()
            || name.chars().any(|c| c.is_control() || is_hidden(c))
            || text.trim().is_empty()
            || text
                .chars()
                .any(|c| (c.is_control() && !matches!(c, '\n' | '\t')) || is_hidden(c))
            || include_str!("specialist-reserved.txt")
                .lines()
                .any(|alias| alias == key)
            || Role::ALL.iter().any(|r| folded(r.as_str()) == key)
            || self
                .definitions
                .iter()
                .any(|(other, (_, d))| *other != id && folded(&d.name) == key)
            || (self.definitions.len() >= MAX_DEFINITIONS && !self.definitions.contains_key(&id))
        {
            return Err(TeamError::InvalidChange);
        }
        Ok(())
    }
}

impl TeamState {
    pub fn definitions(&self) -> impl Iterator<Item = (Revision, &Definition)> {
        self.specialists
            .definitions
            .iter()
            .map(|(&id, (revision, d))| {
                (
                    Revision {
                        id,
                        revision: *revision,
                    },
                    d,
                )
            })
    }

    pub fn assignments(&self) -> impl Iterator<Item = (&AgentIdentity, &Assignment)> {
        self.specialists.assignments.iter()
    }

    /// ADR-0188: the project's own text for `role`, when the owner wrote one.
    pub fn role_text(&self, role: Role) -> Option<&str> {
        self.specialists.role_texts.get(&role).map(String::as_str)
    }

    /// ADR-0188: every role the owner wrote a project text for, with it.
    pub fn role_texts(&self) -> impl Iterator<Item = (Role, &str)> {
        self.specialists
            .role_texts
            .iter()
            .map(|(r, t)| (*r, t.as_str()))
    }

    /// Whether the team keeps anything beyond its members: specialist definitions or role texts (what a writer stores with it).
    pub fn has_catalogue(&self) -> bool {
        !self.specialists.definitions.is_empty() || !self.specialists.role_texts.is_empty()
    }

    /// ADR-0188: restore the role texts of a stored team; a text that does not pass [`role_text_ok`] makes it inconsistent.
    pub fn with_role_texts(
        mut self,
        texts: impl IntoIterator<Item = (Role, String)>,
    ) -> Result<Self, TeamError> {
        for (role, text) in texts {
            if !role_text_ok(&text) || self.specialists.role_texts.insert(role, text).is_some() {
                return Err(TeamError::Inconsistent);
            }
        }
        Ok(self)
    }

    pub fn definition(&self, role: Revision) -> Option<&Definition> {
        self.specialists
            .definitions
            .get(&role.id)
            .filter(|(rev, _)| *rev == role.revision)
            .map(|(_, d)| d)
    }

    /// The caller still checks run liveness, project, permissions and reviewer independence.
    pub fn holds_specialist(&self, identity: &AgentIdentity, assignment: &Assignment) -> bool {
        self.specialists.assignments.get(identity) == Some(assignment)
            && self.matches_specialist(identity, assignment)
    }

    fn matches_specialist(&self, identity: &AgentIdentity, assignment: &Assignment) -> bool {
        self.definition(assignment.role).is_some_and(|d| {
            self.member(identity)
                .is_some_and(|m| m.role == d.base && m.binding == Some(assignment.run))
        })
    }

    /// Restore a complete, validated snapshot. Reject duplicate or dangling records.
    pub fn with_specialists(
        mut self,
        definitions: impl IntoIterator<Item = (Revision, Definition)>,
        assignments: impl IntoIterator<Item = (AgentIdentity, Assignment)>,
    ) -> Result<Self, TeamError> {
        if !self.specialists.definitions.is_empty() {
            return Err(TeamError::Inconsistent);
        }
        let mut versions = BTreeSet::new();
        for (r, d) in definitions {
            if r.id == 0
                || r.id > r.revision
                || r.revision > self.version
                || !versions.insert(r.id)
                || (r.revision != r.id && !versions.insert(r.revision))
            {
                return Err(TeamError::Inconsistent);
            }
            self.specialists.validate(r.id, &d)?;
            self.specialists.definitions.insert(r.id, (r.revision, d));
        }
        for (id, a) in assignments {
            if a.role.revision >= self.version
                || !self.matches_specialist(&id, &a)
                || self.specialists.assignments.insert(id, a).is_some()
            {
                return Err(TeamError::Inconsistent);
            }
        }
        Ok(self)
    }

    pub fn apply_specialist(
        &mut self,
        expected: u64,
        change: Change,
    ) -> Result<TeamApplied, TeamError> {
        if expected != self.version {
            return Err(TeamError::StaleVersion {
                current: self.version,
            });
        }
        let next = expected.checked_add(1).ok_or(TeamError::VersionExhausted)?;
        let mut changed = Vec::new();
        match change {
            Change::Create(d) => {
                self.specialists.validate(next, &d)?;
                self.specialists.definitions.insert(next, (next, d));
            }
            Change::Edit(r, _) | Change::Delete(r) => {
                let current = self.definition(r).ok_or(TeamError::InvalidChange)?;
                if let Change::Edit(_, d) = change {
                    if current == &d {
                        return Err(TeamError::Unchanged);
                    }
                    self.specialists.validate(r.id, &d)?;
                    self.specialists.definitions.insert(r.id, (next, d));
                } else {
                    self.specialists.definitions.remove(&r.id);
                }
                self.specialists.assignments.retain(|id, a| {
                    if a.role == r {
                        changed.push(id.clone());
                        return false;
                    }
                    true
                });
            }
            Change::Assign(id, a) => {
                if !self.matches_specialist(&id, &a) {
                    return Err(TeamError::InvalidChange);
                }
                if self.specialists.assignments.get(&id) == Some(&a) {
                    return Err(TeamError::Unchanged);
                }
                self.specialists.assignments.insert(id.clone(), a);
                changed.push(id);
            }
            Change::Clear(id, a) => {
                if !self.holds_specialist(&id, &a) {
                    return Err(TeamError::InvalidChange);
                }
                self.specialists.assignments.remove(&id);
                changed.push(id);
            }
            Change::RoleText(role, text) => {
                if text.as_deref().is_some_and(|t| !role_text_ok(t)) {
                    return Err(TeamError::InvalidChange);
                }
                if self.specialists.role_texts.get(&role) == text.as_ref() {
                    return Err(TeamError::Unchanged);
                }
                match text {
                    Some(t) => self.specialists.role_texts.insert(role, t),
                    None => self.specialists.role_texts.remove(&role),
                };
                // Every member that holds the role reads its instructions again.
                changed.extend(
                    self.members()
                        .filter(|(_, m)| m.role == role)
                        .map(|(id, _)| id.clone()),
                );
            }
        }
        self.version = next;
        Ok(TeamApplied {
            version: next,
            changed,
            grant_ended: None,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{AgentId, NodeId, TeamChange};

    fn holder(n: u8) -> AgentIdentity {
        AgentIdentity {
            node: NodeId::new("n"),
            agent: AgentId::new(n.to_string()),
            first_run: RunId::new([n; 16]),
        }
    }

    fn design() -> Definition {
        Definition {
            name: "Brand designer".into(),
            icon: "palette".into(),
            base: Role::Developer,
            instructions: "Check both themes.".into(),
        }
    }

    fn ready() -> (TeamState, Assignment) {
        let mut team = TeamState::new();
        for n in [1, 2] {
            let id = holder(n);
            team.apply(
                team.version(),
                &TeamChange::SetRole {
                    run: Some(id.first_run),
                    identity: id,
                    role: Some(Role::Developer),
                },
            )
            .unwrap();
        }
        team.apply_specialist(2, Change::Create(design())).unwrap();
        let assignment = Assignment {
            role: Revision { id: 3, revision: 3 },
            run: holder(1).first_run,
        };
        team.apply_specialist(3, Change::Assign(holder(1), assignment.clone()))
            .unwrap();
        (team, assignment)
    }

    /// ADR-0188: the owner's text for a built-in role, the leader's too; its holders are the members told; bad text is refused.
    #[test]
    fn a_role_text_is_set_cleared_and_tells_its_holders() {
        let (mut team, _) = ready();
        let v = team.version();
        let told = team
            .apply_specialist(
                v,
                Change::RoleText(Role::Developer, Some("Run the tests.".into())),
            )
            .unwrap()
            .changed;
        assert_eq!(told, vec![holder(1), holder(2)]);
        assert_eq!(team.role_text(Role::Developer), Some("Run the tests."));
        assert!(team.has_catalogue());
        let v = team.version();
        assert!(team
            .apply_specialist(v, Change::RoleText(Role::Leader, Some("Plan.".into())))
            .unwrap()
            .changed
            .is_empty());
        for bad in ["", "  ", "a\u{202e}b", &"x".repeat(MAX_ROLE_TEXT_BYTES + 1)] {
            let v = team.version();
            assert!(team
                .apply_specialist(v, Change::RoleText(Role::Reviewer, Some(bad.into())))
                .is_err());
        }
        let v = team.version();
        assert!(matches!(
            team.apply_specialist(v, Change::RoleText(Role::Reviewer, None)),
            Err(TeamError::Unchanged)
        ));
        team.apply_specialist(v, Change::RoleText(Role::Developer, None))
            .unwrap();
        assert_eq!(team.role_text(Role::Developer), None);
        let restored = TeamState::new()
            .with_role_texts([(Role::Leader, "Plan.".to_string())])
            .unwrap();
        assert_eq!(restored.role_text(Role::Leader), Some("Plan."));
        assert!(TeamState::new()
            .with_role_texts([(Role::Leader, String::new())])
            .is_err());
    }

    #[test]
    fn only_the_pinned_specialist_and_run_match_after_restore() {
        let (team, a) = ready();
        let restored = TeamState::restore(
            team.version(),
            team.members().map(|(i, m)| (i.clone(), m.clone())),
        )
        .unwrap()
        .with_specialists(
            team.definitions().map(|(r, d)| (r, d.clone())),
            team.assignments().map(|(i, a)| (i.clone(), a.clone())),
        )
        .unwrap();
        assert_eq!(team, restored);
        assert!(restored.holds_specialist(&holder(1), &a));
        assert!(!restored.holds_specialist(
            &holder(2),
            &Assignment {
                role: a.role,
                run: holder(2).first_run
            }
        ));
        assert!(!restored.holds_specialist(
            &holder(1),
            &Assignment {
                role: a.role,
                run: holder(2).first_run
            }
        ));
    }

    #[test]
    fn an_edit_or_run_end_invalidates_the_slot_and_a_legacy_change_cannot_clear_it() {
        let (mut team, a) = ready();
        let original = team.clone();
        assert!(team
            .apply(
                4,
                &TeamChange::SetRole {
                    identity: holder(1),
                    role: Some(Role::Leader),
                    run: Some(a.run)
                }
            )
            .is_err());
        assert_eq!(team, original);
        team.apply(
            4,
            &TeamChange::RunEnded {
                identity: holder(1),
                run: a.run,
            },
        )
        .unwrap();
        assert!(!team.holds_specialist(&holder(1), &a));
        let mut team = original;
        let mut d = design();
        d.name = "UX".into();
        assert_eq!(
            team.apply_specialist(4, Change::Edit(a.role, d))
                .unwrap()
                .changed,
            vec![holder(1)]
        );
        assert!(!team.holds_specialist(&holder(1), &a));
        assert!(team.apply_specialist(5, Change::Delete(a.role)).is_err());
        team.apply_specialist(5, Change::Delete(Revision { id: 3, revision: 5 }))
            .unwrap();
        team.apply_specialist(6, Change::Create(design())).unwrap();
        assert_eq!(team.definitions().next().unwrap().0.id, 7);
    }

    #[test]
    fn rejects_duplicate_reserved_hidden_invalid_and_stale_changes_atomically() {
        let (mut team, a) = ready();
        let before = team.clone();
        for name in [
            "LİDER",
            "Geliştirici",
            "İNCELEYEN",
            "İletişim",
            "Pano sorumlusu",
            "deSIGNer",
            "Board keeper",
            "Ｌｅａｄｅｒ",
            "a\u{202e}b",
            "",
        ] {
            assert!(team
                .apply_specialist(
                    4,
                    Change::Create(Definition {
                        name: name.into(),
                        ..design()
                    })
                )
                .is_err());
        }
        for d in [
            Definition {
                base: Role::Leader,
                ..design()
            },
            Definition {
                icon: "foo".into(),
                ..design()
            },
            Definition {
                instructions: "x".repeat(8193),
                ..design()
            },
        ] {
            assert!(team.apply_specialist(4, Change::Edit(a.role, d)).is_err());
        }
        assert!(team
            .apply_specialist(3, Change::Clear(holder(1), a))
            .is_err());
        assert_eq!(team, before);
    }
}

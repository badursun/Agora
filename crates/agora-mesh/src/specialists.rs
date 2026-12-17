//! ADR-0185. Common conversions for both team writers. Authorization, liveness
//! and the transaction belong to the caller, as for the base roles.
use crate::flow_drive::{identity_of, role_of};
use agora_core::team::specialists::{Assignment, Change, Definition, Revision, MAX_DEFINITIONS};
use agora_core::team::{AgentIdentity, Role, TeamError, TeamState};
use agora_core::RunId;
use agora_protocol::v1::{self, specialist_request::Action, TeamRole};

pub const MAX_BYTES: usize = 1024 * 1024;

fn wire_revision(r: Revision) -> v1::SpecialistRevision {
    v1::SpecialistRevision {
        id: r.id,
        revision: r.revision,
    }
}

fn revision(r: v1::SpecialistRevision) -> Revision {
    Revision {
        id: r.id,
        revision: r.revision,
    }
}

pub fn catalogue(project: &str, team: &TeamState) -> v1::SpecialistCatalogue {
    v1::SpecialistCatalogue {
        project_id: project.into(),
        team_version: team.version(),
        definitions: team
            .definitions()
            .map(|(r, d)| v1::SpecialistDefinition {
                role: Some(wire_revision(r)),
                name: d.name.clone(),
                icon: d.icon.clone(),
                instructions: d.instructions.clone(),
                base: wire_role(d.base) as i32,
            })
            .collect(),
        assignments: team
            .assignments()
            .map(|(id, a)| v1::SpecialistAssignment {
                agent: Some(v1::TeamAgentIdentity {
                    node_id: id.node.as_str().into(),
                    agent_id: id.agent.as_str().into(),
                    first_run_id: id.first_run.as_bytes().to_vec(),
                }),
                role: Some(wire_revision(a.role)),
                run_id: a.run.as_bytes().to_vec(),
            })
            .collect(),
        role_texts: team
            .role_texts()
            .map(|(role, text)| v1::RoleText {
                role: wire_role(role) as i32,
                text: text.to_owned(),
            })
            .collect(),
    }
}

fn wire_role(role: Role) -> TeamRole {
    match role {
        Role::Leader => TeamRole::Leader,
        Role::Developer => TeamRole::Developer,
        Role::Reviewer => TeamRole::Reviewer,
        Role::Communications => TeamRole::Communications,
        Role::BoardKeeper => TeamRole::BoardKeeper,
        Role::Designer => TeamRole::Designer,
    }
}

fn definition(d: v1::SpecialistDefinition) -> Option<Definition> {
    Some(Definition {
        name: d.name,
        icon: d.icon,
        instructions: d.instructions,
        base: role_of(d.base)?,
    })
}

fn assignment(a: v1::SpecialistAssignment) -> Option<(AgentIdentity, Assignment)> {
    Some((
        identity_of(a.agent.as_ref()?)?,
        Assignment {
            role: revision(a.role?),
            run: RunId::new(a.run_id.try_into().ok()?),
        },
    ))
}

/// Read only what this writer could have stored. A missing field in a
/// nonempty catalogue cannot silently turn a specialist into a base member.
pub fn restore(project: &str, team: TeamState, c: v1::SpecialistCatalogue) -> Option<TeamState> {
    if project != c.project_id
        || team.version() != c.team_version
        || (c.definitions.is_empty() && c.role_texts.is_empty())
        || c.definitions.len() > MAX_DEFINITIONS
        || c.role_texts.len() > Role::ALL.len()
        || c.assignments.len() > team.members().count()
    {
        return None;
    }
    let definitions = c
        .definitions
        .into_iter()
        .map(|mut d| Some((revision(d.role.take()?), definition(d)?)))
        .collect::<Option<Vec<_>>>()?;
    let assignments = c
        .assignments
        .into_iter()
        .map(assignment)
        .collect::<Option<Vec<_>>>()?;
    let texts = c
        .role_texts
        .into_iter()
        .map(|t| Some((role_of(t.role)?, t.text)))
        .collect::<Option<Vec<_>>>()?;
    team.with_specialists(definitions, assignments)
        .ok()?
        .with_role_texts(texts)
        .ok()
}

/// Convert a write action only. Reads never go through a mutation transaction.
pub fn change(action: Action) -> Result<Change, TeamError> {
    let invalid = TeamError::InvalidChange;
    Ok(match action {
        Action::Create(d) if d.role.is_none() => Change::Create(definition(d).ok_or(invalid)?),
        Action::Edit(mut d) => Change::Edit(
            revision(d.role.take().ok_or(TeamError::InvalidChange)?),
            definition(d).ok_or(invalid)?,
        ),
        Action::Remove(r) => Change::Delete(revision(r)),
        Action::Assign(a) => {
            let (id, a) = assignment(a).ok_or(invalid)?;
            Change::Assign(id, a)
        }
        Action::Clear(a) => {
            let (id, a) = assignment(a).ok_or(invalid)?;
            Change::Clear(id, a)
        }
        Action::RoleTextSet(t) => Change::RoleText(role_of(t.role).ok_or(invalid)?, Some(t.text)),
        Action::RoleTextClear(r) => Change::RoleText(role_of(r).ok_or(invalid)?, None),
        _ => return Err(invalid),
    })
}

/// Check already verified pins against the committed team before each step.
/// Use the flow's own version: unrelated team edits may advance the team,
/// and a replacement can have the same TOML hash. The caller still checks
/// expiry, reachability, policy and reviewer independence.
pub fn pins_match(team: &TeamState, enable: &v1::SpecialistFlowEnable) -> bool {
    let Some(s) = &enable.statement else {
        return false;
    };
    let Some(kept) = team.flow() else {
        return false;
    };
    enable.expected_team_version.checked_add(1) == Some(s.team_version)
        && s.team_version == kept.version
        && s.flow_sha256 == kept.sha256
        && s.expires_at_ms == kept.expires_at_ms
        && !enable.pins.is_empty()
        && kept.statement == agora_protocol::flow::specialist_record(enable)
        && enable.pins.iter().all(|pin| {
            let Some(v1::flow_role_binding::To::Agent(wire)) = s
                .bindings
                .iter()
                .find(|b| b.slot == pin.slot)
                .and_then(|b| b.to.as_ref())
            else {
                return false;
            };
            let (Some(id), Some(r), Ok(run)) = (
                identity_of(wire),
                pin.role.as_ref(),
                pin.run_id.as_slice().try_into(),
            ) else {
                return false;
            };
            team.holds_specialist(
                &id,
                &Assignment {
                    role: revision(*r),
                    run: RunId::new(run),
                },
            )
        })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use agora_core::team::{KeptFlow, TeamChange, TeamMember};
    /// ADR-0188: a team with only role texts is stored and restored as the writer wrote it; the action pair sets and clears.
    #[test]
    fn role_texts_round_trip_through_the_catalogue() {
        let mut team = TeamState::new();
        let set = Action::RoleTextSet(v1::RoleText {
            role: TeamRole::Leader as i32,
            text: "Keep the board true.".into(),
        });
        team.apply_specialist(0, change(set).unwrap()).unwrap();
        let wire = catalogue("p", &team);
        assert_eq!(wire.role_texts.len(), 1);
        let back = restore("p", TeamState::restore(1, []).unwrap(), wire).unwrap();
        assert_eq!(back.role_text(Role::Leader), Some("Keep the board true."));
        assert!(change(Action::RoleTextClear(TeamRole::Unspecified as i32)).is_err());
        team.apply_specialist(
            1,
            change(Action::RoleTextClear(TeamRole::Leader as i32)).unwrap(),
        )
        .unwrap();
        assert!(!team.has_catalogue());
    }

    #[test]
    fn only_the_bound_agent_and_revision_satisfy_the_pin() {
        let id = AgentIdentity {
            agent: agora_core::AgentId::new("agent"),
            node: agora_core::NodeId::new("node"),
            first_run: RunId::new([1; 16]),
        };
        let bare = |version| {
            TeamState::restore(
                version,
                [(
                    id.clone(),
                    TeamMember {
                        role: Role::Developer,
                        binding: Some(RunId::new([2; 16])),
                    },
                )],
            )
            .unwrap()
        };
        let mut team = bare(1);
        let d = v1::SpecialistDefinition {
            name: "UX".into(),
            icon: "palette".into(),
            instructions: "Check focus".into(),
            base: TeamRole::Developer as i32,
            role: None,
        };
        team.apply_specialist(1, change(Action::Create(d)).unwrap())
            .unwrap();
        let role = Revision { id: 2, revision: 2 };
        team.apply_specialist(
            2,
            Change::Assign(
                id.clone(),
                Assignment {
                    role,
                    run: RunId::new([2; 16]),
                },
            ),
        )
        .unwrap();
        let wire = catalogue("p", &team);
        assert!(restore("other", bare(3), wire.clone()).is_none());
        assert!(restore("p", bare(4), wire.clone()).is_none());
        assert_eq!(restore("p", bare(3), wire.clone()).unwrap(), team);
        let mut enable = v1::SpecialistFlowEnable {
            statement: Some(v1::FlowStatement {
                team_version: 4,
                signature: vec![7; 64],
                flow_sha256: vec![7; 32],
                expires_at_ms: 1000,
                bindings: vec![v1::FlowRoleBinding {
                    slot: "design".into(),
                    to: Some(v1::flow_role_binding::To::Agent(
                        wire.assignments[0].agent.clone().unwrap(),
                    )),
                }],
                ..Default::default()
            }),
            pins: vec![v1::SpecialistFlowBinding {
                slot: "design".into(),
                role: Some(wire_revision(role)),
                run_id: vec![2; 16],
            }],
            expected_team_version: 3,
        };
        assert!(!pins_match(&team, &enable));
        let install = |team: &mut TeamState, version, signed: &v1::SpecialistFlowEnable| {
            let flow = KeptFlow {
                version,
                sha256: [7; 32],
                expires_at_ms: 1000,
                statement: agora_protocol::flow::specialist_record(signed),
            };
            team.apply(team.version(), &TeamChange::FlowSet { flow })
                .unwrap();
        };
        install(&mut team, 4, &enable);
        assert!(pins_match(&team, &enable));
        let mut competing = enable.clone();
        let other_statement = competing.statement.as_mut().unwrap();
        other_statement.bindings.push(v1::FlowRoleBinding {
            slot: "review".into(),
            to: Some(v1::flow_role_binding::To::Role(TeamRole::Reviewer as i32)),
        });
        other_statement.signature = vec![8; 64];
        assert!(
            !pins_match(&team, &competing),
            "runtime accepted a competing binding"
        );
        // A later team's signed enable must not run on an older snapshot,
        // even if the same specialist is present at the same revision.
        let mut future = enable.clone();
        future.expected_team_version = 4;
        future.statement.as_mut().unwrap().team_version = 5;
        assert!(
            !pins_match(&team, &future),
            "runtime accepted a pin ahead of the team snapshot"
        );
        let mut replaced = team.clone();
        install(&mut replaced, 5, &future);
        assert!(!pins_match(&replaced, &enable));
        assert!(pins_match(&replaced, &future));
        let mut wrong_hash = enable.clone();
        wrong_hash.statement.as_mut().unwrap().flow_sha256[0] ^= 1;
        assert!(!pins_match(&team, &wrong_hash));
        let mut wrong_expiry = enable.clone();
        wrong_expiry.statement.as_mut().unwrap().expires_at_ms += 1;
        assert!(!pins_match(&team, &wrong_expiry));
        let mut wrong_version = enable.clone();
        wrong_version.expected_team_version = u64::MAX;
        assert!(!pins_match(&team, &wrong_version));
        enable.pins[0].run_id[0] = 3;
        assert!(!pins_match(&team, &enable));
        enable.pins[0].run_id[0] = 2;
        let mut other = team.definition(role).unwrap().clone();
        other.name = "Accessibility".into();
        team.apply_specialist(4, Change::Create(other.clone()))
            .unwrap();
        assert!(pins_match(&team, &enable));
        let mut edited = team.clone();
        other.name = "Updated UX".into();
        edited
            .apply_specialist(5, Change::Edit(role, other))
            .unwrap();
        edited
            .apply_specialist(
                6,
                Change::Assign(
                    id,
                    Assignment {
                        role: Revision { id: 2, revision: 6 },
                        run: RunId::new([2; 16]),
                    },
                ),
            )
            .unwrap();
        assert!(!pins_match(&edited, &enable));
        team.apply_specialist(5, Change::Delete(role)).unwrap();
        assert!(!pins_match(&team, &enable));
    }
}

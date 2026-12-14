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
                base: match d.base {
                    Role::Leader => TeamRole::Leader,
                    Role::Developer => TeamRole::Developer,
                    Role::Reviewer => TeamRole::Reviewer,
                    Role::Communications => TeamRole::Communications,
                    Role::BoardKeeper => TeamRole::BoardKeeper,
                } as i32,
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
        || c.definitions.is_empty()
        || c.definitions.len() > MAX_DEFINITIONS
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
    team.with_specialists(definitions, assignments).ok()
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
        _ => return Err(invalid),
    })
}

/// Check already verified pins against the committed team before each step.
/// The caller still checks reachability, policy and reviewer independence.
pub fn pins_match(team: &TeamState, enable: &v1::SpecialistFlowEnable) -> bool {
    let Some(s) = &enable.statement else {
        return false;
    };
    !enable.pins.is_empty()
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
    use agora_core::team::TeamMember;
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
        assert!(pins_match(&team, &enable));
        enable.pins[0].run_id[0] = 3;
        assert!(!pins_match(&team, &enable));
        enable.pins[0].run_id[0] = 2;
        team.apply_specialist(3, Change::Delete(role)).unwrap();
        assert!(!pins_match(&team, &enable));
    }
}

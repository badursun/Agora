//! Optional reminder for a run's own board calls. No board round trip or checkout access on Stop.
use super::*;
use std::sync::OnceLock;

const WINDOW: Duration = Duration::from_secs(5 * 60);

#[derive(Default)]
pub(crate) struct Progress {
    // Set once before serving connections. No lock or allocation for an unselected agent.
    selected: OnceLock<HashMap<String, Mutex<Run>>>,
}

#[derive(Default)]
struct Run {
    id: Option<[u8; 16]>,
    tasks: HashMap<String, Option<Instant>>,
    last_block: Option<Instant>,
    pass_next: bool,
}

impl Progress {
    pub(crate) fn configure(&self, agents: &BTreeSet<String>) {
        if !agents.is_empty() {
            let _ = self.selected.set(
                agents
                    .iter()
                    .map(|id| (id.clone(), Mutex::default()))
                    .collect(),
            );
        }
    }

    fn slot(&self, agent: &AgentId) -> Option<&Mutex<Run>> {
        self.selected.get()?.get(agent.as_str())
    }

    pub(crate) fn enabled(&self, agent: &AgentId) -> bool {
        self.slot(agent).is_some()
    }

    /// The successful claim starts a new interval. Only the board's acceptance of a checkpoint
    /// counts as evidence, including when it names commits. Never retain the summary.
    pub(crate) fn record(
        &self,
        agent: &AgentId,
        run: [u8; 16],
        task: &str,
        checkpoint: bool,
        now: Instant,
    ) {
        let Some(slot) = self.slot(agent) else { return };
        let Ok(mut state) = slot.lock() else { return };
        if state.id != Some(run) {
            *state = Run {
                id: Some(run),
                pass_next: state.pass_next,
                ..Run::default()
            };
        }
        if state.tasks.len() < 128 || state.tasks.contains_key(task) {
            state
                .tasks
                .insert(task.to_owned(), checkpoint.then_some(now));
        }
    }

    pub(crate) fn forget(&self, agent: &AgentId, task: &str) {
        if let Some(mut state) = self.slot(agent).and_then(|s| s.lock().ok()) {
            state.tasks.remove(task);
        }
    }

    /// A person takes precedence even if this turn lasts longer than the terminal's quiet period.
    pub(crate) fn person_input(&self, agent: &AgentId) {
        if let Some(mut state) = self.slot(agent).and_then(|s| s.lock().ok()) {
            state.pass_next = true;
        }
    }

    /// Preview before accepting a report, then recheck and commit atomically. A busy slot lets the stop through.
    pub(crate) fn block(
        &self,
        agent: &AgentId,
        run: [u8; 16],
        eligible: bool,
        now: Instant,
        commit: bool,
    ) -> bool {
        let Some(mut state) = self.slot(agent).and_then(|s| s.try_lock().ok()) else {
            return false;
        };
        if state.id != Some(run) {
            return false;
        }
        if state.pass_next {
            if commit {
                state.pass_next = false;
            }
            return false;
        }
        let recent = |at| now.saturating_duration_since(at) < WINDOW;
        if !eligible
            || state.last_block.is_some_and(recent)
            || state.tasks.values().all(|at| at.is_some_and(recent))
        {
            return false;
        }
        if commit {
            state.last_block = Some(now);
            state.pass_next = true;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "manual timing on a quiet machine"]
    fn measure_progress_check() {
        let agent = AgentId::new("agent-1");
        let run = [1; 16];
        let now = Instant::now();
        for enabled in [false, true] {
            let p = Progress::default();
            if enabled {
                p.configure(&BTreeSet::from(["agent-1".into()]));
                p.record(&agent, run, "x", true, now);
            }
            let start = Instant::now();
            for _ in 0..1_000_000 {
                std::hint::black_box(std::hint::black_box(&p).block(&agent, run, true, now, false));
            }
            eprintln!(
                "Stop progress enabled={enabled} ns/check={:.2}",
                start.elapsed().as_nanos() as f64 / 1e6
            );
        }
    }

    #[test]
    fn one_block_across_tasks_even_if_the_retry_is_late() {
        let p = Progress::default();
        let a = AgentId::new("agent-1");
        let run = [1; 16];
        let now = Instant::now();
        p.configure(&BTreeSet::from(["agent-1".into()]));
        assert!(!p.enabled(&AgentId::new("agent-2")));
        p.record(&a, run, "x", false, now);
        p.person_input(&a);
        assert!(!p.block(&a, run, true, now, true));
        assert!(!p.block(&a, run, false, now, true));
        assert!(p.block(&a, run, true, now, false));
        assert!(p.block(&a, run, true, now, true));
        p.record(&a, run, "y", false, now);
        assert!(!p.block(&a, run, true, now, true));
        assert!(!p.block(&a, run, true, now, true));
        let later = now + WINDOW;
        assert!(p.block(&a, run, true, later, true));
        assert!(!p.block(&a, run, true, later + WINDOW, true));
        assert!(!p.block(&a, [2; 16], true, later + WINDOW, true));
        p.record(&a, run, "x", true, later + WINDOW);
        p.forget(&a, "y");
        assert!(!p.block(&a, run, true, later + WINDOW, true));
        assert!(p.block(&a, run, true, later + WINDOW * 2, false));
        p.forget(&a, "x");
        assert!(!p.block(&a, run, true, later + WINDOW * 2, true));
    }
}

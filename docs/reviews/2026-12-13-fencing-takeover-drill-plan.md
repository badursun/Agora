# The fencing group (F2779, F2799, F2800): what it changes, what is proven, and the takeover drill plan

Date: 2026-12-13. Author: agent-227 (blackview), from the 2026-12-12 pile replay ([the hand-over](2026-12-13-pile-replay-hub-state.md), commit 14).
Status: **prepared, not pushed.** It touches takeover authority (ADR-0086, ADR-0085), so agent-224 decides after reading this and the diff.

## What it changes, one line each, with its proof

| # | Change | Where | Proof today |
| --- | --- | --- | --- |
| F2779 | A hub record's `ca_cert_pem` must hold exactly one certificate block whose DER hash is `ca_fingerprint` (the old check read only the first block, so a record could carry a second, unvetted block after it) | `hub_record.rs` `sole_ca`, `check_shape` | `trailing_rogue_ca_pem_in_hub_record_is_rejected_f2779`: red on main (`check_publish` answers `New` for a record with a rogue trailing block; control: the same record without it is `New`), green with the change |
| F2800 | `Hub::superseded_since` no longer caches `None` for good after one failed store read; and `supersede` takes the lock and refuses a record whose epoch is not above the one already kept | `hub/mod.rs` | `superseded_since_does_not_cache_transient_sqlite_error`: red on main (`None` instead of `Some(5)` after the table came back); the epoch guard in `supersede` has **no test of its own** |
| F2799 | A fenced hub (superseded, or its automatic-takeover lease lapsed) refuses an enrollment (`serve_enroll`), a pairing command, and a node's one-shot query; and does not note a connecting machine's certificate (`note_connected`) while fenced | `server/accept.rs` `hub_fenced` | `f2799_superseded_hub_refuses_enrollment`: red on main (the enrollment is served). **Pairing, node query and `note_connected` have no test of their own** |
| (F2799) | A machine's open connection that came in on the previous CA ends once the previous CA is no longer trusted (`PreviousCa::trusted_at`), not only at connect time | `server/accept.rs` `active` closure | **No test**: the closure is inside `handle_counted` and has no clock seam |

What stays as it is, on purpose: a windows' or node's event connection to a fenced hub already gets `hub.superseded` or `hub.lease_lapsed`
(client.rs `serve_client_loop`, node.rs `serve_node_from`), and a superseded hub keeps a node's open connection for `STEP_DOWN_GRACE` (5 s)
so the record reaches it. This group does **not** touch that path, so a machine that reconnects to the old hub still learns the new one.
The "enrollment record unreadable; connection kept" fallback (an open connection whose enrollment row cannot be read is kept, a new
one is refused on any doubt) is **kept**: the patch only adds the previous-CA expiry above it. What a person sees if the record is unreadable
is therefore unchanged: an already-open machine stays connected, a machine that connects fresh is refused.

Gates on this tree (x-fence = origin/main `4dda76ccb` + the patch): `cargo fmt --all --check`, `cargo clippy -p agora-hub --all-targets -D warnings`
and `cargo test -p agora-hub --no-fail-fast` clean (no failing line). The three named tests were run alone on main's code first: all red.

## Recommendation

Split it. **14a, push after review:** F2779 and F2800's cache fix: both are unit-proven and change no takeover behaviour except that a malformed
record is refused. **14b, only after the drill below:** F2799's enrollment refusal (proven), then the pairing, node-query, `note_connected` and
previous-CA-expiry parts, each needing a proof first (listed under "Seams to add"). The `supersede` epoch guard needs a test of an equal and a lower
epoch before it goes in.

## What must hold (the checks the drill reads)

1. **A fenced hub refuses new enrollment and pairing**, whether superseded (a takeover record kept) or lapsed (automatic takeover on, hears less than a
   majority): the answer is a closed connection, as every other enrollment refusal; the code stays single-use and is not spent by the refusal.
2. **Existing windows and machines are told, not cut**: a window gets `hub.superseded` (epoch) or `hub.lease_lapsed`, a machine gets the record within
   the 5 s grace and follows it. Nothing in this group may shorten that.
3. **The new hub is the sole CA**: its record carries one CA block; the old CA's machines are taken for `OLD_CA_TRUST_MS` after the takeover and then
   refused at connect time; with 14b also dropped on an open connection when that time ends.
4. **A fenced hub writes no enrollment state**: no `note_connected` row (which starts the week after which older certificates are revoked) is made by a
   machine that connected to the old hub after the takeover.
5. **After the takeover back**, the former old hub, when it is the hub again, is not still fenced: to be read in the drill (whether its stored
   `superseded` record is cleared by its own takeover record is not something this group changes); `lease_regained` lifts a lapse and enrollment works again.

6. **The standby run is a direct child of the standby lock holder in a real service start** (asked for the held `standbyrun.rs` `under_lock` change, see [the pile replay state](2026-12-13-pile-replay-node-state.md)): `ps -o pid,ppid` on blackview and gmktec-ubuntu for the lock holder named in `run/standby.lock` and the run; a child means the change can go in as written (a run started by hand beside it then writes no session), a grandchild (a wrapper in between) means the relation must be an ancestor check first.

## Drill plan

Run on the machines and in the order of [the takeover drill runbook](2026-12-10-takeover-drill-runbook.md) (blackview to gmktec-ubuntu and back),
with a build that has the patch on **both** hubs; the maintainer's [M] steps are unchanged. Added checks:

| When | Process | Check |
| --- | --- | --- |
| Before the takeover | old hub (blackview) | an enrollment code is made and a scratch node enrolls with it (control) |
| Right after the takeover (3.2), old hub still running | old hub | a **second** scratch enrollment with a fresh code is refused (connection closed), the code is still unused afterwards (its row in the hub's store), and the audit trail has no `enroll` row for it |
| same | old hub | a window opened on it says the hub moved (`hub.superseded`); a node reconnecting gets the record inside 5 s (the existing drill step) |
| same | old hub | `Enrollment::note_connected` is not written for a machine that connects to the old hub now (store: the machine's `first_connected` row unchanged) |
| After `OLD_CA_TRUST_MS` (a scratch pair with a shortened window: no such seam exists today, so this row waits for one; never on the real machines) | new hub | a machine still on the old CA is refused at connect; with 14b an already-open one is dropped at the end of the window and reconnects with its new certificate |
| Takeover back (5.3) | both hubs | the former old hub is the hub again: enrollment works and `hub.superseded` is gone (read it; do not assume it) |
| Lease lapse (automatic takeover on, scratch pair only) | the hub that loses its majority | enrollment and pairing refused while lapsed, `lease_regained` lifts it; open machine connections follow the existing S4 rule |

Seams to add before 14b (each is a test with a red run first): `supersede` with equal and lower epoch (unit); `handle_counted`'s pairing refusal
and node-query refusal with a fenced hub (a duplex pair as `f2799` does); `note_connected` not called when fenced (a counting store row); the previous-CA
expiry on an open connection (a clock argument for the `active` closure, which is a small change: pass `now_ms` in).

Stop the drill if: the old hub refuses a window or machine **without** the superseded record, a machine is cut before the 5 s grace, or the enrollment
code is spent by a refused attempt.

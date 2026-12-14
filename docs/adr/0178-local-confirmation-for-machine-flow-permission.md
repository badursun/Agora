# ADR-0178: Change flow permission with confirmation on the machine

Status: Accepted

Accepted by the maintainer on 2026-12-14.

## Context

ADR-0169 requires the project owner to enable a flow and the machine owner to choose which flow operations their machine accepts.
The management page can show that choice and explain how to edit the local policy. People who administer their own machines should
be able to use the same three choices without looking up a file path or changing the policy by hand.

## Decision

1. On a desktop installation, the **Flow permission** section offers **Off**, **Receive tasks**, and **Receive tasks and run checks**
   for the machine whose local policy that installation can edit. Show the machine name and the effect of the chosen value before
   confirmation. The native confirmation belongs to the local application and requires a person at that machine.
2. Write the `flow` key through a local operation restricted to those three values and the running node's data directory. Preserve
   other policy entries and use the platform's existing checks for ownership and safe replacement. Detect an intervening policy edit
   before applying a choice made against an earlier value.
3. For remote or headless machines, keep the same status in Machines and provide an equivalent command to run as the local machine
   user. The hub continues to learn permissions from the node's connection capabilities.
4. The hub's page may ask whether a selected machine is local and open a packaged desktop confirmation. The request names only the
   selected machine. The desktop app compares it with its own enrollment and the connected hub's pinned CA, and the request never
   carries a policy value or a file path. A separate local window, opened on a single bundled page, chooses and saves the value.
   Browser pages and plugins have no permission for the local window's commands. ADR-0169's signed flow and per-machine enforcement
   remain the gates for work and checks.

## Acceptance checks

Check all three choices, a policy with unrelated entries, simultaneous edits, a machine with a custom data directory, and a failed
write. Verify that a different machine selected in the same window and a browser connected through the hub have no writable control.
The status shown by the hub should follow the node's new capability advertisement.

# Flow UI walkthrough (ADR-0169, Agora 0.3.71)

Read-only walkthrough of finding, reading, and defining a flow for the Agora project's board in the **0.3.71** web window, in both **English (`en`)** and **Turkish (`tr`)**.

- **Environment:** macOS (Apple M4), released `agora 0.3.71` binary with its embedded web UI, Chrome headless (`1440×900` desktop and `390×844` phone), against a disposable local loopback hub and two disposable nodes sharing a throwaway `Agora` project (one node with `flow = give_and_check`, one with `flow = off`, one running Shell bound as `leader`, `developer`/`reviewer` unbound, Review off).
- **Safety:** No real accounts, no live hub touched, and **Start flow / Akışı başlat** was never clicked (no flow enabled, no signed approval made).
- **Screenshots:** `docs/screenshots/flow-ui-walkthrough-2026-12/`.

---

## Summary of where a person gets stuck

| # | Severity | Area | Finding (EN / TR) | Screenshots |
| --- | --- | --- | --- | --- |
| 1 | High | Discovery | **Settings** (`Ayarlar`) has no mention or link to Flows; on a phone (`390×844`) the **Board** (`Pano`) screen exposes no **Flow** (`Akış`) entry at all. | [settings-en](../screenshots/flow-ui-walkthrough-2026-12/01-settings-en.png), [settings-tr](../screenshots/flow-ui-walkthrough-2026-12/01-settings-tr.png), [board-en](../screenshots/flow-ui-walkthrough-2026-12/02-board-place-en.png), [phone-en](../screenshots/flow-ui-walkthrough-2026-12/13-phone-flow-en.png), [phone-tr](../screenshots/flow-ui-walkthrough-2026-12/13-phone-flow-tr.png) |
| 2 | High | Machine policy | Both the empty Flow page and **Set up a flow** say *"Each machine chooses this in its own settings"* / *"Her makine bunu kendi ayarlarında seçer"*, sending the user into **Settings** or **Machines** where no toggle exists (it is a manual `flow = give\|give_and_check` line in `data/policy` on disk). | [empty-en](../screenshots/flow-ui-walkthrough-2026-12/03-flow-empty-en.png), [empty-tr](../screenshots/flow-ui-walkthrough-2026-12/03-flow-empty-tr.png), [setup-en](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-en.png), [setup-tr](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-tr.png) |
| 3 | High | Visual editor / invalid text | Clicking **Show the steps** (`Adımları göster`) while the TOML text has any validation error renders a **blank left column** (only the alert banner, no editor) and **hides the entire "Who does each part" section** on the right. | [invalid-text-en](../screenshots/flow-ui-walkthrough-2026-12/12-validation-error-en.png), [invalid-steps-en](../screenshots/flow-ui-walkthrough-2026-12/12b-invalid-show-steps-en.png), [invalid-steps-tr](../screenshots/flow-ui-walkthrough-2026-12/12b-invalid-show-steps-tr.png) |
| 4 | High | Wait step contradiction | Step 3's header reads *"if it is given back: move it to Blocked and tell the leader"* (`geri verilirse: Engellenen sütununa taşı ve lidere bildir`), yet expanding it shows **If it is given back → `Nothing else`** (`Başka bir şey yok`) because omitted TOML fields use the same label as "do nothing". | [wait-en](../screenshots/flow-ui-walkthrough-2026-12/06-step-edit-wait-en.png), [wait-tr](../screenshots/flow-ui-walkthrough-2026-12/06-step-edit-wait-tr.png) |
| 5 | High | Silent data loss | Clicking **Start from → Paste → Lead, develop, review** (`Yapıştır` → `Lider, geliştir, incele`) **silently overwrites** all edits made in the editor with the default template, with no confirmation or undo. | [text-en](../screenshots/flow-ui-walkthrough-2026-12/10-edit-as-text-en.png), [text-tr](../screenshots/flow-ui-walkthrough-2026-12/10-edit-as-text-tr.png) |
| 6 | Medium | Turkish localization | Under **Hangi işi kim yapar**, the left labels stay untranslated English (**`Developer`**, **`Reviewer`**) beside Turkish dropdowns (**`Geliştirici`**, **`İnceleyen`**); inside every step's **Sonra / Geçerse / Kalırsa** target dropdown, options also revert to raw English (**`2 · Görevi ver: Developer`**, **`6 · Görevi ver: Reviewer`**) while the collapsed rows say `Geliştirici`/`İnceleyen`. Template messages in steps 5 and 9 are also hardcoded English. | [setup-tr](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-tr.png), [branch-tr](../screenshots/flow-ui-walkthrough-2026-12/07b-step-edit-branch-tr.png), [drag-tr](../screenshots/flow-ui-walkthrough-2026-12/09-drag-refused-tr.png) |
| 7 | Medium | Visual editor refusal jargon | Dragging step 6 above step 5 shows raw internal IDs and TOML keys: `Değiştirilmedi: tests-passed adımı: “if_true” sınırı ya da çıktısıyla o yöne gidemez` (EN: `Step tests-passed: “if_true” cannot go that way with a limit or output`), which is opaque to someone who never opened TOML. | [drag-tr](../screenshots/flow-ui-walkthrough-2026-12/09-drag-refused-tr.png) |
| 8 | Medium | Visual editor gaps | **+ Add a step after** (`+ Sonrasına adım ekle`) offers 7 step kinds but omits **`branch`** (`If the check passed`), and there is no UI way to add or rename **slots** (`Developer`, `Reviewer`) without switching to raw TOML. | [add-en](../screenshots/flow-ui-walkthrough-2026-12/08-add-step-menu-en.png), [add-tr](../screenshots/flow-ui-walkthrough-2026-12/08-add-step-menu-tr.png) |
| 9 | Medium | Footer & Limits layout | In **Set up a flow**, when Review is off, the footer pushes **Start flow** (`Akışı başlat`) onto a second row below **Cancel** (`Vazgeç`); in Turkish, `Görev başına adım` wraps to two lines under **Sınırlar**, pushing the `50` dropdown out of alignment with the other three selects. | [setup-en](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-en.png), [setup-tr](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-tr.png) |
| 10 | Medium | Hidden secondary blockers | When both Review is off *and* `Developer`/`Reviewer` have no running agent, the footer names only the Review-off blocker; turning Review on still leaves **Start flow** disabled for a second unannounced reason. | [setup-en](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-en.png), [setup-tr](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-tr.png) |
| 11 | Low | Confusing copy & affordances | (a) Lock note says *"If the flow's file changes, it is set up again"* (`Akışın dosyası değişirse yeniden kurulur`) even though the user started from an in-app template, not a file. (b) Blue drag dots (`○`) beside **Then / If it failed** look like unselected radio buttons with no drag cue. (c) **Choose another** (`Başkasını seç`) sits right under the role `<select>` and only focuses it. (d) Turkish Wait label `Şuna kadar: Raporlanana` splits `kadar` awkwardly. (e) On Turkish phone bottom bar, `Ana sayfa` and `Sizi bekleyenler` nearly touch. | [setup-en](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-en.png), [wait-en](../screenshots/flow-ui-walkthrough-2026-12/06-step-edit-wait-en.png), [wait-tr](../screenshots/flow-ui-walkthrough-2026-12/06-step-edit-wait-tr.png), [check-en](../screenshots/flow-ui-walkthrough-2026-12/07-step-edit-check-en.png), [phone-tr](../screenshots/flow-ui-walkthrough-2026-12/13-phone-flow-tr.png) |

---

## Step-by-step walkthrough notes

### 1. Finding Flows (Settings → Board → Project → Flow)
- **Settings** ([EN](../screenshots/flow-ui-walkthrough-2026-12/01-settings-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/01-settings-tr.png)): Lists *Appearance, Notifications, Terminal, Keyboard, Agents, Helpers, Shared with agents, Plugins, Session & lock, Devices & trust, About & updates, Advanced*. Nothing mentions Flows or where to set one up.
- **Board place** ([EN](../screenshots/flow-ui-walkthrough-2026-12/02-board-place-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/02-board-place-tr.png)): With `Agora` selected, **Flow (`No flow`)** / **Akış (`Akış yok`)** is under **Project** in the secondary left rail. If the secondary rail is collapsed, there is no link to Flow in the main board header.
- **Phone (`390×844`)** ([EN](../screenshots/flow-ui-walkthrough-2026-12/13-phone-flow-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/13-phone-flow-tr.png)): Opening **Board** (`Pano`) shows only `Agora` and *"No tasks yet"*; there is no Flow chip/button to inspect a flow or see *"Use a wider window to set up a flow"*. Also in Turkish, the bottom navigation labels `Ana sayfa` and `Sizi bekleyenler` almost touch with no visible horizontal gap.

### 2. Empty Flow screen
- Screenshots: [EN](../screenshots/flow-ui-walkthrough-2026-12/03-flow-empty-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/03-flow-empty-tr.png).
- Clear overview sentence and primary **Set up a flow…** (`Akış kur…`) button.
- Friction: *"Each machine also allows it in its own settings."* (`Her makine buna kendi ayarlarında da izin verir.`) implies a clickable setting in **Settings** or **Machines**, whereas enabling a machine for flow work actually requires editing `data/policy` (`flow = give` or `flow = give_and_check`) on that machine.

### 3. Opening "Set up a flow" (`Akış kur`)
- Screenshots: [EN](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/04-setup-top-tr.png).
- Good: The 9 numbered steps and the left-gutter loop arc (`×3`) make the default *Lead, develop, review* template easy to scan at a glance.
- Friction observed:
  - **Footer wrap:** On `1440×900`, the Review-off note + **Turn Review on** (`İncelemeyi aç`) + **Cancel** (`Vazgeç`) fill the footer row and force **Start flow** (`Akışı başlat`) onto a second row alone underneath **Cancel**.
  - **Turkish Limits misalignment:** Under **Sınırlar**, `Görev başına adım` wraps onto 2 lines, pushing its `50` dropdown lower than `Görevler`, `Saatte denetim`, and `Süre`.
  - **Turkish untranslated slot labels:** Under **Hangi işi kim yapar**, the row labels render raw English **`Developer`** and **`Reviewer`** directly left of dropdowns showing **`Geliştirici`** and **`İnceleyen`**.
  - **Redundant "Choose another" (`Başkasını seç`) button:** Clicking it only focuses the `<select>` immediately above it, adding visual noise next to **Start** (`Başlat`).
  - **File-based wording without a file:** *"Only these steps run. If the flow's file changes, it is set up again."* (`Yalnızca bu adımlar çalışır. Akışın dosyası değişirse yeniden kurulur.`) refers to a "flow's file" that the user never created.
  - **Single-blocker footer:** Only *"Review is off for this project…"* is reported in the footer even though both `Developer` and `Reviewer` also block starting (`nobody has this role` / `bu rol kimsede yok`).

### 4. Inspecting and editing steps in the visual editor
- **Wait step (step 3)** ([EN](../screenshots/flow-ui-walkthrough-2026-12/06-step-edit-wait-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/06-step-edit-wait-tr.png)):
  - Contradiction: The row subtitle states *"if it is given back: move it to Blocked and tell the leader"* (`geri verilirse: Engellenen sütununa taşı ve lidere bildir`), while the expanded **If it is given back** (`Geri verilirse`) select shows **`Nothing else`** (`Başka bir şey yok`).
  - Turkish wording: `Şuna kadar` + `Raporlanana` / `Geri verilene` splits the postposition awkwardly (`Raporlanana kadar` would read naturally).
  - Unclear drag handles: The blue outlined circles (`○`) next to **Then**, **If it is given back**, and **If the time runs out** look like unselected radio buttons rather than drag handles to rewire arrows.
- **Check step (step 4)** ([EN](../screenshots/flow-ui-walkthrough-2026-12/07-step-edit-check-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/07-step-edit-check-tr.png)):
  - Clean Command / Folder / Time limit fields, though `Folder: .` has no hint explaining `.` means the project root (unlike the collapsed subtitle *"in the project folder"*).
  - In Turkish, the **Sonra, sonucuna göre** dropdown shows `2 · Görevi ver: Developer` and `6 · Görevi ver: Reviewer` (untranslated English).
- **Branch step (step 5)** ([EN](../screenshots/flow-ui-walkthrough-2026-12/07b-step-edit-branch-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/07b-step-edit-branch-tr.png)):
  - Good layout for Passed / Failed / At most / Note / Add the check's output / Exhausted.
  - Same untranslated `Developer` / `Reviewer` inside the Turkish step target dropdowns, and hardcoded English default `Note` (`The tests failed. Their output is below.`).
- **Add a step menu** ([EN](../screenshots/flow-ui-walkthrough-2026-12/08-add-step-menu-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/08-add-step-menu-tr.png)):
  - Lists 7 step kinds (`Give to an agent`, `Wait`, `Run a check`, `Move on the board`, `Send a message`, `Wait for a review decision`, `Take the next task`), but **cannot add a Branch (`If the check passed`) step** from the visual editor—anyone adding a second check has to drop into TOML to branch on it.
- **Invalid drag refusal** ([TR](../screenshots/flow-ui-walkthrough-2026-12/09-drag-refused-tr.png)):
  - Dragging step 6 (`Give it to Reviewer`) above step 5 (`If the check passed`) shows: `Değiştirilmedi: tests-passed adımı: “if_true” sınırı ya da çıktısıyla o yöne gidemez`. Both `tests-passed` and `if_true` are internal TOML identifiers never shown in the visual step list.

### 5. "Edit as text" (TOML), comments, validation errors, and Paste toggle
- **Edit as text** ([EN](../screenshots/flow-ui-walkthrough-2026-12/10-edit-as-text-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/10-edit-as-text-tr.png)):
  - Clean monospace textarea; however, clicking **Start from → Paste** then back to **Lead, develop, review** silently replaces all edits with the default template with no confirmation.
- **Comment lock banner** ([EN](../screenshots/flow-ui-walkthrough-2026-12/11-comment-lock-en.png), [TR](../screenshots/flow-ui-walkthrough-2026-12/11-comment-lock-tr.png)):
  - Clear warning that visual edits strip `#` comments, with an explicit **Change anyway** (`Yine de değiştir`) button. (Minor: the steps below look normal until clicked, with no disabled opacity hinting they are locked until **Change anyway** is pressed.)
- **Validation error + "Show the steps"** ([EN text](../screenshots/flow-ui-walkthrough-2026-12/12-validation-error-en.png), [TR text](../screenshots/flow-ui-walkthrough-2026-12/12-validation-error-tr.png), [EN blank steps](../screenshots/flow-ui-walkthrough-2026-12/12b-invalid-show-steps-en.png), [TR blank steps](../screenshots/flow-ui-walkthrough-2026-12/12b-invalid-show-steps-tr.png)):
  - With `argv = []`, the alert names the raw TOML step ID (`Step tests: the command is empty or not right` / `tests adımı: komut boş ya da hatalı`) and hides **Who does each part** on the right.
  - Clicking **Show the steps** (`Adımları göster`) while invalid succeeds and collapses the left column to just the error banner with no steps and no textarea; **Show the steps** should stay disabled (or explain why steps cannot be shown) while the text is invalid.

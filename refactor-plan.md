# jobdesk pipeline-only refactor plan

## 1. Baseline size

Command run from repo root, excluding `target/`, `data/`, generated assets, binaries, and third-party code:

```text
find packages apps -name '*.rs' | sort | xargs wc -l | sort -rn
```

Baseline: **9,149 Rust LOC across 64 files**.

### Rust files by line count

```text
1153 packages/chrome/src/browser.rs
 900 apps/daemon/src/main.rs
 847 packages/companies/src/ats/mod.rs
 533 packages/job-pipeline/src/store.rs
 457 packages/domain/src/model.rs
 427 packages/job-pipeline/src/pipeline.rs
 419 packages/database/src/store.rs
 341 packages/company-onboarding/src/lib.rs
 340 packages/job-pipeline/src/model.rs
 296 packages/applications/src/engine.rs
 238 packages/companies/src/providers/openai.rs
 229 packages/companies/src/providers/apple.rs
 188 packages/job-pipeline/src/http.rs
 188 packages/companies/src/registry.rs
 184 packages/companies/src/providers/amazon.rs
 180 packages/companies/src/providers/netflix.rs
 171 packages/companies/src/providers/greenhouse.rs
 163 packages/companies/src/providers/meta.rs
 125 packages/job-pipeline/src/rating/chat.rs
 141 packages/chrome/src/types.rs
 136 packages/companies/src/providers/google.rs
 118 packages/chrome/src/profile.rs
 100 packages/resumes/src/workspace.rs
  98 apps/onboard/src/main.rs
  82 packages/job-pipeline/src/config.rs
  77 packages/profile/src/profile.rs
  70 packages/chrome/src/assessment.rs
  69 packages/chrome/src/profile_lock.rs
  57 packages/job-pipeline/src/error.rs
  48 packages/job-pipeline/src/rating/mod.rs
  47 packages/job-pipeline/src/retry.rs
  46 packages/companies/src/companies/google/mod.rs
  45 packages/job-pipeline/src/rating/prompt.rs
  45 packages/companies/src/companies/amazon/mod.rs
  44 packages/companies/src/companies/apple/mod.rs
  43 packages/job-pipeline/src/company/mod.rs
  32 packages/companies/src/companies/reddit/mod.rs
  32 packages/companies/src/companies/openai/mod.rs
  32 packages/companies/src/companies/netflix/mod.rs
  32 packages/companies/src/companies/meta/mod.rs
  32 packages/companies/src/companies/epicgames/mod.rs
  32 packages/companies/src/companies/datadog/mod.rs
  32 packages/companies/src/companies/databricks/mod.rs
  32 packages/companies/src/companies/anthropic/mod.rs
  29 packages/chrome/src/adapter.rs
  22 packages/job-pipeline/src/rating/deepseek.rs
  22 packages/job-pipeline/src/rating/openrouter.rs
  19 packages/job-pipeline/src/lib.rs
  18 packages/domain/src/error.rs
  18 packages/database/src/error.rs
  18 packages/applications/src/error.rs
  17 packages/chrome/src/lib.rs
  15 packages/chrome/src/error.rs
  12 packages/resumes/src/error.rs
  11 packages/companies/src/companies/mod.rs
   9 packages/companies/src/lib.rs
   7 packages/domain/src/lib.rs
   7 packages/companies/src/providers/mod.rs
   6 packages/profile/src/error.rs
   4 packages/resumes/src/lib.rs
   4 packages/companies/src/lib.rs
   4 packages/profile/src/lib.rs
   4 packages/database/src/lib.rs
   4 packages/applications/src/lib.rs
   3 packages/dashboard/src/lib.rs
```

### Package and app totals

| Unit | Rust files | Rust LOC |
| --- | ---: | ---: |
| `packages/domain` | 3 | 482 |
| `packages/database` | 3 | 441 |
| `packages/profile` | 3 | 87 |
| `packages/resumes` | 3 | 116 |
| `packages/job-pipeline` | 14 | 1,997 |
| `packages/chrome` | 8 | 1,612 |
| `packages/applications` | 3 | 318 |
| `packages/companies` | 23 | 2,754 |
| `packages/dashboard` | 1 | 3 |
| `packages/company-onboarding` | 1 | 341 |
| `apps/daemon` | 1 | 900 |
| `apps/onboard` | 1 | 98 |
| **Total** | **64** | **9,149** |

Non-Rust code outside this baseline: `packages/chrome/assets/*.js` has 1,226 lines across 6 files. `packages/dashboard/assets/index.html` has 153 lines. Neither is counted in Rust LOC.

## 2. Dependency graph and dead-surface map

### Current dependency graph

```text
jobdesk-domain
  <- jobdesk-database
  <- jobdesk-resumes
  <- jobdesk-applications
  <- jobdesk-company-onboarding
  <- jobdesk-companies (declared dependency, no Rust use)
  <- apps/daemon

jobdesk-profile
  <- jobdesk-applications
  <- jobdesk-company-onboarding

jobdesk-resumes
  <- jobdesk-applications
  <- jobdesk-company-onboarding

jobdesk-database
  <- jobdesk-applications
  <- apps/daemon

jobdesk-chrome
  <- jobdesk-companies (Meta job source plus all apply/auth adapters)
  <- jobdesk-company-onboarding

jobdesk-job-pipeline
  <- jobdesk-companies
  <- jobdesk-company-onboarding
  <- apps/daemon

jobdesk-applications
  <- apps/daemon

jobdesk-companies
  <- jobdesk-company-onboarding
  <- apps/daemon

jobdesk-dashboard
  <- apps/daemon

jobdesk-company-onboarding
  <- apps/onboard
```

### Dead after removing queueing, state, applied tracking, auth UI, and browser apply

- Packages that become fully dead: `packages/applications`, `packages/database`, `packages/profile`, `packages/resumes`, `packages/domain`.
- `packages/chrome`: only `dump_dom_url_after` remains used, by `packages/companies/src/providers/meta.rs`. The apply adapter contract, form scripts, browser form operations, screenshot, profile lock, per-company profiles, and submission assessment die.
- `packages/companies`: all apply adapters in `src/ats/mod.rs`, all `apply_adapter` methods, `adapter_for_slug`, auth policy, login URL, `check_auth`, and Chrome auth methods die. All 11 job sources and providers stay.
- `packages/company-onboarding`: `explore`, `iterate`, profile/resume loading, adapter detection/fill/verify/submit, submission assessment, and apply artifacts die. Only `add` and `check_list` describe pipeline authoring. Recommended action is delete the package and CLI.
- `apps/onboard`: `explore`, `iterate`, and apply/auth check branches die. Recommended action is delete the app.
- `apps/daemon`: all `/api/applications*` routes and handlers, `/api/events/{limit}`, `/api/jobs/{company}/{job_id}/events`, the `ApplicationEngine` state, requeue-on-startup logic, application projection in `/api/jobs`, application event log helpers, and `ApplyError` mapping die.
- `packages/dashboard/assets/index.html`: application state styles, action buttons (`Queue application`, `Continue`, `Retry`, `Delete`), blockers, progress panel, application state labels, application event job log, and their click handlers die.
- SQLite tables written only by dead code: `applications`, `application_events`, `applied_jobs`, `company_auth`, `job_decisions`. `jobs.decision` and `jobs.decided_at` are written only by `Store::save_decision` from the applied endpoint.
- Non-Rust dead surfaces: `packages/chrome/assets/*.js` (all 1,226 lines), `.opencode/agents/apply.md`, `.opencode/commands/apply.md`, apply/profile/resume sections in `AGENTS.md` and `design.md`. `profile.md`, `resumes/`, and `fonts/` are not read by the remaining daemon.
- Config surface that becomes unused: `JOBDESK_PROFILE`, `JOBDESK_RESUMES`, `JOBDESK_GENERAL`, `JOBDESK_FONTS`, `JOBDESK_CHROME_PROFILE`, per-company `data/chrome-profiles/<company>`, `JOBDESK_APPLY_DRY_RUN`, `JOBDESK_CAPTURE_DIR`. `JOBDESK_DB`, `JOBDESK_BIND`, `CHROME_BIN` remain.

## 3. Exact deletions and simplifications

| Target | Action | Before | After | Rust savings |
| --- | --- | ---: | ---: | ---: |
| `packages/applications` | Delete package and workspace member | 318 | 0 | 318 |
| `packages/database` | Delete package and workspace member | 441 | 0 | 441 |
| `packages/profile` | Delete package and workspace member | 87 | 0 | 87 |
| `packages/resumes` | Delete package and workspace member | 116 | 0 | 116 |
| `packages/domain` | Delete package and workspace member | 482 | 0 | 482 |
| `packages/company-onboarding` | Delete package and workspace member | 341 | 0 | 341 |
| `apps/onboard` | Delete app and workspace member | 98 | 0 | 98 |
| `packages/companies` | Delete `src/ats/mod.rs`; trim registry and company modules | 2,754 | 1,669 | 1,085 |
| `packages/chrome` | Keep only minimal headless CDP DOM dump | 1,612 | 220 | 1,392 |
| `apps/daemon` | Remove application state, routes, handlers, deps | 900 | 560 | 340 |
| `packages/job-pipeline` | Remove `JobDecision`, applied decision writes, decision schema | 1,997 | 1,907 | 90 |
| `packages/dashboard` | Rust unchanged; trim HTML/JS asset | 3 | 3 | 0 |
| **Total** | | **9,149** | **4,359** | **4,790** |

Expected Rust reduction: **4,790 / 9,149 = 52.4%**. Target Rust LOC: **4,359**, below the 50% ceiling of 4,574.

### `packages/companies` detail

- Delete `packages/companies/src/ats/mod.rs` (-847 lines): all `AdapterConfig` definitions, field specs, apply URL/embed detection, and `ApplyFormAdapter` implementations.
- `packages/companies/src/registry.rs` 188 -> about 110 (-78 lines):
  - Delete `AuthPolicy`, `auth_policy`, `login_url`, `check_auth`, `Browser`/`BrowserError` imports, `ApplyFormAdapter`, `apply_adapter`, `adapter_for_slug`, and every `*_adapter` factory.
  - Keep `CompanyLifecycle` with `Draft`, `Verified`, `Disabled`; remove `NeedsAuth`.
  - Keep `CompanyMetadata`, `CompanyIntegration` with `company`, `metadata`, `lifecycle`, `job_source`, and `CompanyRegistry` with `all`, `runtime`, `register`, `integration`, `companies`, `job_source`, `provider_registry`.
  - Keep `greenhouse_company`, `amazon_source`, `apple_source`, `google_source`, `meta_source`, `netflix_source`, `openai_source`.
- Company modules under `packages/companies/src/companies/*/mod.rs` 391 -> about 231 (-160 lines):
  - Remove `jobdesk_chrome::ApplyFormAdapter` import, `auth_policy`, `login_url`, `check_auth`, and `apply_adapter` from all 11 modules.
  - Amazon, Apple, and Google also lose their `check_auth` and login URL bodies.
- `packages/companies/src/lib.rs`: export only `CompanyLifecycle`, `CompanyMetadata`, `CompanyIntegration`, `CompanyRegistry`; drop `AuthPolicy`.
- `packages/companies/Cargo.toml`: keep `jobdesk-job-pipeline` and `jobdesk-chrome`; drop `jobdesk-domain`. Providers stay unchanged at 1,308 lines including `providers/mod.rs`; `src/companies/mod.rs` stays 11 lines; `src/lib.rs` stays 9 lines.

### `packages/chrome` detail

Keep a minimal package with this shape:

- `src/lib.rs`: export `BrowserError`, `dump_dom_url`, `dump_dom_url_after`.
- `src/error.rs`: `Io`, `Chrome`, `Json`, `InvalidInput`; reduce to about 10 lines.
- `src/dom.rs`: about 200 lines implementing URL validation, temporary profile creation, headless Chrome spawn, `DevToolsActivePort` read, WebSocket connect, CDP `Target.createTarget`, `Target.attachToTarget`, `Page.enable`, `Runtime.enable`, `Page.navigate`, ready-state wait, predicate wait, and `document.documentElement.outerHTML`.

Delete:

- `packages/chrome/assets/fill_form.js` (515 lines)
- `packages/chrome/assets/form_common.js` (404)
- `packages/chrome/assets/verify_form.js` (169)
- `packages/chrome/assets/form_submit.js` (72)
- `packages/chrome/assets/confirm_form.js` (44)
- `packages/chrome/assets/form_snapshot.js` (22)
- `packages/chrome/src/adapter.rs` (29)
- `packages/chrome/src/assessment.rs` (70)
- `packages/chrome/src/profile.rs` (118)
- `packages/chrome/src/profile_lock.rs` (69)
- `packages/chrome/src/types.rs` (141)
- All apply, snapshot, blocker, fill, upload, verify, submit, confirmation, screenshot, tab-map, profile, and lock code in `packages/chrome/src/browser.rs`.

`packages/chrome/Cargo.toml` keeps `serde_json`, `thiserror`, `tempfile`, and `tungstenite`. Drop `serde` and `base64` unless the minimal error type needs them.

### `apps/daemon` detail

`apps/daemon/src/main.rs` 900 -> about 560 lines (-340):

- Remove imports from `jobdesk_applications` and `jobdesk_domain`; remove `ApplicationRecord`, `Blocker`, `BlockerKind`, `CompanySlug`, `JobUrl`, `JobDecision`, `DomainError`, and `ApplyError` handling.
- Remove `DaemonState.engine`; replace with no application state. Keep `discovery_store`, `companies`, pipeline run state, and stage channels.
- Delete routes:
  - `/api/applications` GET and POST
  - `/api/applications/{company}/{job_id}/continue`
  - `/api/applications/{company}/{job_id}/started`
  - `/api/applications/{company}/{job_id}/applied`
  - `/api/applications/{company}/{job_id}/failed`
  - `/api/applications/{company}/{job_id}/blocked`
  - `/api/applications/{company}/{job_id}/event`
  - `/api/applications/{company}/{job_id}/reset`
  - `/api/events/{limit}`
  - `/api/jobs/{company}/{job_id}/events`
- Delete startup `ApplicationEngine::from_env` and `requeue_interrupted_applications`.
- Delete handlers and request structs from `MAX_EVENT_LIMIT` use through `list_events`: `application_json`, `list_job_events`, `log_event`, `ApplyJobRequest`, `list_applications`, `apply_job`, `continue_application`, `ApplicationEventRequest`, `ApplicationFailRequest`, `ApplicationBlockRequest`, `mark_application_started`, `mark_application_applied`, `mark_application_failed`, `mark_application_blocked`, `record_application_event`, `delete_application`, `list_events`.
- `list_jobs` removes the `engine.applications()` call, application map, and `"application"` JSON field.
- Keep routes: `/`, `/api/companies`, `/api/pipeline-runs`, `/api/pipeline-runs/latest`, `/api/companies/{company}/run/{stage}`, `/api/archive`, `/api/jobs`.
- `apps/daemon/Cargo.toml`: drop `jobdesk-domain`, `jobdesk-database`, `jobdesk-applications`, and `chrono`.

### `packages/job-pipeline` detail

Keep all job listing, fetch, parse, score, archive, rating, retry, config, HTTP, model, and store code. Remove applied/decision tracking:

- `src/model.rs`: delete `JobDecision` enum and its `Display`/`FromStr` impls (-31 lines). Keep `CandidateProfile` for scoring config.
- `src/lib.rs`: remove `JobDecision` re-export.
- `src/store.rs`: delete `job_decisions` table and index from `SCHEMA`, remove `decision`/`decided_at` from the fresh `jobs` schema, remove `save_decision`, remove `StoredJob.decision`, remove `decision` from `active_jobs` SELECT and `row_to_stored_job`, remove decision/reset migration clauses (-59 lines).
- Fresh databases get the new schema. Existing databases keep their old columns and tables without breaking because every query names columns explicitly.
- Remove `utoipa` from `packages/job-pipeline/Cargo.toml` and workspace dependencies after the `JobDecision` derive is gone.

### `packages/dashboard` detail

`packages/dashboard/src/lib.rs` stays 3 lines. Edit `packages/dashboard/assets/index.html` (non-Rust) and remove:

- CSS for application pills, applied card state, progress panels, blockers, job app reason, job log, and related responsive rules.
- `renderActivePanel`, `renderBlocker`, `applicationState`, `pillClass`, `stateLabel`, `progressClassFor`, `stepLabel`.
- Application actions and blocker/reason rendering in `renderJobs`.
- Application state and log fields in `state`.
- Click handlers for `data-apply`, `data-continue`, `data-reset`.
- `loadJobLog` and `refreshOpenLogs` and job log details markup.
- Job listing action area keeps `Open posting` link, match rating, fit details, description, and job title link. Expected asset reduction about 40 lines; not counted in Rust LOC.

### Docs and config cleanup

- `AGENTS.md`: remove deleted package entries, application/auth rules, applied_jobs rule, profile/resume env vars, dry-run and capture env vars. Describe `data/jobdesk.sqlite` as job store only. Update commands and remaining env vars.
- `design.md`: delete or rewrite application queue, auth runs, apply adapter, per-company profiles, blocker UI, and onboarding iterate/live submission sections. Retain pipeline, company sources, dashboard, archive, and minimal Chrome DOM dump.
- Delete `.opencode/agents/apply.md` and `.opencode/commands/apply.md`.
- Update `job-pipeline.example.toml` header from `discovery.toml` to `job-pipeline.toml`. Decide whether legacy `discovery.toml` should be deleted; no Rust code loads it.
- Remove now-unused workspace dependencies: `base64`, `utoipa`, `url`, `clap`. Re-evaluate `anyhow`, `dotenvy`, and others with `cargo check`/`cargo tree`; do not remove dependencies still used by `job-pipeline`, `companies`, `chrome`, or `daemon`.
- Remove `JOBDESK_PROFILE`, `JOBDESK_RESUMES`, `JOBDESK_GENERAL`, `JOBDESK_FONTS`, `JOBDESK_CHROME_PROFILE`, `JOBDESK_APPLY_DRY_RUN`, `JOBDESK_CAPTURE_DIR` from docs and any env template. Do not print `.env` contents.

## 4. Target layout and public interfaces

```text
Cargo.toml                     workspace: job-pipeline, companies, chrome, dashboard, daemon
packages/job-pipeline          ~1,907 LOC  job model, config, store, pipeline, scoring
packages/companies             ~1,669 LOC  11 job sources, provider registry adapters, metadata
packages/chrome                 ~220 LOC   minimal headless DOM dump for Meta
packages/dashboard             3 LOC Rust  static dashboard asset
apps/daemon                     ~560 LOC   pipeline HTTP API, workers, dashboard server
```

Public interfaces:

```rust
// packages/job-pipeline/src/lib.rs
pub use config::Config;
pub use error::{Error, Result};
pub use model::{
    CandidateProfile, Company, JobId, JobListing, ParsedJob, Rating, RawJob, Role, ScoredJob,
};
pub use company::{CompanyJobSource, ListOptions, ProviderRegistry};
pub use pipeline::{Pipeline, RunOptions, RunReport, Stage};
pub use store::{CompanyCounts, Store, StoredJob};

// packages/companies/src/lib.rs
pub use registry::{CompanyIntegration, CompanyLifecycle, CompanyMetadata, CompanyRegistry};

pub trait CompanyIntegration: Send + Sync {
    fn company(&self) -> Company;
    fn metadata(&self) -> CompanyMetadata;
    fn lifecycle(&self) -> CompanyLifecycle;
    fn job_source(&self) -> Arc<dyn CompanyJobSource>;
}

// packages/chrome/src/lib.rs
pub use dom::{dump_dom_url, dump_dom_url_after};
pub use error::BrowserError;

// packages/dashboard/src/lib.rs
pub fn app_html() -> &'static str;
```

Daemon HTTP surface after refactor:

```text
GET  /
GET  /api/companies
POST /api/pipeline-runs
GET  /api/pipeline-runs/latest
POST /api/companies/{company}/run/{stage}
POST /api/archive
GET  /api/jobs?company=<slug>
```

Removed endpoints return 404. `GET /api/jobs` returns job fields without `application`.

## 5. Ordered steps with green-check gates

Run `cargo check --workspace` after every step. Each step updates `Cargo.toml` members and dependent package dependencies in the same step so the workspace never references a removed crate.

| Step | Change | Rust LOC after | Delta |
| ---: | --- | ---: | ---: |
| 0 | Baseline: 9,149 Rust LOC / 64 files | 9,149 | - |
| 1 | Refactor `apps/daemon/src/main.rs` and `packages/dashboard/assets/index.html`: remove application routes, handlers, engine state, job events, application UI, job log. Drop daemon deps `jobdesk-domain`, `jobdesk-database`, `jobdesk-applications`, `chrono`. | 8,809 | -340 |
| 2 | Delete `packages/applications` and `packages/database`; remove from workspace members. | 8,050 | -759 |
| 3 | Delete `packages/company-onboarding` and `apps/onboard`; remove from workspace members. If authoring CLI must stay, do the slim variant described below. | 7,611 | -439 |
| 4 | Trim `packages/companies`: delete `src/ats/mod.rs`, remove auth/apply fields from `registry.rs` and 11 company modules, drop `jobdesk-domain` dependency. Keep Meta `dump_dom_url_after` import. | 6,526 | -1,085 |
| 5 | Delete `packages/profile`, `packages/resumes`, `packages/domain`; remove from workspace members and remove stale dependency entries. | 5,841 | -685 |
| 6 | Shrink `packages/chrome` to minimal `dom.rs` plus `error.rs`; delete `assets/`, `adapter.rs`, `assessment.rs`, `profile.rs`, `profile_lock.rs`, `types.rs`; rewrite `lib.rs` and trim `Cargo.toml`. Preserve `dump_dom_url_after` signature used by `MetaProvider`. | 4,449 | -1,392 |
| 7 | Remove `JobDecision`, `save_decision`, decision schema, and dead decision migration from `packages/job-pipeline`; remove `utoipa`; clean workspace deps. | 4,359 | -90 |
| 8 | Docs/config pass: update `AGENTS.md`, rewrite or trim `design.md`, delete `.opencode` apply files, prune env vars, verify Cargo.lock regeneration. No Rust LOC change. | 4,359 | 0 |

Step 3 alternative: keep a slim `packages/company-onboarding` with only `add` and `check_list` (about 100 lines) and `apps/onboard` with `Add` and `Check --step list` (about 50 lines). That lands at about 4,486 Rust LOC, a 51.0% reduction. It is viable but leaves only about 88 lines of margin below the 50% ceiling. Recommended path is full deletion.

### Why this order stays green

- Step 1 removes all daemon references to `jobdesk_applications`, `jobdesk_database`, `jobdesk_domain`, and application event APIs before those crates are deleted in steps 2 and 5.
- Step 2 deletes crates used only by the old daemon and by `packages/applications`. `company-onboarding` does not depend on `applications` or `database`.
- Step 3 removes the only remaining consumer of `profile`, `resumes`, `domain`, full Chrome browser APIs, and company apply adapters before steps 4 and 5 delete them.
- Step 4 leaves `packages/companies` depending only on `jobdesk-job-pipeline` and the future minimal `jobdesk-chrome` API.
- Step 5 deletes crates with zero remaining dependents.
- Step 6 preserves the `dump_dom_url_after` function name and signature used by `packages/companies/src/providers/meta.rs`; Meta source compiles unchanged.
- Step 7 changes only `job-pipeline` internals and removed fields; daemon `list_jobs` already stopped reading decisions in step 1.

## 6. Data and migration considerations

Current `data/jobdesk.sqlite` contains: `jobs`, `job_decisions`, `legacy_jobs`, `applications`, `application_events`, `applied_jobs`, `company_auth`, plus `sqlite_sequence`.

- Do not automatically drop application tables at daemon startup. Keeping them is non-destructive and preserves history for the external application agent.
- New `job-pipeline` schema creates `jobs` without `decision` and `decided_at` and does not create `job_decisions`. Existing `jobs` tables retain the extra columns because `CREATE TABLE IF NOT EXISTS` does not alter them. Queries that omit `decision` work against both old and new schemas.
- Existing `legacy_jobs` and old migration logic for `scout_*`/`distill_*` tables can remain minimal or be reduced. Keep the `listed_at` check if old databases may still exist. Removing the `decision` reset migration only leaves unused historical values.
- Optional manual cleanup after backup, run only after confirming the external agent does not need old records:

```sh
cp data/jobdesk.sqlite data/jobdesk.sqlite.bak
sqlite3 data/jobdesk.sqlite "DROP TABLE IF EXISTS applications; DROP TABLE IF EXISTS application_events; DROP TABLE IF EXISTS applied_jobs; DROP TABLE IF EXISTS company_auth; DROP TABLE IF EXISTS job_decisions;"
```

- Tables dropped manually cannot be recreated by the old code without reverting and reinitializing. Do not drop `jobs`, `legacy_jobs`, or columns from `jobs` unless rebuilding the table.
- Local unreferenced directories can be removed manually after external apply setup is migrated: `data/chrome-profiles/`, `data/chrome-profile/`, `data/apply-failures/`, `data/onboarding/`. `data/` stays gitignored.

## 7. Verification

No unit tests exist in this repo per `AGENTS.md`. Use build, startup, HTTP, dashboard, and symbol checks.

```sh
cargo check --workspace
cargo build --workspace
wc -l $(find packages apps -name '*.rs' | sort) | tail -1
```

Expected last command: **4,359 total** or less; must be below **4,574** for the 50% target.

Start daemon in one terminal:

```sh
cargo run -q --bin jobdesk-daemon
```

API checks:

```sh
curl -s http://127.0.0.1:4173/api/companies
curl -s http://127.0.0.1:4173/api/jobs
curl -s http://127.0.0.1:4173/api/pipeline-runs/latest
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:4173/api/applications
curl -s -o /dev/null -w '%{http_code}\n' -X POST http://127.0.0.1:4173/api/applications -H 'content-type: application/json' -d '{"company":"meta","job_id":"1"}'
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:4173/api/events/10
curl -s -X POST http://127.0.0.1:4173/api/companies/meta/run/list-jobs -H 'content-type: application/json' -d '{"limit":1}'
curl -s -X POST http://127.0.0.1:4173/api/pipeline-runs -H 'content-type: application/json' -d '{"limit":1}'
```

Expected: companies JSON lists 11 verified companies; jobs JSON has no `application` field; removed routes return `404`; Meta list run returns a pipeline run status and populates pipeline log; `/api/archive` still accepts requests.

Dashboard checks:

```sh
curl -s -o /tmp/jobdesk.html -w '%{http_code}\n' http://127.0.0.1:4173/
rg -n "Queue application|data-apply|data-continue|data-reset|/api/applications|loadJobLog|job-log|Apply" /tmp/jobdesk.html || true
rg -n "pipeline-log-panel|company-grid|job-rating|fit-columns|Open posting" /tmp/jobdesk.html
```

Expected: HTTP 200; first `rg` has no matches for removed application controls; second `rg` finds company cards, job ratings, fit details, open posting link, and pipeline log panel.

Dead-code checks:

```sh
rg -n "jobdesk_applications|jobdesk_applications|ApplicationEngine|ApplicationState|AppliedJob|ApplyFormAdapter|check_auth|apply_adapter|adapter_for_slug|JOBDESK_APPLY|JOBDESK_CHROME_PROFILE|JOBDESK_RESUMES|JOBDESK_PROFILE" packages apps AGENTS.md design.md
cargo tree -e normal
```

Expected: no Rust matches; docs updated in step 8; dependency tree contains only `jobdesk-job-pipeline`, `jobdesk-companies`, `jobdesk-chrome`, `jobdesk-dashboard`, `jobdesk-daemon` workspace crates.

## 8. Open decisions and risks

1. **Job log UI.** The existing per-job log reads `application_events` from the deleted database package. The plan removes the job log and its endpoint. If the user wants per-job pipeline history in the UI, add a new pipeline event store later; do not keep the application event store solely for this.
2. **Job decision subsystem.** `JobDecision` currently has `Selected`, `Rejected`, `Applied`, and `Cleared`, but no surviving API or UI sets or reads it. The plan deletes the entire subsystem, not only the `Applied` variant. If the external application agent plans to consume `jobs.decision` or `job_decisions`, keep those columns and tables as a storage contract; code removal then loses only about 30 model lines and 20 store lines.
3. **Meta Chrome dependency.** `MetaProvider::list` and `fetch` call `dump_dom_url_after` because the site renders job links and pages in JavaScript. The plan keeps a minimal headless CDP dump package at about 220 LOC. If Meta exposes a stable HTTP or GraphQL endpoint, replace the provider transport and delete `packages/chrome` entirely, dropping another ~220 Rust LOC and the `tungstenite`/`tempfile` dependencies. Until verified, keep the minimal dump.
4. **Authoring CLI.** Deleting `packages/company-onboarding` and `apps/onboard` reaches 52.4% reduction. Retaining a slim list-check CLI stays at 51.0%, which is close to the 50% threshold and adds maintenance. Recommended deletion; external authoring can run the daemon pipeline for a company or edit providers directly.
5. **Profile and resume files on disk.** Removing the Rust crates does not require deleting `profile.md`, `resumes/`, or `fonts/`. The external application agent may still use these files. Keep them on disk until external agent migration is confirmed, but remove them from `AGENTS.md`, `design.md`, and daemon environment docs now.
6. **Authenticated job listing and fetching.** `AuthPolicy`, login URL, `check_auth`, and persistent per-company Chrome profiles are removed. Current providers use those paths only for apply, while Meta job listing uses a temporary headless profile. If a future job source needs a logged-in Chrome profile to list or fetch jobs, the minimal Chrome package will need persistent profile support added back. That is a new requirement, not a hard dependency of the current pipeline.
7. **SQLite historical tables.** Leaving old application tables in place is safe and reversible. Dropping them is irreversible without a backup. Confirm the external agent has its own storage before running the optional drop commands.
8. **Company lifecycle.** Removing `NeedsAuth` simplifies the enum. Keep `Draft`, `Verified`, and `Disabled` for registry filtering. If external authoring still needs a state between draft and verified for auth-required companies, retain `NeedsAuth` as metadata without any auth runtime.
9. **`job-pipeline.toml` compatibility.** The daemon still loads `job-pipeline.toml`. `discovery.toml` is a legacy file not loaded by Rust. Confirm before deleting it. `job-pipeline.example.toml` mentions `discovery.toml` in its header and needs correction.
10. **Dashboard retained controls.** The plan keeps company cards, per-company `List`, `Fetch`, `Parse`, `Score`, `Run All`, archive controls, job rating, fit details, description, posting link, pipeline run status/log panel, toasts, and auto-refresh. If the user wants any applied/status marker from an external agent, the dashboard API and UI need a new read-only field; do not reintroduce application state tables.

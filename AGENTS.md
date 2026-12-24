# jobdesk

Local job discovery, selection, and scoring workspace written in Rust.

## Layout

- `packages/job-pipeline`: job listing, fetching, parsing, scoring pipeline and job store.
- `packages/companies`: one folder per company with job source implementations and registry. Company folder: `src/companies/<slug>/mod.rs` and optional `provider.rs`. Job application automation lives in `.opencode/skills/apply-careful` and `.opencode/skills/apply-quick`.
- `packages/chrome`: minimal headless Chrome DOM dump for JavaScript-rendered providers.
- `packages/dashboard`: static dashboard assets.
- `apps/daemon`: local HTTP API, pipeline workers, archive worker, and dashboard server.
- `profile.md`, `resumes/`, `fonts/`: apply inputs for the `apply-careful` and `apply-quick` skills; not read by the daemon.
- `.opencode/skills/apply-careful`: AppleScript page read and JS fill workflow for exploring an unverified company application flow and recording apply-notes.
- `.opencode/skills/apply-quick`: fast application workflow using verified company apply-notes.
- `.opencode/apply/scripts`: reusable AppleScript and JS helpers for Chrome window control, page reads, JS evaluation, and file uploads.
- `.opencode/commands/apply.md`: pending job application command that routes each job to `apply-quick` when notes are verified and `apply-careful` otherwise.
- `apply-notes/<company>.md`: verified flow, field mapping, missteps, and blockers for each company.
- `applied/`: one Markdown record per applied job with the application URL and filled fields.
- `data/jobdesk.sqlite`: job pipeline store.

## Package rules

- Every package exposes a narrow public interface from `src/lib.rs`.
- Keep implementation modules private. Do not expose database, filesystem, HTTP, or browser implementation types.
- Keep validation inside the package that owns the rule.
- Do not add unit tests.
- Prefer Rust for all logic. Shell out only where Chrome requires it.

## Commands

- `cargo check --workspace`
- `cargo run -q --bin jobdesk-daemon`

## Environment

- `JOBDESK_DB`, default `data/jobdesk.sqlite`
- `JOBDESK_BIND`, default `127.0.0.1:4173`
- `CHROME_BIN`, optional Chrome binary override for DOM dump

## Job pipeline config

- `job-pipeline.toml`: candidate profile, data path, scoring provider, and archive window. Copy `job-pipeline.example.toml` to start.

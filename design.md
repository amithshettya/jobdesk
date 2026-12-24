# jobdesk Design

jobdesk is a local job discovery, selection, and scoring workspace. The daemon serves the dashboard and HTTP API on `JOBDESK_BIND`, default `127.0.0.1:4173`. The job pipeline lists jobs per company, fetches raw job pages, parses text, scores jobs against the candidate profile, and stores results in `data/jobdesk.sqlite`. The dashboard shows companies and ranked jobs.

Pending applications are stored as a queue with status values `pending`, `in_progress`, `applied`, `failed`, and `blocked`. Auth flows, browser form automation, and submission tracking are outside this codebase. An external agent owns application submission and updates pending status through the daemon API.

## Runtime packages

```text
jobdesk-job-pipeline    job models, CompanyJobSource contract, store, pipeline, scoring
jobdesk-companies       one folder per company, CompanyIntegration contract, job source registry
jobdesk-chrome          minimal headless CDP DOM dump for Meta job pages
jobdesk-dashboard       static dashboard assets
apps/daemon             HTTP API, pipeline workers, archive worker, dashboard server
```

Dependency direction is strict. `jobdesk-chrome` has no dependency on `jobdesk-job-pipeline` or company code. `jobdesk-job-pipeline` has no dependency on `jobdesk-chrome`. `jobdesk-companies` depends on `jobdesk-job-pipeline` and `jobdesk-chrome`. `apps/daemon` depends on `jobdesk-companies`, `jobdesk-job-pipeline`, and `jobdesk-dashboard`.

## Company modules

One folder under `packages/companies/src/companies/<slug>` owns everything specific to a company. `mod.rs` exposes a `CompanyIntegration` with company metadata, lifecycle status, and a `CompanyJobSource` source factory. Custom scrapers live in that folder as `provider.rs` and implement `list`, `fetch`, and `parse` through `CompanyJobSource`. Shared ATS providers such as Greenhouse live under `packages/companies/src/providers`. Apply automation lives in `.opencode/skills/apply-careful` and `.opencode/skills/apply-quick`, which read the live page through AppleScript helpers under `.opencode/apply/scripts`, craft a JS fill script for that job, and write an applied record under `applied/`. The `apply-careful` skill owns the first application for a company and records the verified flow, field mappings, and missteps in `apply-notes/<company>.md`. The `apply-quick` skill reads verified notes and applies efficiently on the first try. The `/apply` command routes each pending job to `apply-quick` when the company notes are verified and `apply-careful` otherwise. Company resumes remain under `resumes/<slug>/`. `CompanyRegistry::runtime` exposes only `Verified` companies to the daemon. `CompanyRegistry::all` includes every module for authoring.

## Job pipeline

Stages are `list-jobs`, `fetch-job-pages`, `parse-jobs`, `score-jobs`, `archive-old-jobs`, and `all`. Jobs move through listed, fetched, parsed, scored, and archived states in SQLite. Scoring uses the configured OpenRouter or DeepSeek provider in `job-pipeline.toml`.

The API exposes:

```text
GET  /
GET  /api/companies
POST /api/pipeline-runs
GET  /api/pipeline-runs/latest
POST /api/companies/{company}/run/{stage}
POST /api/archive
GET  /api/jobs?company=<slug>
GET  /api/pending
POST /api/pending
POST /api/pending/{company}/{job_id}/status
```

`POST /api/companies/{company}/run/{stage}` accepts an optional JSON body with `limit` and `job_id`. Validation enforces limit 1 to 100 and allows `job_id` only for fetch, parse, score, and all stages.

## Chrome usage

`jobdesk-chrome` launches headless Chrome with a temporary profile, connects over CDP, waits for page load or a provider predicate, and returns rendered HTML. It exists only for providers such as Meta that render job data with JavaScript. It does not own profiles, cookies, form filling, or apply automation. The `apply-careful` and `apply-quick` skills own those through AppleScript and the user's Chrome.

## Dashboard

Company cards expose List, Fetch, Parse, Score, Run All, and Archive controls. Jobs show title, metadata, description, match score, positives, negatives, an Open posting link, and an Apply button that adds the job to the pending queue. The dashboard has no blockers, login UI, or job log.

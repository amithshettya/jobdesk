---
name: apply-quick
description: Apply quickly to one jobdesk job by job id using verified apply-notes for the company, with minimal exploration and an applied record.
---

Apply to one job quickly in `/Users/amithshetty/Repository/jobdesk`. Work only inside this repo plus temp files. Read `AGENTS.md` and `profile.md`.

## Input

Require exactly one job id argument:

```text
/apply-quick <job_id>
```

Reject missing or extra arguments with a usage message before side effects. If the job id matches more than one pending company, stop and report the ambiguous matches.

## Verified notes required

Resolve the job id through the daemon API. Get `company`, `job_id`, `job_url`, and `title`. Read `apply-notes/<company>.md`.

Stop before browser work if the notes are missing or `Status` is not `verified`. Tell the user to run `apply-careful <job_id>` for that company. Do not explore the application flow from scratch.

## Daemon

Use `JOBDESK_URL`, default `http://127.0.0.1:3000`.

```bash
curl -sS "$JOBDESK_URL/api/pending"
```

If the daemon is not running, start it with `cargo run -q --bin jobdesk-daemon`.

Find the record with matching `job_id` in `/api/pending`. If absent, find it in `GET /api/jobs`, then create the pending record with:

```bash
curl -sS -X POST "$JOBDESK_URL/api/pending" \
  -H 'content-type: application/json' \
  -d '{"company":"<company>","job_id":"<job_id>"}'
```

Do not apply again when the pending status is `applied`. Set status `in_progress` before browser work:

```bash
curl -sS -X POST "$JOBDESK_URL/api/pending/<company>/<job_id>/status" \
  -H 'content-type: application/json' \
  -d '{"status":"in_progress"}'
```

Allowed statuses are `pending`, `in_progress`, `applied`, `failed`, and `blocked`.

## Resume

Use `resumes/<company>/Amith_Shetty.pdf`. If it is missing, compile `resumes/<company>/Amith_Shetty.typ` with typst using `fonts/`. Never upload one company's resume to another company.

## AppleScript helpers

Helpers live in `.opencode/apply/scripts/`:

- `chrome_window.applescript open <url>` opens a dedicated Chrome window and prints its window id.
- `chrome_window.applescript close <window-id>` closes that window.
- `chrome_eval.applescript <js-file> <window-id> [arg]` runs a JavaScript file in that Chrome window and prints the result. Write crafted JS to temporary files, never to `osascript -e`.
- `chrome_upload.applescript <window-id> <css-selector> <file-path>` attaches a local file through Chrome's native file picker and verifies `input.files[0].name`.
- `read_form.js` is the page reader. Run it through `chrome_eval.applescript` to get JSON with URL, title, body text, iframes, inputs, selects, textareas, comboboxes, checkboxes, radios, file inputs, buttons, and errors.

If Chrome blocks JavaScript from Apple Events, report that View > Developer > Allow JavaScript from Apple Events must be enabled. Do not enable it silently, and do not log secrets.

## Workflow

1. Parse the job id, resolve the pending record and company, check the company resume, read the verified notes, and set status `in_progress`.
2. Open the job URL with `chrome_window.applescript open`. Keep the returned window id.
3. Use the notes `Fast path`, `Field mapping`, and `Missteps` sections with the helpers. Reuse the documented selectors and event patterns. Read the page once with `read_form.js` to confirm the documented controls exist, then fill, upload, verify, submit, and confirm. Extract the job location from the job description or job page header for location fields and the applied record.
4. Still verify every required input, select, combobox, radio group, checkbox, resume file, and page error before submission. Re-read the page for any job-specific custom questions. Fill from confirmed `profile.md` values only. Never invent legal, work authorization, sponsorship, demographic, eligibility, or custom answers.
5. Upload `resumes/<company>/Amith_Shetty.pdf` with `chrome_upload.applescript` using the documented file input selector. Re-read the page and confirm the file input reports `Amith_Shetty.pdf`.
6. Submit with crafted JS that clicks the final submit control. Poll the page until a confirmation URL or confirmed submission text appears. If no confirmation appears, do not mark `applied`.
7. On confirmation, set pending status `applied` through the daemon API.
8. Write `applied/<company>/<job_id>.md` with the actual filled values read back from the form.
9. Update `Last applied job` in `apply-notes/<company>.md` if the flow stayed verified, and close only the tracked Chrome window.

## Drift and blockers

If the page differs from the notes:

- Fix the immediate issue if it is a small selector or timing drift.
- Mark `blocked` on login, password, OTP, CAPTCHA, account creation, email verification, or a missing confirmed answer. Report the exact manual step or question.
- After the attempt, update `apply-notes/<company>.md` with the new selector, question, or misstep. Record every new selector, failed attempt, and fix.

On failure, set status `failed` unless blocked, close the window, and report the exact error. Never log passwords, OTP codes, login values, or cookies.

## Applied record format

Write one Markdown file per applied job at `applied/<company>/<job_id>.md`:

```markdown
# <company> - <title>

- Company: <company>
- Job ID: <job_id>
- URL: <job_url>
- Location: <job location read from the job description>
- Applied at: <ISO-8601 UTC timestamp>
- Status: applied
- Confirmation: <confirmation text or URL>
- Resume: resumes/<company>/Amith_Shetty.pdf

## Filled fields

| Field | Value |
|---|---|
| <label> | <value> |
```

Include every field that was filled, including dropdowns, radio groups, checkboxes, and the uploaded resume filename.

## Reporting

End with the job id, company, title, URL, final status, confirmation evidence, applied record path, notes path, and any drift or blocker found.

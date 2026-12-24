---
name: apply-careful
description: Apply carefully to one jobdesk job by job id, exploring an unverified company application flow, recording apply-notes, and writing the applied record.
---

Apply to one job carefully in `/Users/amithshetty/Repository/jobdesk`. Work only inside this repo plus temp files. Read `AGENTS.md`, `profile.md`, and `apply-notes/README.md`.

## Input

Require exactly one job id argument:

```text
/apply-careful <job_id>
```

Reject missing or extra arguments with a usage message before side effects. If the job id matches more than one pending company, stop and report the ambiguous matches.

## When careful applies

Read `apply-notes/<company>.md` after resolving the company. Use this skill when the notes are missing, `Status: unverified`, `Status: explored-to-blocker`, or the user explicitly asks to re-explore and update the notes.

If the notes already say `Status: verified`, stop and tell the user to use `apply-quick <job_id>` unless the user explicitly asks to re-explore and update the notes.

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

1. Parse the job id, resolve the pending record and company, check the company resume, read `apply-notes/<company>.md`, and set status `in_progress`.
2. Open the job URL with `chrome_window.applescript open`. Keep the returned window id.
3. Read the page with `read_form.js` through `chrome_eval.applescript`. Repeat after `sleep 2` while the page is still loading. Extract the job location from the job description or job page header (for example city, state, country, or Remote) and carry it into location-related form fields and the applied record.
4. If the page is a login, password, OTP, CAPTCHA, email verification, or account creation wall, set status `blocked`, tell the user the exact manual step, close the window, and stop. Never log passwords, OTP codes, login values, or cookies.
5. If an Apply, Apply now, Next, or Continue control must be clicked, craft a temporary JS file using deterministic selectors from the page read, run it through `chrome_eval.applescript`, and re-read the page. For an embedded application iframe, navigate to the iframe URL identified by the reader and re-read the page.
6. Craft a temporary JS file that fills the form from confirmed values in `profile.md` only. Use stable ids, names, labels, or visible text from the read output. Dispatch the events React and plain forms require. Never invent legal, work authorization, sponsorship, demographic, eligibility, or custom answers. If a required field has no confirmed answer, leave it blank, collect a blocker, set status `blocked`, close the window, and report the exact question.
7. Upload `resumes/<company>/Amith_Shetty.pdf` with `chrome_upload.applescript` using the file input selector from the page read. Re-read the page and confirm the file input reports `Amith_Shetty.pdf`.
8. Re-read the page and verify every required input, select, combobox, radio group, checkbox, resume file, and page error. Repair with another crafted JS file until verification passes. Do not submit with missing required fields or page errors.
9. Submit by crafting and running a JS file that clicks the final submit control. Poll the page until a confirmation URL or confirmed submission text appears. If login, CAPTCHA, or another wall appears, mark `blocked`. If no confirmation appears, do not mark `applied`.
10. Only after confirmation, set pending status `applied` through the daemon API.
11. Create `applied/<company>/<job_id>.md` with the job URL, company, job id, title, job location from the description, applied timestamp, confirmation evidence, resume path, and a table of every field label and value actually filled. Use the actual values read back from the form.
12. Close the dedicated Chrome window. On failure, set status `failed` unless blocked, close the window, and report the exact error.

## Exploration record

While exploring, record:

- every page URL, redirect, and iframe URL
- exact selectors, labels, option text, and wait times that worked
- every failed attempt and the fix
- login, OTP, CAPTCHA, account creation, or email verification walls
- required questions and whether `profile.md` has a confirmed answer
- resume upload behavior and verification method
- final submit control and confirmation URL or text

After the attempt, update or create `apply-notes/<company>.md` using the schema in `apply-notes/README.md`. Set `Status: verified` only after confirmed submission. Use `Status: explored-to-blocker` when a wall or missing answer stopped it. Fill the `Fast path`, `Field mapping`, `Missteps`, `Blockers`, and `Next explorer TODO` sections with concrete details for the next agent.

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

End with the job id, company, title, URL, final status, confirmation evidence, applied record path, notes path, and any blocker, failure reason, or key missteps recorded.

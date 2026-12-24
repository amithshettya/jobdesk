# Apply job skill plan

## Goal

Replace per-company AppleScript automation with one agent skill that takes a job id, inspects the live application page through AppleScript, crafts a JavaScript fill script for that page, verifies the filled form, submits it, and records the applied job.

## Implementation

- [x] Add ``.opencode/skills/apply-careful/SKILL.md` and `.opencode/skills/apply-quick/SKILL.md`` with the job id lookup, job location reading from the description, safety rules, AppleScript helper usage, fill and verify loop, submission confirmation, status updates, and applied record format.
- [x] Add reusable AppleScript helpers under `.opencode/apply/scripts/`:
  - `chrome_window.applescript` opens, activates, and closes the dedicated Chrome window.
  - `chrome_eval.applescript` executes a JS file in that window and returns the result.
  - `chrome_upload.applescript` attaches the company resume through the native file picker and verifies the file input.
  - `read_form.js` reads page metadata, iframes, fields, options, buttons, errors, and body text.
- [x] Add `applied/` with one Markdown record per applied job containing the URL, job location, and every filled field value.
- [x] Update `.opencode/commands/apply.md`, `AGENTS.md`, and `design.md` to use the generic skill.
- [x] Remove the old per-company Datadog AppleScript and JS assets.
- [x] Test the skill end to end on one pending job id and verify the pending status, confirmation evidence, and applied record file.
- [x] Add `apply-notes/<company>.md` for every company with observed behavior, field mappings, missteps, blockers, and next exploration TODOs. Datadog is verified from the live test.
- [x] Add ``apply-careful` skill for first-time company exploration and note creation.
- [x] Add ``apply-quick` skill for repeat application using verified company notes.

## Test command

```text
/apply-careful <job_id>
```

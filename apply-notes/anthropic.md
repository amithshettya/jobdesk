# Anthropic apply notes

- Company: anthropic
- ATS: Greenhouse board `anthropic`
- Status: unverified
- Verified: no
- Last applied job: none
- Resume: resumes/anthropic/Amith_Shetty.pdf

## Observed

- Job URL pattern: `https://job-boards.greenhouse.io/anthropic/jobs/<id>`.
- Initial HTML exposes Greenhouse application fields directly: `first_name`, `last_name`, `email`, `country` combobox, `phone`, `resume`, plus custom `question_*` fields.
- Example observed required custom fields include a select, `Why Anthropic?` textarea, and location/authorization questions. `profile.md` has no confirmed answer for `Why Anthropic?` and some custom selects.

## Fast path

Not verified. Use `apply-careful` first.

## Field mapping

Common fields match Greenhouse ids: `#first_name`, `#last_name`, `#email`, `#phone`. Re-read each job because custom question ids change.

## Missteps

- Do not submit when a required free-text question such as `Why Anthropic?` has no confirmed profile answer. Mark `blocked` and report the exact question.

## Blockers

- Expected blocker: missing confirmed answers for Anthropic-specific custom questions.

## Next explorer TODO

- Inspect live rendered form after selecting a job.
- Confirm whether country is required and map its exact option text.
- Record all required custom question ids and labels.
- Determine if the form is direct or embedded.

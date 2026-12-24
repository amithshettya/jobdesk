# Meta apply notes

- Company: meta
- ATS: custom metacareers.com
- Status: unverified
- Verified: no
- Last applied job: none
- Resume: resumes/meta/Amith_Shetty.pdf

## Observed

- Job URL pattern: `https://www.metacareers.com/profile/job_details/<id>`.
- Meta pages are JavaScript-rendered; existing provider uses headless Chrome DOM dump.

## Fast path

Not verified. Use `apply-careful` first.

## Field mapping

Not verified.

## Missteps

- Expect login, account creation, or email verification before application. If a wall appears, mark `blocked` with the exact manual step and stop.
- Do not rely on curl. Render in Chrome and use `read_form.js`.

## Blockers

Likely login/account wall. Requires exploration.

## Next explorer TODO

- Open a live job, click Apply, record login or form state.
- If form is reachable, map fields, confirmed profile answers, resume upload, and confirmation.

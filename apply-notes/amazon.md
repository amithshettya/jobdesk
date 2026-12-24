# Amazon apply notes

- Company: amazon
- ATS: custom amazon.jobs
- Status: unverified
- Verified: no
- Last applied job: none
- Resume: resumes/amazon/Amith_Shetty.pdf

## Observed

- Job URL pattern: `https://www.amazon.jobs/en/jobs/<id>/<slug>`.
- Job search API provides id and job path. Application flow likely redirects to Amazon account sign-in or an application portal.

## Fast path

Not verified. Use `apply-careful` first.

## Field mapping

Not verified.

## Missteps

- Expect login, account creation, OTP, or email verification. If any wall appears, mark `blocked` with the exact manual step and stop.

## Blockers

Likely account/login wall. Requires exploration.

## Next explorer TODO

- Click Apply on a live job and record redirect URL and page state.
- If login blocks, record exact URL and required manual action.
- If a form is reachable, map all fields and resume upload.

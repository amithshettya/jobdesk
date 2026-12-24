# Google apply notes

- Company: google
- ATS: custom Google Careers application wizard
- Status: verified
- Verified: 2026-12-25
- Last applied job: 97472707926336198
- Resume: resumes/google/Amith_Shetty.pdf
- Applied record: applied/google/97472707926336198.md

## Fast path

1. Open the job URL with `chrome_window.applescript open`. Example: `https://www.google.com/about/careers/applications/jobs/results/<id>-<slug>`.
2. Read the page with `read_form.js`. Extract the location from the job header. For job `97472707926336198`, header location was `New York, NY, USA` and level was `Mid`.
3. Click the Apply anchor with id `apply-action-button` using crafted JS. It navigates to `/about/careers/applications/apply?jobId=...`, then redirects to `/applications/apply/<uuid>/role`.
4. Google shows a step wizard: `Careers profile`, `Role Information`, `Voluntary self-identification`, `Review & apply`. The signed-in Google account is `amithshettya@gmail.com`. Careers profile was already Completed and included resume `Amith_Shetty.pdf`, legal name, address, email, phone, website, education, work history, Alphabet question, and skills.
5. Role Information:
   - Preferred Location defaulted to `New York, NY, USA` and was valid. Re-read to confirm it matches the job header location.
   - Answer all visible minimum qualification radio groups `Yes` using confirmed `Any experience requirement question = Yes` from `profile.md`.
   - Answer `WorkAuthEligibleQuestion` `Yes`.
   - Answer `WorkAuthSponsorQuestion` `Yes`.
6. Voluntary self-identification:
   - Gender: `I choose not to disclose`.
   - Race / ethnic group: `Asian`.
   - Protected veteran status: `I am not a protected veteran`.
   - Disability: `I do not want to answer`.
7. Click `Next` after each step. On Review, check the privacy consent checkbox. The consent checkbox re-renders after checking and gets a new id, so verify a visible checked checkbox and that `Apply` is enabled.
8. Click `Apply`. Wait for redirect to `https://www.google.com/about/careers/applications/dashboard`. Confirm the job title appears under Submitted with status `Submitted` and `Updated 1 second ago`.
9. Set pending status `applied`, write `applied/<company>/<job_id>.md`, close only the tracked Chrome window.

## Field mapping

Review page values from the verified job:

| Field | Value |
|---|---|
| Resume | `Amith_Shetty.pdf` from `resumes/google/Amith_Shetty.pdf` |
| Legal name | `Amith Ananth Shetty` |
| Address | `590 S Elm St, Champaign, IL 61820, United States` |
| Email | `amithshettya@gmail.com` |
| Phone | `+1 4124302038` |
| Website | `http://github.com/amithshettya` |
| Preferred location | `New York, NY, USA` |
| All six minimum qualification radio groups | `Yes` |
| Legally eligible to work in country of employment | `Yes` |
| Require Google sponsorship for work authorization | `Yes` |
| Privacy policy consent | checked |
| Gender | `I choose not to disclose` |
| Race / ethnic group | `Asian` |
| Protected veteran status | `I am not a protected veteran` |
| Disability self-identification | `I do not want to answer` |

## Missteps

- Google Angular Material radio, checkbox, and Next controls ignore plain JS `.click()` for form validation. The DOM may show checked while Angular keeps the step invalid and resets the form on Next. Use JS only to focus the visible control, then send a trusted Space key with `osascript -e 'tell application "System Events" to key code 49'`.
- Google re-renders form controls after each click and changes element ids. Frontend ids changed repeatedly, for example `c150` became `c188`, then `c561`, then `c599`. Never cache ids across actions. Query fresh by visible label text or current group.
- Hidden duplicate form groups exist in the DOM from earlier states. Plain queries hit hidden copies. Filter to elements with a visible ancestor by checking `getBoundingClientRect()` width and height and `display`/`visibility`.
- Next stayed disabled until all visible Angular form state updated through trusted key events. Clicking labels or dispatching untrusted input events did not register.
- On the review page, the privacy consent checkbox id changed from `c4` to `c37` after checking. Verify checked state and `Apply` enabled state after the click.
- Confirmation is not a thank-you page. Google redirects to `/applications/dashboard`. Confirm by finding the job title row with `Submitted` and `Updated ... ago`.
- Dashboard showed a warning after submission: `You can't submit an application at this time. You've reached the limit of 3 applications in a 30 day window.` The submitted row still appeared as Submitted. Future Google applications may hit the 30-day limit. Check the dashboard warning before starting another Google job and mark `blocked` if the limit prevents submission.
- Use System Events keyboard events, not `System Events click at`. This machine denied assistive access for `click at`, while `key code 49` worked.
- Do not close other Chrome windows. Close only the job window id from `chrome_window.applescript`.

## Blockers

- Account-level Google Careers limit: 3 applications in a 30 day window. Current verified submission was the 3rd recent application and the dashboard now displays the limit warning. This limit is accepted. A future Google job remains blocked by the account limit until the window resets; do not attempt to bypass it.
- If a future job has questions not listed above without confirmed `profile.md` answers, mark `blocked` and report the exact question.

## Next explorer TODO

- Record the date the 30-day Google limit resets and retry then.
- Verify selector stability for another Google job role step and volunteer step.
- If the Google Careers profile loses its resume, locate the resume upload field in the Careers profile step and record its selector.
- Record any job-specific questions beyond the minimum qualification and work authorization groups.

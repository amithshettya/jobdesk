# OpenAI apply notes

- Company: openai
- ATS: Ashby job board
- Status: verified
- Verified: 2026-12-25
- Last applied job: 1d386acc-5fe0-44ed-b288-a6b1b891c9a8
- Resume: resumes/openai/Amith_Shetty.pdf
- Applied record: applied/openai/1d386acc-5fe0-44ed-b288-a6b1b891c9a8.md

## Fast path

Verified on job `1d386acc-5fe0-44ed-b288-a6b1b891c9a8` (`Software Engineer, Traffic Infrastructure`, location `San Francisco; Seattle`, On-site) on 2026-12-25:

1. Open `https://jobs.ashbyhq.com/openai/<uuid>` with `chrome_window.applescript open`. Wait about 3 seconds, then read with `read_form.js`.
2. Click the link/button with text `Apply for this Job`. It navigates to `https://jobs.ashbyhq.com/openai/<uuid>/application`.
3. Wait about 3 seconds and read with `read_form.js`. The application page is client-rendered; no iframe. Title is `<role> @ OpenAI`.
4. Fill text inputs with the native value setter plus `InputEvent('input', {bubbles:true, inputType:'insertText', data:value})`, `change`, and `blur()`:
   - `#_systemfield_name` Legal Name: `Amith Ananth Shetty`
   - Preferred Name text input (UUID id, find by label): `Amith`
   - `#_systemfield_email` Email: `amithshettya@gmail.com`
   - `input[type="tel"]` Phone Number: `4124302038`
5. Location combobox: set the `input.ashby-application-form-input-autocomplete` value to `Champaign, Illinois, United States`, dispatch `input` and `change`, wait about 2 seconds, then click the visible `[role=option]` with exact text `Champaign, Illinois, United States`.
6. Start date: focus and click the required `input.ashby-application-form-input-date` (`When can you start a new role?`, placeholder `Pick date...`). The `react-datepicker` opens on the current month. Click `.react-datepicker button[data-direction="next"]` once for the next month, wait about 1 second, then click the `.react-datepicker__day` whose `aria-label` contains `January 24th, 2027`. Re-read the input after the popup closes; it formats as `01/24/2027`.
7. Yes/No groups are `button.ashby-application-form-input-yesno-option` with `data-option="yes"` or `"no"` inside the field entry containing the question label. Click `Yes` for:
   - `Are you authorized to work in the country where the job is located?`
   - `Will you now or in the future require sponsorship for employment visa status in this country?`
   - `Are you able to work from our US office three days per week?`
   Verify each question's Yes button gets `aria-pressed="true"` after the state update.
8. Checkboxes: click the visible checkbox input for each required label:
   - `I acknowledge that I have opened, read, and understood the Arbitration Agreement...`
   - `I confirm I have read the above.`
9. Veteran Status optional radio: click `I am not a protected veteran`.
10. Resume: the page has two file inputs. The first unlabeled input is the resume-autofill uploader. Upload `resumes/openai/Amith_Shetty.pdf` with `chrome_upload.applescript <window-id> '#_systemfield_resume' <absolute-resume-path>`. Verify `read_form.js` reports `files: ["Amith_Shetty.pdf"]` on `#_systemfield_resume` and body text contains `Amith_Shetty.pdf`.
11. Re-read with `read_form.js` and verify every required field, selected Yes/No button, checked checkbox, selected veteran radio, date value `01/24/2027`, and no errors.
12. Click the button with exact text `Submit Application`. Wait about 4 seconds. Confirmation text on the same `/application` URL: `Success Your application was successfully submitted. We'll contact you if there are next steps.`
13. Set pending status `applied`, write `applied/openai/<job_id>.md`, update `Last applied job`, and close only the tracked Chrome window.

## Field mapping

| Field | Value |
|---|---|
| Legal Name | `Amith Ananth Shetty` |
| Preferred Name (if applicable) | `Amith` |
| Email | `amithshettya@gmail.com` |
| Phone Number | `4124302038` |
| Where are you currently located? | `Champaign, Illinois, United States` |
| When can you start a new role? | `01/24/2027` (30 days from application date 2026-12-25) |
| Are you authorized to work in the country where the job is located? | `Yes` |
| Will you now or in the future require sponsorship for employment visa status in this country? | `Yes` |
| Are you able to work from our US office three days per week? | `Yes` |
| Applicant Arbitration Agreement Acknowledgement | Checked |
| Certification checkbox `I confirm I have read the above.` | Checked |
| Veteran Status | `I am not a protected veteran` |
| Additional Information | leave blank |
| Resume | `resumes/openai/Amith_Shetty.pdf` -> `Amith_Shetty.pdf` |

Field ids that are UUIDs can differ across jobs. Prefer visible labels and stable `_systemfield_*` ids.

## Missteps

- Ashby job page has no form fields until `Apply for this Job` is clicked.
- The application page has two file inputs. The first unlabeled one is the resume-autofill uploader; the required application field is `#_systemfield_resume`.
- The startup first attempt on 2026-12-25 was marked `blocked` because `profile.md` lacked confirmed answers for start date, office attendance three days per week, and the Arbitration Agreement acknowledgement. Amith confirmed all three: start date 30 days from the application date, office attendance Yes, arbitration Yes. Profile was updated.
- The react-datepicker month title can lag one event tick after clicking Next. Wait about 1 second before selecting the day.
- The date input appears empty immediately after clicking the day; wait for the popup to close and re-read, then shows `01/24/2027`.
- Do not invent answers for required custom questions. Mark `blocked` and list every unanswered required question.
- The application page states an account limit: candidates may not apply more than 5 times in any 180 day span.

## Blockers

None for this job. The submission was accepted as the verified application. The page states an account limit of 5 applications in any 180 day span. If a future OpenAI job adds required custom questions without confirmed `profile.md` answers, mark `blocked` and report the exact question.

## Next explorer TODO

- Confirm whether the 5-applications-in-180-days limit blocks future OpenAI applications and record the date the window resets.
- Check whether field ids that are UUIDs stay stable across jobs or always require label lookup.
- Record any job-specific custom questions added on other OpenAI roles.

# Datadog apply notes

- Company: datadog
- ATS: Greenhouse embedded iframe
- Status: verified
- Verified: 2026-12-25
- Last applied job: 3851927
- Resume: resumes/datadog/Amith_Shetty.pdf
- Applied record: applied/datadog/3851927.md

## Fast path

1. Open the job URL with `chrome_window.applescript open`. Example: `https://careers.datadoghq.com/detail/<job_id>/?gh_jid=<job_id>`.
2. Read the page with `read_form.js`. Find the iframe whose `src` contains `job-boards.greenhouse.io/embed/job_app` and `for=datadog`. Navigate the same window with crafted JS: `location.href = <iframe src>`.
3. Wait 4 to 5 seconds, then read with `read_form.js` again. Confirm title contains `Job Application for`.
4. Fill text inputs with the native value setter, `InputEvent('input', {bubbles:true,inputType:'insertText',data:value})`, `change` event, and `blur()`. Values: `#first_name` `Amith Ananth`, `#last_name` `Shetty`, `#preferred_name` `Amith`, `#email` `amithshettya@gmail.com`, `#phone` `4124302038`, `#question_50497776` `https://linkedin.com/in/amithshettya`, `#question_50497777` blank.
5. Select each React-select combobox by dispatching pointer and mouse events at the `.select__control` center: `pointerdown`, `mousedown`, `pointerup`, `mouseup`, `click`; wait 0.55 to 0.7 seconds; click the visible `.select__option` with the same mouse sequence; wait 0.45 seconds.
6. Select every US city option on `#question_50497781[]` one at a time and reopen the menu each time: `Atlanta`, `Boston`, `Chicago`, `Denver`, `New York City`, `Pittsburgh`, `Remote`, `Salt Lake City`, `San Francisco`, `San Jose (Campbell)`, `Seattle`.
7. Upload `resumes/datadog/Amith_Shetty.pdf` with `chrome_upload.applescript <window-id> '#resume' <absolute-resume-path>`.
8. Re-read with `read_form.js` and verify required fields, `Amith_Shetty.pdf` in body text, and no errors. Then select optional `race` `Asian` if still blank.
9. Click the `Submit application` button with crafted JS: `button.click()`.
10. Poll until URL contains `/embed/job_app/confirmation` or body contains `Thank you for applying`. Confirmation text: `Thank you for applying. We've received your application.`
11. Set pending status `applied`, write `applied/<company>/<job_id>.md`, close only the tracked Chrome window.

## Field mapping

| Selector | Label | Value |
|---|---|---|
| `#first_name` | First Name | `Amith Ananth` |
| `#last_name` | Last Name | `Shetty` |
| `#preferred_name` | Preferred First Name | `Amith` |
| `#email` | Email | `amithshettya@gmail.com` |
| `#phone` | Phone | `4124302038`; React formats to `(412) 430-2038` after a short delay |
| `#country` | Country | `United States +1`; displays `+1` |
| `#question_50497776` | LinkedIn Profile | `https://linkedin.com/in/amithshettya` |
| `#question_50497777` | Website | leave blank |
| `#question_50497778` | Certification question | `Yes` |
| `#question_50497779` | Privacy policy consent | `Yes` |
| `#question_50497780` | Work authorisation question | `Yes, but I will need sponsorship in the future.` |
| `#question_50497781[]` | In what cities are you available to work? | all US options plus Remote, listed above |
| `#question_50497782` | How did you hear about this opportunity? | `LinkedIn (Job Posting)` |
| `#gender` | Gender | `Decline To Self Identify` |
| `#hispanic_ethnicity` | Are you Hispanic/Latino? | `No` |
| `#race` | Please identify your race | `Asian` |
| `#veteran_status` | Veteran Status | `I am not a protected veteran` |
| `#resume` | Resume/CV | `resumes/datadog/Amith_Shetty.pdf` |

Question ids are form question ids on the Datadog Greenhouse board. Re-read each new job page before filling and confirm ids still match.

## Missteps

- Direct `input.click()` and `showPicker()` on `#resume` do not open the Chrome file picker without user activation. Use `chrome_upload.applescript`: it falls back to focusing the visible `Attach` button and sending a trusted Space key.
- Do not press Space on the `Dropbox` button. `[data-testid="resume-dropbox"]` opens Dropbox sign-in windows. Use the button with exact text `Attach`.
- Greenhouse removes `input[type=file]` after upload. Do not verify by querying `#resume` again. Verify `Amith_Shetty.pdf` in `document.body.innerText` or `Remove file` button presence. Poll because the UI update can lag.
- Synthetic `keydown` and `input` events do not open React-select menus. Use pointer and mouse event sequences on `.select__control`, wait, then click `.select__option`.
- Opening multiple comboboxes without selecting or closing leaves stale `.select__option` nodes in the DOM. Scope option reads to visible options with `getClientRects().length > 0`, or reload the iframe if state is dirty.
- The city combobox is multi-value but closes after each click. Reopen it for every city.
- `race` was absent from the initial `read_form.js` combobox list and appeared after filling other fields. Re-read before final verification and select `Asian`.
- The phone input value remains raw digits briefly, then React formats it. Verify after delay.
- Do not close other Chrome windows after debugging extra tabs. Track the dedicated window id and close only that id.
- Do not call the script again after the form submits. Confirmation URL already indicates success.

## Blockers

None for the tested job. If a future Datadog job adds required custom questions without confirmed `profile.md` answers, mark `blocked` and report the exact question.

## Next explorer TODO

- Confirm whether question ids stay stable across other Datadog jobs.
- Record any job-specific custom questions.

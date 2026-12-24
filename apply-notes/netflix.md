# Netflix apply notes

- Company: netflix
- ATS: Netflix careers site with embedded application flow
- Status: unverified
- Verified: no
- Last applied job: none
- Resume: resumes/netflix/Amith_Shetty.pdf

## Observed

- Job URL pattern: `https://explore.jobs.netflix.net/careers/job/<id>`.
- Page has an `APPLY NOW` button and an invisible reCAPTCHA iframe. Cookie preference center controls may be present.
- Job search confirms US and non-US roles; filter US roles before applying.

## Fast path

Not verified. Use `apply-careful` first.

## Field mapping

Known confirmed Netflix answers in `profile.md`: currently working for Netflix as contractor `No`, worked for Netflix or subsidiary in past `No`, 2 years large-scale infrastructure/distributed systems experience `Yes`, 2 years distributed computing experience `Yes`, sponsorship `Yes`, work authorization `Yes`.

## Missteps

- Do not click cookie preference controls. Use crafted JS to click the `APPLY NOW` button by exact visible text.
- If reCAPTCHA challenge blocks progress, mark `blocked` and report the manual step; never bypass CAPTCHA.

## Blockers

- reCAPTCHA is present on the page and may block submission.

## Next explorer TODO

- Click `APPLY NOW` and read the next page or iframe.
- Record all fields, questions, selectors, and resume upload behavior.
- Confirm whether login or account creation appears.

# Reddit apply notes

- Company: reddit
- ATS: Greenhouse board `reddit`
- Status: unverified
- Verified: no
- Last applied job: none
- Resume: resumes/reddit/Amith_Shetty.pdf

## Observed

- Job URL pattern: `https://job-boards.greenhouse.io/reddit/jobs/<id>`.
- Initial HTML exposes fields: `first_name`, `last_name`, `preferred_name`, `email`, `country`, `phone`, `candidate-location`, `resume`, optional `cover_letter`, LinkedIn Profile, `How did you hear about this job?`, current company, and several required React selects.
- Profile has confirmed values for current company `Cloudflare` and `How did you hear: LinkedIn (Job Posting)`.

## Fast path

Not verified. Use `apply-careful` first.

## Field mapping

Known profile values: First Name `Amith Ananth`, Last Name `Shetty`, Preferred First Name `Amith`, Email `amithshettya@gmail.com`, Phone `4124302038`, Location `Champaign, Illinois, United States`, LinkedIn `https://linkedin.com/in/amithshettya`, Current company `Cloudflare`, How heard `LinkedIn (Job Posting)`.

## Missteps

- React selects need pointer/mouse events and a delay, same pattern as Datadog.
- Re-read each job because required custom select ids and questions vary.

## Blockers

- Unknown required select questions must be mapped or marked `blocked`; do not guess legal, sponsorship, eligibility, or demographic answers.

## Next explorer TODO

- Render one Reddit job in Chrome, read form, map every required select option.
- Confirm `candidate-location` option text for Champaign.
- Verify upload selector and confirmation page.

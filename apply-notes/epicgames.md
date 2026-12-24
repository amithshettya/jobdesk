# Epic Games apply notes

- Company: epicgames
- ATS: Greenhouse embedded on epicgames.com
- Status: unverified
- Verified: no
- Last applied job: none
- Resume: resumes/epicgames/Amith_Shetty.pdf

## Observed

- Job URL pattern: `https://epicgames.com/careers/jobs/<id>?gh_jid=<id>`.
- Raw curl returned a small shell page with no form fields; render in Chrome and inspect iframes.

## Fast path

Not verified. Use `apply-careful` first.

## Field mapping

Not verified.

## Missteps

- Do not assume the form is in the top document. Read `iframes` from `read_form.js` and inspect the Greenhouse embed.

## Blockers

Unknown until explored.

## Next explorer TODO

- Render a live job page, locate the Greenhouse iframe, and read fields.
- Map required selects and custom questions from `profile.md`.
- Record resume selector and confirmation URL/text.

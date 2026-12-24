# Databricks apply notes

- Company: databricks
- ATS: Greenhouse embedded on databricks.com
- Status: unverified
- Verified: no
- Last applied job: none
- Resume: resumes/databricks/Amith_Shetty.pdf

## Observed

- Job URL pattern: `https://databricks.com/company/careers/open-positions/job?gh_jid=<id>`.
- The careers page is large and JavaScript-rendered; the Greenhouse form is expected in an iframe with `gh_jid` token.

## Fast path

Not verified. Use `apply-careful` first.

## Field mapping

Not verified.

## Missteps

- Raw curl of the Databricks page did not expose form inputs. Render in Chrome and inspect `iframes` from `read_form.js`.
- Navigate to the Greenhouse iframe URL if the top page has no form.

## Blockers

Unknown until explored.

## Next explorer TODO

- Identify iframe URL pattern and whether Data Privacy questions are required.
- Record all required fields and option labels.
- Verify resume upload selector and confirmation text.

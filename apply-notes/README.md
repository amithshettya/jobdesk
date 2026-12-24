# Company apply notes

One Markdown file per company at `apply-notes/<company>.md`.

`apply-careful` writes the first verified application flow and records every misstep. `apply-quick` reads the verified notes and applies on the first try without repeating exploration. Update the notes whenever selectors, questions, or blockers change.

## Required metadata

```markdown
- Company: <slug>
- ATS: <platform or embed>
- Status: verified | explored-to-blocker | unverified
- Verified: <YYYY-MM-DD or no>
- Last applied job: <job_id or none>
- Resume: resumes/<company>/Amith_Shetty.pdf
```

## Required sections

- Fast path: ordered steps and selectors that worked.
- Field mapping: labels or ids and confirmed profile values.
- Missteps: failed attempts and the fix.
- Blockers: manual steps or missing confirmed answers.
- Next explorer TODO: what remains unverified.

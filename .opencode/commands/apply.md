---
description: Apply to pending jobdesk jobs using apply-quick or apply-careful
---

Run the jobdesk pending-list application workflow from `/Users/amithshetty/Repository/jobdesk` with these arguments:

`$ARGUMENTS`

Parse `$ARGUMENTS` as optional company and limit forms: empty, `<company>`, `<company> <limit>`, `--limit <n>`, `--company <c>`, and `--company <c> --limit <n>`. Reject invalid limits or unknown tokens with a usage message before side effects.

For each selected job id, read `apply-notes/<company>.md`. Use the `apply-quick` skill when the notes say `Status: verified`. Use the `apply-careful` skill otherwise.

Report the job id, company, title, URL, final status, confirmation evidence, applied record path, notes path, and any blocker, failure reason, drift, or key missteps for each job.

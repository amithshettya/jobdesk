# Applied jobs

Each completed application is recorded as `applied/<company>/<job_id>.md`.

The record stores:

- the job URL, company, job id, title, and job location read from the job description
- the applied timestamp and confirmation evidence
- the company-specific resume path
- a table of every field label and value actually filled

The `apply-careful` and `apply-quick` skills write these records after the daemon pending status is set to `applied`.

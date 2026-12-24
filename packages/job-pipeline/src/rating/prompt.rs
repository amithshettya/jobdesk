use crate::rating::RatingInput;
pub fn build_prompt(input: &RatingInput) -> String {
    let profile = &input.profile;
    let job = &input.job;
    format!(
        r#"# Candidate experience
{experience}
# Candidate skills
{skills}
# Candidate preferences
{preferences}
# Match guidance
{match_guidance}
# Job description
Company: {company}
Title: {title}
Job URL: {url}
{description}
# Output
Positive
- <a>
- <b>
Negative
- <c>
- <d>
Score: <x>/100
"#,
        experience = section_or_placeholder(&profile.experience),
        skills = section_or_placeholder(&profile.skills),
        preferences = section_or_placeholder(&profile.preferences),
        match_guidance = section_or_placeholder(&profile.match_guidance),
        company = input.company, title = job.title, url = job.job_url, description = job.description.trim(),
    )
}
fn section_or_placeholder(value: &str) -> &str {
    let trimmed = value.trim();
    if trimmed.is_empty() { "(not provided)" } else { trimmed }
}

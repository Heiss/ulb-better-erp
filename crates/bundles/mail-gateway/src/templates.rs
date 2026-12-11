//! The German mail templates of the platform (KAD-08: "Vorlagen auf
//! Deutsch"). A template names its placeholders; rendering fails on a
//! missing or an unknown value, so a caller's typo shows in its tests and
//! never as a literal `{name}` in a requester's inbox. A value that goes
//! into the subject loses its line breaks (no header injection).

use crate::outgoing::Auto;

/// One template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Template {
    /// Snake-case key, such as `request_received`.
    pub key: &'static str,
    /// Subject with placeholders.
    pub subject: &'static str,
    /// Plain text body with placeholders.
    pub body: &'static str,
    /// The placeholders the template uses, each exactly once declared.
    pub placeholders: &'static [&'static str],
    /// Notification or answer to an incoming mail.
    pub auto: Auto,
}

/// Why a template does not render.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    #[error("no mail template `{0}`")]
    Unknown(String),
    #[error("mail template `{0}` needs a value for `{1}`")]
    Missing(&'static str, &'static str),
    #[error("mail template `{0}` has no placeholder `{1}`")]
    Extra(&'static str, String),
}

/// Every template, sorted by key.
pub const TEMPLATES: &[Template] = &[
    Template {
        key: "request_received",
        subject: "Ihre Anfrage ist eingegangen: {subject}",
        body: "Guten Tag,\n\n\
            vielen Dank für Ihre Nachricht. Wir haben Ihre Anfrage erhalten und unter der Nummer \
            {reference} erfasst.\n\n\
            Wenn Sie etwas ergänzen möchten, antworten Sie bitte auf diese E-Mail und lassen Sie die \
            Nummer im Betreff stehen.\n\n\
            Mit freundlichen Grüßen\n\
            {sender}\n",
        placeholders: &["subject", "reference", "sender"],
        auto: Auto::Replied,
    },
    Template {
        key: "test_mail",
        subject: "Testnachricht der Plattform",
        body: "Guten Tag,\n\n\
            diese Nachricht prüft den Mailversand der Plattform. Sie wurde von {requested_by} \
            angefordert. Sie brauchen nichts zu tun.\n\n\
            Mit freundlichen Grüßen\n\
            {sender}\n",
        placeholders: &["requested_by", "sender"],
        auto: Auto::Generated,
    },
];

/// The template `key`.
///
/// # Errors
///
/// [`TemplateError::Unknown`].
pub fn template(key: &str) -> Result<&'static Template, TemplateError> {
    TEMPLATES
        .iter()
        .find(|template| template.key == key)
        .ok_or_else(|| TemplateError::Unknown(key.to_owned()))
}

/// The placeholder names in `text`, in order, with repeats.
#[must_use]
pub fn placeholders_in(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        let name = &after[..end];
        if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            found.push(name);
        }
        rest = &after[end + 1..];
    }
    found
}

fn fill(text: &str, values: &[(&str, String)]) -> String {
    values.iter().fold(text.to_owned(), |out, (name, value)| {
        out.replace(&format!("{{{name}}}"), value)
    })
}

/// Subject and body of `template` with `values` filled in.
///
/// # Errors
///
/// [`TemplateError::Missing`] or [`TemplateError::Extra`].
pub fn render(template: &Template, values: &[(&str, &str)]) -> Result<(String, String), TemplateError> {
    for (name, _) in values {
        if !template.placeholders.contains(name) {
            return Err(TemplateError::Extra(template.key, (*name).to_owned()));
        }
    }
    for name in template.placeholders {
        if !values.iter().any(|(given, _)| given == name) {
            return Err(TemplateError::Missing(template.key, name));
        }
    }
    let one_line: Vec<(&str, String)> = values
        .iter()
        .map(|(name, value)| {
            let line: String = value.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
            (*name, line)
        })
        .collect();
    let body_values: Vec<(&str, String)> = values
        .iter()
        .map(|(name, value)| (*name, (*value).to_owned()))
        .collect();
    Ok((fill(template.subject, &one_line), fill(template.body, &body_values)))
}

/// Problems of the template list: keys that are not sorted snake case or
/// repeat, and placeholders used but not declared or declared but unused.
/// Empty when all is well.
#[must_use]
pub fn check(templates: &[Template]) -> Vec<String> {
    let mut problems = Vec::new();
    for pair in templates.windows(2) {
        if pair[0].key >= pair[1].key {
            problems.push(format!(
                "templates `{}` and `{}` are not sorted or repeat",
                pair[0].key, pair[1].key
            ));
        }
    }
    for template in templates {
        if template.key.is_empty() || !template.key.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            problems.push(format!("template key `{}` is not snake case", template.key));
        }
        let mut used = placeholders_in(template.subject);
        used.extend(placeholders_in(template.body));
        for name in &used {
            if !template.placeholders.contains(name) {
                problems.push(format!(
                    "template `{}` uses `{name}` without declaring it",
                    template.key
                ));
            }
        }
        for name in template.placeholders {
            if !used.contains(name) {
                problems.push(format!(
                    "template `{}` declares `{name}` but does not use it",
                    template.key
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
#[path = "templates_tests.rs"]
mod tests;

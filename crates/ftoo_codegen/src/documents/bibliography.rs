use super::{
    diagnostics::{AssemblyFault, DocumentError},
    failure,
};
use ftoo_manifest::{AssemblySite, AssemblyStage, RuleId, UnitSite};
use std::collections::BTreeMap;
use std::fmt::Write as _;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Entry {
    pub key: String,
    pub author: String,
    pub year: String,
    pub title: String,
    pub details: Details,
    pub raw: String,
    pub label: String,
    pub anchor: String,
    pub note: Option<Vec<NotePart>>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum NotePart {
    Text(String),
    Emphasis(String),
    PaperTag(ftoo_manifest::PaperTagValue),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Details {
    Article {
        journal: String,
        volume: String,
        number: Option<String>,
        pages: String,
        doi: Option<String>,
    },
    Book {
        publisher: String,
        address: String,
        doi: Option<String>,
    },
    InCollection {
        booktitle: String,
        editor: Option<String>,
        publisher: String,
        address: String,
        pages: String,
    },
    InProceedings {
        booktitle: String,
        series: String,
        volume: String,
        publisher: String,
        pages: String,
        doi: Option<String>,
    },
}

pub(super) const DERIVED_KEYS: [&str; 7] = [
    "a:sencapability",
    "a:senidentity",
    "a:senrational",
    "a:sensocialchoice",
    "a:fisher",
    "a:vmf",
    "a:multidim",
];

fn refuse(site: &UnitSite, key: &str, reason: &str) -> DocumentError {
    failure(
        RuleId::M055,
        AssemblyStage::Ownership,
        AssemblySite::Source(site.clone()),
        AssemblyFault::UnknownToken {
            value: key.into(),
            expected: vec![reason.into()],
        },
    )
}

fn braced(source: &str) -> Option<(&str, &str)> {
    if !source.starts_with('{') {
        return None;
    }
    let mut depth = 0usize;
    for (at, scalar) in source.char_indices() {
        if scalar == '{' {
            depth += 1;
        }
        if scalar == '}' {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some((&source[1..at], &source[at + 1..]));
            }
        }
    }
    None
}

fn fields(mut source: &str, kind: &str) -> Option<BTreeMap<String, String>> {
    let mut result = BTreeMap::new();
    while !source.trim().is_empty() {
        source = source.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if source.is_empty() {
            break;
        }
        let equal = source.find('=')?;
        let name = source[..equal].trim();
        let admitted = match kind {
            "article" => matches!(
                name.to_ascii_lowercase().as_str(),
                "author"
                    | "title"
                    | "journal"
                    | "volume"
                    | "number"
                    | "pages"
                    | "year"
                    | "doi"
                    | "note"
            ),
            "book" => matches!(
                name.to_ascii_lowercase().as_str(),
                "author" | "title" | "publisher" | "address" | "year" | "note" | "doi"
            ),
            "incollection" => matches!(
                name.to_ascii_lowercase().as_str(),
                "author"
                    | "title"
                    | "booktitle"
                    | "editor"
                    | "publisher"
                    | "address"
                    | "year"
                    | "pages"
                    | "note"
            ),
            "inproceedings" => matches!(
                name.to_ascii_lowercase().as_str(),
                "author"
                    | "title"
                    | "booktitle"
                    | "series"
                    | "volume"
                    | "pages"
                    | "year"
                    | "publisher"
                    | "doi"
                    | "note"
            ),
            _ => false,
        };
        if !admitted {
            return None;
        }
        source = source[equal + 1..].trim_start();
        let (value, tail) = braced(source)?;
        if result
            .insert(name.to_ascii_lowercase(), value.to_owned())
            .is_some()
        {
            return None;
        }
        source = tail;
    }
    Some(result)
}

fn headers(source: &str) -> Option<Vec<(&str, &str, &str)>> {
    if source.contains('%') {
        return None;
    }
    let mut result = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find('@') {
        rest = &rest[at + 1..];
        let end = rest.find(|c: char| !c.is_ascii_alphabetic())?;
        let kind = &rest[..end];
        if kind.eq_ignore_ascii_case("comment") {
            return None;
        }
        let value = rest[end..].trim_start();
        if !value.starts_with('{') {
            return None;
        }
        let (body, tail) = braced(value)?;
        if !kind.eq_ignore_ascii_case("string") {
            let (key, _) = body.split_once(',')?;
            result.push((kind, key.trim(), &value[..value.len() - tail.len()]));
        }
        rest = tail;
    }
    Some(result)
}

fn field_from_body<'a>(body: &'a str, requested: &str) -> Option<&'a str> {
    let (content, _) = braced(body)?;
    let (_, mut rest) = content.split_once(',')?;
    while !rest.trim().is_empty() {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        let end = rest.find(|c: char| !c.is_ascii_alphabetic())?;
        let name = &rest[..end];
        rest = rest[end..].trim_start().strip_prefix('=')?.trim_start();
        let (value, tail) = braced(rest)?;
        if name.eq_ignore_ascii_case(requested) {
            return Some(value);
        }
        rest = tail;
    }
    None
}

fn author_year(body: &str) -> Option<(&str, &str)> {
    let author = field_from_body(body, "author")?;
    let year = field_from_body(body, "year")?;
    let surname = first_surname(author);
    if surname.contains('{')
        || surname.contains('}')
        || year.len() != 4
        || !year.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    Some((author, year))
}

fn first_surname(author: &str) -> &str {
    author.split_once(',').map_or_else(
        || {
            author
                .split_whitespace()
                .take_while(|word| !word.eq_ignore_ascii_case("and"))
                .last()
                .unwrap_or("")
        },
        |(last, _)| last.trim(),
    )
}

fn decode_plain(source: &str) -> Option<String> {
    if ["----", "<<", ">>", ",,"]
        .iter()
        .any(|mark| source.contains(mark))
    {
        return None;
    }
    let mut depth = 0_usize;
    let mut result = String::new();
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.checked_sub(1)?,
            '-' if chars.next_if_eq(&'-').is_some() => {
                result.push(if chars.next_if_eq(&'-').is_some() {
                    '—'
                } else {
                    '–'
                });
            }
            '`' => {
                chars.next_if_eq(&'`')?;
                result.push('“');
            }
            '\'' => result.push(if chars.next_if_eq(&'\'').is_some() {
                '”'
            } else {
                '’'
            }),
            '\\' => match chars.next()? {
                ' ' => result.push(' '),
                '&' => result.push('&'),
                accent @ ('\'' | '"') => {
                    let braced = chars.peek() == Some(&'{');
                    if braced {
                        chars.next();
                    }
                    let letter = chars.next()?;
                    let decoded = match (accent, letter) {
                        ('\'', 'e') => 'é',
                        ('"', 'o') => 'ö',
                        _ => return None,
                    };
                    result.push(decoded);
                    if braced && chars.next()? != '}' {
                        return None;
                    }
                }
                _ => return None,
            },
            '~' | '&' | '$' | '#' | '%' | '^' | '_' => return None,
            _ => result.push(c),
        }
    }
    let mut collapsed = String::new();
    for c in result.chars() {
        if c.is_whitespace() {
            if !collapsed.ends_with(' ') {
                collapsed.push(' ');
            }
        } else {
            collapsed.push(c);
        }
    }
    (depth == 0).then_some(collapsed)
}

fn names(source: &str) -> Option<String> {
    let normalized = source.split_whitespace().collect::<Vec<_>>().join(" ");
    for word in normalized.split_whitespace() {
        if word.eq_ignore_ascii_case("others")
            || (word.eq_ignore_ascii_case("and") && word != "and")
        {
            return None;
        }
    }
    if normalized.is_empty() {
        return None;
    }
    let mut names = Vec::new();
    for name in normalized.split(" and ") {
        let raw = first_surname(name);
        if name.starts_with('{')
            || raw.contains(['{', '}'])
            || name.starts_with("and ")
            || name.ends_with(" and")
            || name == "and"
            || raw.is_empty()
        {
            return None;
        }
        let decoded = decode_plain(name)?;
        let surname = first_surname(&decoded);
        if surname.is_empty()
            || !surname
                .chars()
                .all(|c| c.is_alphabetic() || matches!(c, '-' | '’'))
        {
            return None;
        }
        names.push(decoded);
    }
    Some(names.join(" and "))
}

fn note_parts(
    source: &str,
    lookup: Option<&super::registry::CheckedPaperLookup>,
) -> Option<Vec<NotePart>> {
    let mut parts = Vec::new();
    let mut remaining = source;
    while !remaining.is_empty() {
        let emphasis = remaining.find(r"\emph{");
        let tag = remaining.find(r"\ftag*{");
        let next = match (emphasis, tag) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        };
        let Some(at) = next else {
            parts.push(NotePart::Text(decode_plain(remaining)?));
            break;
        };
        if at > 0 {
            parts.push(NotePart::Text(decode_plain(&remaining[..at])?));
        }
        remaining = &remaining[at..];
        if let Some(tail) = remaining.strip_prefix(r"\emph") {
            let (body, rest) = braced(tail)?;
            parts.push(NotePart::Emphasis(decode_plain(body)?));
            remaining = rest;
        } else {
            let tail = remaining.strip_prefix(r"\ftag*")?;
            let (key, rest) = braced(tail)?;
            let ftoo_manifest::PaperResolution::Available(value) = lookup?.resolve(key)? else {
                return None;
            };
            parts.push(NotePart::PaperTag(value));
            remaining = rest;
        }
    }
    Some(parts)
}

fn literal_fields(values: &[&str], pages: &str) -> bool {
    let markup = |value: &str| {
        value.chars().any(|c| {
            matches!(
                c,
                '\\' | '~' | '&' | '$' | '#' | '%' | '^' | '_' | '\'' | '"'
            )
        })
    };
    !values.iter().any(|value| {
        markup(value)
            || value.contains("--")
            || value.contains("<<")
            || value.contains(">>")
            || value.contains(",,")
    }) && !markup(pages)
        && !pages.contains("<<")
        && !pages.contains(">>")
        && !pages.contains(",,")
        && !pages.contains("---")
}

#[cfg(test)]
pub(super) fn resolve(source: &str, key: &str, site: &UnitSite) -> Result<Entry, DocumentError> {
    resolve_with_derived(
        source,
        "",
        key,
        site,
        ftoo_manifest::BibliographyCitationKind::Parenthetical,
    )
}

#[cfg(test)]
pub(super) fn resolve_with_derived(
    source: &str,
    derived: &str,
    key: &str,
    site: &UnitSite,
    kind: ftoo_manifest::BibliographyCitationKind,
) -> Result<Entry, DocumentError> {
    resolve_with_lookup(source, derived, key, site, kind, None)
}

fn required(
    values: &BTreeMap<String, String>,
    field: &str,
    site: &UnitSite,
    key: &str,
) -> Result<String, DocumentError> {
    values
        .get(field)
        .filter(|value| !value.is_empty())
        .cloned()
        .ok_or_else(|| refuse(site, key, field))
}

fn compared_book(
    derived: &str,
    entry: &str,
    site: &UnitSite,
    kind: ftoo_manifest::BibliographyCitationKind,
    values: &BTreeMap<String, String>,
    surname: &str,
) -> Result<(Details, String, String), DocumentError> {
    let key = "a:sencapability";
    let get = |field: &str| required(values, field, site, key);
    let author_raw = get("author")?;
    let title_raw = get("title")?;
    if kind != ftoo_manifest::BibliographyCitationKind::Parenthetical {
        return Err(refuse(
            site,
            key,
            "textual book citation has no admitted consumer",
        ));
    }
    let publisher = get("publisher")?;
    let address = get("address")?;
    if values.len() != 5 || !literal_fields(&[&author_raw, &title_raw, &publisher, &address], "") {
        return Err(refuse(site, key, "literal book fields"));
    }
    let derived_headers =
        headers(derived).ok_or_else(|| refuse(site, key, "closed derived bibliography"))?;
    let matches: Vec<_> = derived_headers
        .iter()
        .filter(|(_, candidate, _)| candidate.eq_ignore_ascii_case(key))
        .collect();
    if matches.len() != 1 || !matches[0].0.eq_ignore_ascii_case("book") {
        return Err(refuse(site, key, "one derived book entry"));
    }
    let derived_raw = matches[0].2;
    let prefix = format!("{{{key},\n  shortauthor = {{{{");
    let rest = derived_raw
        .strip_prefix(&prefix)
        .ok_or_else(|| refuse(site, key, "derived shortauthor insertion"))?;
    let (shortauthor, tail) = rest
        .split_once("}},\n")
        .ok_or_else(|| refuse(site, key, "derived shortauthor insertion"))?;
    if format!("{{{key},\n{tail}") != entry {
        return Err(refuse(site, key, "derived book row differs"));
    }
    let ending = format!(" {surname}");
    let initials = shortauthor
        .strip_suffix(&ending)
        .ok_or_else(|| refuse(site, key, "derived shortauthor shape"))?;
    if initials.is_empty()
        || !initials.split(' ').all(|part| {
            part.len() == 2 && part.as_bytes()[0].is_ascii_uppercase() && part.as_bytes()[1] == b'.'
        })
    {
        return Err(refuse(site, key, "derived shortauthor shape"));
    }
    Ok((
        Details::Book {
            publisher,
            address,
            doi: None,
        },
        shortauthor.to_owned(),
        format!("@book{derived_raw}"),
    ))
}

fn entry_details(
    entry_kind: &str,
    values: &BTreeMap<String, String>,
    site: &UnitSite,
    key: &str,
) -> Result<Details, DocumentError> {
    let get = |field: &str| required(values, field, site, key);
    let decode = |field: &str| -> Result<String, DocumentError> {
        decode_plain(&get(field)?)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| refuse(site, key, field))
    };
    let range = |field: &str| {
        let value = get(field)?;
        let valid =
            |part: &str| !part.is_empty() && part.bytes().all(|c| c.is_ascii_alphanumeric());
        let (start, end) = value.split_once("--").unwrap_or((&value, &value));
        if !valid(start) || !valid(end) {
            return Err(refuse(site, key, field));
        }
        Ok(value.replace("--", "–"))
    };
    let volume = || {
        let value = get("volume")?;
        if !value.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return Err(refuse(site, key, "volume"));
        }
        Ok(value)
    };
    let doi = || {
        values
            .get("doi")
            .map(|value| {
                if value.is_empty()
                    || !value.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '.' | '/' | '-' | '_' | '(' | ')')
                    })
                {
                    Err(refuse(site, key, "doi"))
                } else {
                    Ok(value.clone())
                }
            })
            .transpose()
    };
    let details = match entry_kind {
        "article" => Details::Article {
            journal: decode("journal")?,
            volume: volume()?,
            number: values.get("number").map(|_| range("number")).transpose()?,
            pages: range("pages")?,
            doi: doi()?,
        },
        "book" => Details::Book {
            publisher: decode("publisher")?,
            address: decode("address")?,
            doi: doi()?,
        },
        "incollection" => Details::InCollection {
            booktitle: decode("booktitle")?,
            editor: values
                .get("editor")
                .map(|value| names(value).ok_or_else(|| refuse(site, key, "editor")))
                .transpose()?,
            publisher: decode("publisher")?,
            address: decode("address")?,
            pages: range("pages")?,
        },
        "inproceedings" => Details::InProceedings {
            booktitle: decode("booktitle")?,
            series: decode("series")?,
            volume: volume()?,
            publisher: decode("publisher")?,
            pages: range("pages")?,
            doi: doi()?,
        },
        _ => return Err(refuse(site, key, "admitted bibliography kind")),
    };
    Ok(details)
}

fn selected_entry<'a>(
    stock_headers: &[(&str, &str, &'a str)],
    site: &UnitSite,
    key: &str,
    derived_book: bool,
) -> Result<(String, &'a str, &'a str), DocumentError> {
    // bibroute.py changes these entries before the paper typesets them.
    if !derived_book
        && key != "a:multidim"
        && DERIVED_KEYS
            .iter()
            .any(|changed| changed.eq_ignore_ascii_case(key))
    {
        return Err(refuse(
            site,
            key,
            "entry changed by bibliography derivation",
        ));
    }
    let selected: Vec<_> = stock_headers
        .iter()
        .filter(|(_, candidate, _)| candidate.eq_ignore_ascii_case(key))
        .collect();
    if selected.len() != 1 {
        return Err(refuse(
            site,
            key,
            "one bibliography entry of the admitted kind",
        ));
    }
    let entry_kind = selected[0].0.to_ascii_lowercase();
    if !matches!(
        entry_kind.as_str(),
        "article" | "book" | "incollection" | "inproceedings"
    ) || (derived_book && entry_kind != "book")
    {
        return Err(refuse(
            site,
            key,
            "one bibliography entry of the admitted kind",
        ));
    }
    let entry = selected[0].2;
    let (body, _) = braced(entry).ok_or_else(|| refuse(site, key, "closed bibliography entry"))?;
    Ok((entry_kind, entry, body))
}

fn checked_article(
    derived: &str,
    entry: &str,
    entry_kind: &str,
    key: &str,
    site: &UnitSite,
    kind: ftoo_manifest::BibliographyCitationKind,
) -> Result<Option<String>, DocumentError> {
    if key != "a:multidim" {
        return Ok(None);
    }
    if kind != ftoo_manifest::BibliographyCitationKind::Parenthetical
        || entry_kind != "article"
        || field_from_body(entry, "author")
            != Some(r"Atkinson, Anthony B. and Bourguignon, Fran{\c{c}}ois")
        || !field_from_body(entry, "title").is_some_and(|title| title.contains("Multi-Dimensioned"))
    {
        return Err(refuse(site, key, "checked parenthetical article"));
    }
    let expected = entry
        .replacen(r"Fran{\c{c}}ois", r"Fran\c{c}ois", 1)
        .replacen("Multi-Dimensioned", r"Multi-Dimen\-sioned", 1);
    let rows = headers(derived).ok_or_else(|| refuse(site, key, "closed derived articles"))?;
    let mut selected = rows
        .iter()
        .filter(|(_, candidate, _)| candidate.eq_ignore_ascii_case(key));
    if selected.next().copied() != Some(("article", key, expected.as_str()))
        || selected.next().is_some()
    {
        return Err(refuse(site, key, "derived article differs"));
    }
    Ok(Some(format!("@article{expected}")))
}

pub(super) fn resolve_with_lookup(
    source: &str,
    derived: &str,
    key: &str,
    site: &UnitSite,
    kind: ftoo_manifest::BibliographyCitationKind,
    lookup: Option<&super::registry::CheckedPaperLookup>,
) -> Result<Entry, DocumentError> {
    let derived_book = key == "a:sencapability";
    let stock_headers =
        headers(source).ok_or_else(|| refuse(site, key, "closed bibliography entries"))?;
    let (entry_kind, entry, body) = selected_entry(&stock_headers, site, key, derived_book)?;
    let (entry_key, content) = body
        .split_once(',')
        .ok_or_else(|| refuse(site, key, "matching bibliography entry key"))?;
    if !entry_key.eq_ignore_ascii_case(key) {
        return Err(refuse(site, key, "matching bibliography entry key"));
    }
    let values = fields(content, &entry_kind)
        .ok_or_else(|| refuse(site, key, "simple braced bibliography fields"))?;
    let compared = checked_article(derived, entry, &entry_kind, key, site, kind)?;
    let get = |field: &str| required(&values, field, site, key);
    let author_field = get("author")?;
    let author_source = if compared.is_some() {
        author_field.replace(r"Fran{\c{c}}ois", "François")
    } else {
        author_field
    };
    let author = names(&author_source).ok_or_else(|| refuse(site, key, "ordered authors"))?;
    let authors: Vec<_> = author.split(" and ").collect();
    let surname = first_surname(authors[0]);
    let citation_authors = match authors.as_slice() {
        [_] => surname.to_owned(),
        [_, second] => format!("{surname} and {}", first_surname(second)),
        _ => format!("{surname} et al."),
    };
    let year = get("year")?;
    if year.len() != 4 || !year.chars().all(|c| c.is_ascii_digit()) {
        return Err(refuse(site, key, "four-digit publication year"));
    }
    let title = decode_plain(&get("title")?)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| refuse(site, key, "decoded bibliography title"))?
        .trim()
        .to_owned();
    let note = values
        .get("note")
        .map(|source| {
            note_parts(source, lookup).ok_or_else(|| refuse(site, key, "bounded bibliography note"))
        })
        .transpose()?;
    let (details, citation_name, raw) = if derived_book {
        compared_book(derived, entry, site, kind, &values, surname)?
    } else {
        (
            entry_details(&entry_kind, &values, site, key)?,
            citation_authors,
            compared.unwrap_or_else(|| format!("@{entry_kind}{{{body}}}")),
        )
    };
    for (_, other_key, other_body) in &stock_headers {
        if other_key.eq_ignore_ascii_case(key) {
            continue;
        }
        let (other_author, other_year) = author_year(other_body).ok_or_else(|| {
            refuse(
                site,
                key,
                &format!("parseable bibliography author and year for {other_key}"),
            )
        })?;
        if other_year == year {
            let other = decode_plain(first_surname(other_author))
                .ok_or_else(|| refuse(site, key, "decoded comparison surname"))?;
            if other.to_lowercase() == surname.to_lowercase() {
                return Err(refuse(site, key, "unique bibliography surname and year"));
            }
        }
    }
    let label = format!("{citation_name} {year}");
    let slug: String = surname
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let anchor = format!("bibliography-{}-{year}", slug.to_ascii_lowercase());
    Ok(Entry {
        key: key.into(),
        author,
        year,
        title,
        details,
        raw,
        label,
        anchor,
        note,
    })
}

pub(super) fn screen_base(entry: &Entry) -> String {
    match &entry.details {
        Details::Article {
            journal,
            volume,
            number,
            pages,
            doi,
        } => {
            let mut text = format!(
                "{}, {}. {}. {} {}",
                entry.author, entry.year, entry.title, journal, volume
            );
            if let Some(number) = number {
                let _ = write!(text, "({number})");
            }
            let _ = write!(text, ", {pages}.");
            if let Some(doi) = doi {
                let _ = write!(text, " DOI: {doi}.");
            }
            text
        }
        Details::Book {
            publisher,
            address,
            doi,
        } => {
            let mut text = format!(
                "{}, {}. {}. {}: {}.",
                entry.author, entry.year, entry.title, address, publisher
            );
            if let Some(doi) = doi {
                let _ = write!(text, " DOI: {doi}.");
            }
            text
        }
        Details::InCollection {
            booktitle,
            editor,
            publisher,
            address,
            pages,
        } => {
            let mut text = format!(
                "{}, {}. {}. In {}",
                entry.author, entry.year, entry.title, booktitle
            );
            if let Some(editor) = editor {
                let _ = write!(text, ", edited by {editor}");
            }
            let _ = write!(text, ", pp. {pages}. {address}: {publisher}.");
            text
        }
        Details::InProceedings {
            booktitle,
            series,
            volume,
            publisher,
            pages,
            doi,
        } => {
            let mut text = format!(
                "{}, {}. {}. In {}, {} {}, pp. {}. {}.",
                entry.author, entry.year, entry.title, booktitle, series, volume, pages, publisher
            );
            if let Some(doi) = doi {
                let _ = write!(text, " DOI: {doi}.");
            }
            text
        }
    }
}

#[cfg(test)]
pub(super) fn screen_text(entry: &Entry) -> String {
    let mut rendered = screen_base(entry);
    if let Some(note) = &entry.note {
        rendered.push(' ');
        for part in note {
            match part {
                NotePart::Text(value) | NotePart::Emphasis(value) => rendered.push_str(value),
                NotePart::PaperTag(value) => rendered.push_str(&value.spelling),
            }
        }
    }
    rendered
}

pub(super) fn screen_markdown(entry: &Entry) -> String {
    screen_markdown_with_spans(entry).0
}

type PaperSpans = Vec<(std::ops::Range<usize>, String)>;

pub(super) fn screen_markdown_with_spans(entry: &Entry) -> (String, PaperSpans) {
    let mut spans = Vec::new();
    let mut rendered = super::markdown::text(&screen_base(entry));
    if let Some(note) = &entry.note {
        rendered.push(' ');
        for part in note {
            match part {
                NotePart::Text(value) => rendered.push_str(&super::markdown::text(value)),
                NotePart::Emphasis(value) => {
                    rendered.push('*');
                    rendered.push_str(&super::markdown::text(value));
                    rendered.push('*');
                }
                NotePart::PaperTag(value) => {
                    let start = rendered.len();
                    rendered.push_str(&super::markdown::text(&value.spelling));
                    spans.push((start..rendered.len(), value.key.clone()));
                    write!(rendered, "<!-- label {} -->", value.target).expect("string write");
                }
            }
        }
    }
    (rendered, spans)
}

pub(super) fn screen_citation_piece(
    kind: ftoo_manifest::BibliographyCitationKind,
    entry: &Entry,
) -> String {
    match kind {
        ftoo_manifest::BibliographyCitationKind::Parenthetical => entry.label.clone(),
        ftoo_manifest::BibliographyCitationKind::Textual => {
            let (name, year) = entry
                .label
                .rsplit_once(' ')
                .expect("checked citation label");
            format!("{name} ({year})")
        }
    }
}

pub(super) fn citation_label(
    kind: ftoo_manifest::BibliographyCitationKind,
    entries: &[Entry],
) -> String {
    let joined = entries
        .iter()
        .map(|entry| screen_citation_piece(kind, entry))
        .collect::<Vec<_>>()
        .join("; ");
    match kind {
        ftoo_manifest::BibliographyCitationKind::Parenthetical => format!("({joined})"),
        ftoo_manifest::BibliographyCitationKind::Textual => joined,
    }
}

pub(super) fn entries(plan: &super::plan::DocumentPlan) -> Vec<Entry> {
    fn walk(
        runs: &[super::plan::Inline],
        seen: &mut std::collections::BTreeSet<String>,
        output: &mut Vec<Entry>,
    ) {
        for run in runs {
            match run {
                super::plan::Inline::BibliographyCitation { entries, .. } => {
                    for entry in entries {
                        if seen.insert(entry.key.clone()) {
                            output.push(entry.clone());
                        }
                    }
                }
                super::plan::Inline::Styled { children, .. } => walk(children, seen, output),
                _ => {}
            }
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut output = Vec::new();
    for block in &plan.blocks {
        walk(&block.runs, &mut seen, &mut output);
    }
    output
}

pub(super) fn recover_screen(source: &str, entries: &[Entry]) -> bool {
    let Some(body) = source.strip_suffix('\n') else {
        return false;
    };
    let rows: Vec<_> = body.split("\n\n").collect();
    if rows.len() != entries.len() {
        return false;
    }
    rows.into_iter().zip(entries).all(|(row, entry)| {
        let Some(rest) = row.strip_prefix("<a id=\"") else {
            return false;
        };
        let Some((anchor, rest)) = rest.split_once("\"></a>") else {
            return false;
        };
        let Some((text, key)) = rest.split_once("<!-- bibentry ") else {
            return false;
        };
        let Some(key) = key.strip_suffix(" -->") else {
            return false;
        };
        anchor == entry.anchor && key == entry.key && text == screen_markdown(entry)
    })
}

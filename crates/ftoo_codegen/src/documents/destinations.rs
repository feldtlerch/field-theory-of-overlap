//! Checked screen destinations for referenced content that has no body yet.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Reading {
    Paper,
    Explainer,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Address {
    Heading { override_fragment: Option<String> },
    Result,
    Equation,
    Virtue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Target {
    pub document: Reading,
    pub label: String,
    pub decoded_title: String,
    pub address: Address,
    pub available: bool,
    pub locator: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Reference {
    pub document: Reading,
    pub position: usize,
    pub target: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct IndexEntry {
    pub document: Reading,
    pub language: String,
    pub fragment: String,
    pub title: String,
    pub locator: String,
    pub message: &'static str,
}
/// Resolve the current source identity before attaching the installed page to a starred form.
pub(super) fn companion_locator(
    command: &str,
    target: &Target,
    language: &str,
    paired_page: Option<usize>,
) -> Result<String, &'static str> {
    use std::fmt::Write as _;
    if language != "en"
        || target.document != Reading::Paper
        || target.locator.is_empty()
        || !matches!(target.address, Address::Heading { .. })
        || fragment(target).is_err()
    {
        return Err("unavailable companion paper target");
    }
    let title = command.starts_with("\\papertitlecref");
    let page = command.ends_with('*');
    if !matches!(
        command.trim_end_matches('*'),
        "\\papercref" | "\\papertitlecref" | "\\psee"
    ) || command.ends_with("**")
        || command == "\\psee*"
    {
        return Err("unsupported companion command");
    }
    let mut printed = target.locator.clone();
    if title {
        if target.decoded_title.is_empty() || target.decoded_title == target.label {
            return Err("missing companion title");
        }
        printed.push_str(" (");
        printed.push_str(&target.decoded_title);
    }
    if page {
        let auxiliary = paired_page
            .filter(|page| *page > 0)
            .ok_or("missing paired paper page")?;
        write!(printed, ", p.\u{a0}{auxiliary}").expect("string write");
    }
    if title {
        printed.push(')');
    }
    Ok(printed)
}

#[test]
fn companion_title_page_and_first_locator_mutations_refuse() {
    let target = Target {
        document: Reading::Paper,
        label: "sec:generators".into(),
        decoded_title: "Generators".into(),
        address: Address::Heading {
            override_fragment: None,
        },
        available: true,
        locator: "§3".into(),
    };
    for address in [Address::Equation, Address::Result, Address::Virtue] {
        let other = Target {
            address,
            ..target.clone()
        };
        assert!(companion_locator("\\papercref", &other, "en", None).is_err());
    }
    let command = "\\papertitlecref*";
    assert_eq!(
        companion_locator(command, &target, "en", Some(9)).unwrap(),
        "§3 (Generators, p.\u{a0}9)"
    );
    for page in [None, Some(0)] {
        assert!(companion_locator(command, &target, "en", page).is_err());
    }
    let missing = Target {
        decoded_title: String::new(),
        ..target.clone()
    };
    assert!(companion_locator(command, &missing, "en", Some(9)).is_err());
    let missing = Target {
        locator: String::new(),
        ..target
    };
    assert!(companion_locator(command, &missing, "en", Some(9)).is_err());
}

pub(super) fn index_text(entry: &IndexEntry) -> String {
    if entry.locator.is_empty() {
        format!("{}. {}", entry.title, entry.message)
    } else {
        format!("{} — {}. {}", entry.locator, entry.title, entry.message)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum DestinationError {
    DuplicateTarget(String),
    UnknownTarget(String),
    InvalidFragment(String),
    DuplicateFragment { document: Reading, fragment: String },
    MissingBody { document: Reading, fragment: String },
    ReaderLabel(String),
    MissingMessage(String),
    MissingHeading(String),
    MissingSource(String),
    UnsupportedOutline(String),
    ReleaseUnavailable { entries: usize, gaps: bool },
}

fn message(language: &str) -> Option<&'static str> {
    (language == "en").then_some("Not yet available in this rendering.")
}

pub(super) fn valid_fragment(fragment: &str) -> bool {
    fragment
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_lowercase)
        && fragment
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
        && fragment
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

pub(super) fn title_fragment(title: &str) -> Option<String> {
    let mut fragment = String::new();
    let mut separator = false;
    for scalar in title.chars() {
        if scalar.is_ascii_alphanumeric() {
            if separator && !fragment.is_empty() {
                fragment.push('-');
            }
            fragment.push(scalar.to_ascii_lowercase());
            separator = false;
        } else if !matches!(scalar, '\'' | '’') {
            if scalar.is_whitespace() || scalar.is_ascii_punctuation() {
                separator = true;
            } else {
                return None;
            }
        }
    }
    valid_fragment(&fragment).then_some(fragment)
}

pub(super) fn econ_fragment(title: &str) -> Option<String> {
    title_fragment(title)
}

pub(super) fn result_fragment(key: &str) -> Option<String> {
    title_fragment(key).map(|fragment| format!("result-{fragment}"))
}

pub(super) fn equation_fragment(key: &str) -> Option<String> {
    title_fragment(key).map(|fragment| format!("equation-{fragment}"))
}

pub(super) fn requires_zcref(address: &Address) -> bool {
    matches!(address, Address::Result | Address::Equation)
}

#[derive(Clone, Copy)]
enum HeadingNumber {
    Section(i32),
    Subsection(i32, i32),
    Appendix(u8),
    AppendixSubsection,
}

struct Heading {
    number: HeadingNumber,
    title: String,
    file: String,
    line: usize,
}

struct Outline<'a> {
    label: &'a str,
    document: Reading,
    section: i32,
    subsection: i32,
    appendix: Option<u8>,
    pending: Option<Heading>,
    found: Option<(Target, String)>,
    located_errors: bool,
}

impl Outline<'_> {
    fn error(&self, file: &str, line: usize) -> DestinationError {
        let detail = if self.located_errors {
            format!("{} at {file}:{line}", self.label)
        } else {
            self.label.into()
        };
        DestinationError::UnsupportedOutline(detail)
    }

    fn heading(
        &mut self,
        kind: &str,
        title: &str,
        file: &str,
        line: usize,
    ) -> Result<(), DestinationError> {
        let number = match kind {
            "section" if self.appendix.is_some() => {
                let next = self
                    .appendix
                    .unwrap()
                    .checked_add(1)
                    .filter(|n| *n <= 26)
                    .ok_or_else(|| self.error(file, line))?;
                self.appendix = Some(next);
                self.subsection = 0;
                HeadingNumber::Appendix(next)
            }
            "section" => {
                self.section = self
                    .section
                    .checked_add(1)
                    .ok_or_else(|| self.error(file, line))?;
                self.subsection = 0;
                HeadingNumber::Section(self.section)
            }
            "subsection" if self.appendix.is_some() => {
                self.subsection = self
                    .subsection
                    .checked_add(1)
                    .ok_or_else(|| self.error(file, line))?;
                HeadingNumber::AppendixSubsection
            }
            "subsection" => {
                if self.section < 0 {
                    return Err(self.error(file, line));
                }
                self.subsection = self
                    .subsection
                    .checked_add(1)
                    .ok_or_else(|| self.error(file, line))?;
                HeadingNumber::Subsection(self.section, self.subsection)
            }
            _ => return Err(self.error(file, line)),
        };
        self.pending = Some(Heading {
            number,
            title: title.into(),
            file: file.into(),
            line,
        });
        Ok(())
    }

    fn bind(&mut self, file: &str, line: usize) -> Result<(), DestinationError> {
        if self.found.is_some() {
            return Err(DestinationError::DuplicateTarget(format!(
                "{} at {file}:{line}",
                self.label
            )));
        }
        let heading = self.pending.take().ok_or_else(|| {
            DestinationError::MissingHeading(if self.located_errors {
                format!("{} at {file}:{line}", self.label)
            } else {
                self.label.into()
            })
        })?;
        let title =
            plain_title(&heading.title).ok_or_else(|| self.error(&heading.file, heading.line))?;
        let locator = match heading.number {
            HeadingNumber::Section(section) => format!("§{section}"),
            HeadingNumber::Subsection(section, subsection) => format!("§{section}.{subsection}"),
            HeadingNumber::Appendix(number) => {
                format!("appendix {}", char::from(b'A' + number - 1))
            }
            HeadingNumber::AppendixSubsection => {
                return Err(self.error(&heading.file, heading.line));
            }
        };
        self.found = Some((
            Target {
                document: self.document,
                label: self.label.into(),
                decoded_title: title.replace('\'', "’"),
                address: Address::Heading {
                    override_fragment: (self.label == "app:self-limit")
                        .then_some("method-self-limit".into()),
                },
                available: false,
                locator,
            },
            file.into(),
        ));
        Ok(())
    }
}

fn plain_title(title: &str) -> Option<&str> {
    (!title.chars().any(|scalar| {
        matches!(
            scalar,
            '{' | '}' | '\\' | '~' | '`' | '"' | '$' | '<' | '>' | '|'
        )
    }) && !title.contains("--")
        && !title.contains("''"))
    .then_some(title)
}

fn without_comment(line: &str) -> &str {
    for (index, scalar) in line.char_indices() {
        if scalar == '%'
            && line[..index]
                .bytes()
                .rev()
                .take_while(|byte| *byte == b'\\')
                .count()
                % 2
                == 0
        {
            return &line[..index];
        }
    }
    line
}

fn argument<'a>(line: &'a str, command: &str) -> Option<(&'a str, &'a str)> {
    let rest = line.strip_prefix(command)?.strip_prefix('{')?;
    let mut depth = 1usize;
    for (index, scalar) in rest.char_indices() {
        match scalar {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&rest[..index], &rest[index + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

fn counter_event(line: &str) -> bool {
    [
        "\\setcounter",
        "\\addtocounter",
        "\\stepcounter",
        "\\refstepcounter",
    ]
    .iter()
    .any(|event| line.contains(event))
}

fn unsupported_outline_form(line: &str) -> bool {
    let number_redefinition = [
        "\\renewcommand{",
        "\\renewcommand*{",
        "\\newcommand{",
        "\\newcommand*{",
        "\\def\\",
        "\\gdef\\",
        "\\xdef\\",
        "\\edef\\",
    ]
    .iter()
    .any(|command| line.contains(command))
        && (line.contains("\\thesection") || line.contains("\\thesubsection"));
    counter_event(line)
        || number_redefinition
        || [
            "\\counterwithin",
            "\\counterwithout",
            "\\@addtoreset",
            "\\@removefromreset",
            "\\numberwithin",
            "\\iffalse",
            "\\iftrue",
            "\\begin{comment}",
            "\\end{comment}",
        ]
        .iter()
        .any(|event| line.contains(event))
}

#[allow(clippy::too_many_lines)] // Source outline events and native heading markers share one ordered scan.
fn scan_source(
    outline: &mut Outline<'_>,
    file: &str,
    source: &str,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
) -> Result<(), DestinationError> {
    let requested = format!("\\label{{{}}}", outline.label);
    let mut started = false;
    let mut ended = false;
    for (index, raw) in source.lines().enumerate() {
        let line_number = index + 1;
        if let Some(unit) = raw.trim().strip_prefix("% generated: ")
            && let Some(slot) = slots.get(unit)
            && let [
                ftoo_manifest::corpus::SlotBlock::Heading {
                    level,
                    title,
                    label,
                    ..
                },
            ] = slot.blocks()
        {
            if slot.document() != "paper-pilot" {
                return Err(outline.error(file, line_number));
            }
            if matches!(level.as_str(), "section" | "subsection") {
                let [ftoo_manifest::corpus::SlotRun::Text(title)] = title.as_slice() else {
                    return Err(outline.error(file, line_number));
                };
                outline.heading(level, title, file, line_number)?;
                if label == outline.label {
                    outline.bind(file, line_number)?;
                }
            } else {
                outline.pending = None;
            }
            continue;
        }
        let mut line = without_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if unsupported_outline_form(line)
            && !(started
                && line == "\\setcounter{subsection}{-1}"
                && file == "documents/paper/parts/partE.tex"
                && outline.appendix.is_none()
                && outline.subsection == 0)
        {
            return Err(outline.error(file, line_number));
        }
        if line == "\\begin{document}" {
            if started {
                return Err(outline.error(file, line_number));
            }
            started = true;
            continue;
        }
        if !started {
            continue;
        }
        if line == "\\end{document}" {
            ended = true;
            break;
        }
        if line == "\\appendix" {
            if outline.appendix.is_some() {
                return Err(outline.error(file, line_number));
            }
            outline.appendix = Some(0);
            outline.pending = None;
            continue;
        }
        if line == "\\setcounter{subsection}{-1}"
            && file == "documents/paper/parts/partE.tex"
            && outline.appendix.is_none()
            && outline.subsection == 0
        {
            outline.subsection = -1;
            outline.pending = None;
            continue;
        }
        if let Some(rest) = line.strip_prefix("\\PaperNeedLines") {
            let Some((count, after)) = argument(rest, "") else {
                return Err(outline.error(file, line_number));
            };
            if count.is_empty()
                || !count.bytes().all(|byte| byte.is_ascii_digit())
                || !count.parse::<u32>().is_ok_and(|value| value > 0)
            {
                return Err(outline.error(file, line_number));
            }
            line = after;
        }
        for kind in ["subsection", "section"] {
            let command = format!("\\{kind}");
            if line.starts_with(&command) {
                let Some((title, rest)) = argument(line, &command) else {
                    return Err(outline.error(file, line_number));
                };
                if !rest.trim().is_empty() {
                    return Err(outline.error(file, line_number));
                }
                outline.heading(kind, title, file, line_number)?;
                line = "";
                break;
            }
        }
        if line.is_empty() {
            continue;
        }
        if line.contains("\\appendix")
            || line.contains("\\section")
            || line.contains("\\subsection")
            || line.starts_with("\\input")
            || line.starts_with("\\include")
            || line.starts_with("\\subfile")
            || line.starts_with("\\PaperNeedLines")
        {
            return Err(outline.error(file, line_number));
        }
        if line == requested {
            outline.bind(file, line_number)?;
        } else {
            outline.pending = None;
        }
    }
    if !started || !ended {
        return Err(outline.error(file, source.lines().count()));
    }
    Ok(())
}

/// Derive an appendix destination from the same bounded heading reader used by the master.
#[cfg(test)]
pub(super) fn appendix_target(
    source: &str,
    label: &str,
    document: Reading,
) -> Result<Target, DestinationError> {
    let mut outline = Outline {
        label,
        document,
        section: -1,
        subsection: 0,
        appendix: None,
        pending: None,
        found: None,
        located_errors: false,
    };
    scan_source(&mut outline, "appendix", source, &BTreeMap::new())?;
    outline
        .found
        .map(|(target, _)| target)
        .ok_or_else(|| DestinationError::MissingHeading(label.into()))
}

fn preamble_input(line: &str) -> bool {
    let Some((name, rest)) = argument(line, "\\input") else {
        return false;
    };
    rest.is_empty()
        && [
            "data/ftoo_manifest.tex",
            "data/ftoo_symbols.tex",
            "data/ftoo_symbols_historical.tex",
            "macros_overlap.tex",
            "ftoo_typed_tools.tex",
            "data/ftoo_registers.tex",
            "econ_membrane.tex",
        ]
        .contains(&name)
}

fn admitted_preamble_counter(line: &str) -> bool {
    [
        "\\setcounter{section}{-1}",
        "\\setcounter{biburllcpenalty}{7000}",
        "\\setcounter{biburlucpenalty}{8000}",
    ]
    .contains(&line)
}

fn check_master_outline_form(
    label: &str,
    line: &str,
    line_number: usize,
    body: bool,
) -> Result<(), DestinationError> {
    if unsupported_outline_form(line) && (body || !admitted_preamble_counter(line)) {
        return Err(DestinationError::UnsupportedOutline(format!(
            "{label} at documents/paper/main.tex:{line_number}"
        )));
    }
    Ok(())
}

fn master_sources<'a>(
    label: &str,
    inputs: &'a BTreeMap<String, Vec<u8>>,
) -> Result<Vec<(&'a str, &'a str)>, DestinationError> {
    let master = inputs
        .get("documents/paper/main.tex")
        .ok_or_else(|| DestinationError::MissingSource("documents/paper/main.tex".into()))?;
    let master = std::str::from_utf8(master)
        .map_err(|_| DestinationError::UnsupportedOutline(label.into()))?;
    let declared = inputs
        .get("documents/paper-build/sources.tsv")
        .ok_or_else(|| {
            DestinationError::MissingSource("documents/paper-build/sources.tsv".into())
        })?;
    let declared = std::str::from_utf8(declared)
        .map_err(|_| DestinationError::UnsupportedOutline(label.into()))?;
    let declared: BTreeSet<_> = declared.lines().collect();
    let mut body = false;
    let mut initialized = false;
    let mut ended = false;
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for (index, raw) in master.lines().enumerate() {
        let line = without_comment(raw).trim();
        check_master_outline_form(label, line, index + 1, body)?;
        if !body {
            if line == "\\setcounter{section}{-1}" {
                if initialized {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "{label} at documents/paper/main.tex:{}",
                        index + 1
                    )));
                }
                initialized = true;
            } else if line.starts_with("\\input") {
                if !preamble_input(line) {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "{label} at documents/paper/main.tex:{}",
                        index + 1
                    )));
                }
            } else if line.starts_with("\\subfile")
                || line.starts_with("\\include")
                || line.contains("\\appendix")
            {
                return Err(DestinationError::UnsupportedOutline(format!(
                    "{label} at documents/paper/main.tex:{}",
                    index + 1
                )));
            } else if line == "\\begin{document}" {
                body = true;
            }
            continue;
        }
        if line == "\\end{document}" {
            ended = true;
            break;
        }
        if line.starts_with("\\subfile") {
            let Some((name, rest)) = argument(line, "\\subfile") else {
                return Err(DestinationError::UnsupportedOutline(format!(
                    "{label} at documents/paper/main.tex:{}",
                    index + 1
                )));
            };
            let path = format!("documents/paper/{name}.tex");
            if !rest.is_empty()
                || !name.starts_with("parts/")
                || name.contains("..")
                || !declared.contains(path.as_str())
                || !seen.insert(path.clone())
            {
                return Err(DestinationError::UnsupportedOutline(format!(
                    "{label} at documents/paper/main.tex:{}",
                    index + 1
                )));
            }
            let source = inputs
                .get(&path)
                .ok_or_else(|| DestinationError::MissingSource(path.clone()))?;
            let source = std::str::from_utf8(source).map_err(|_| {
                DestinationError::UnsupportedOutline(format!("{label} at {path}:1"))
            })?;
            let path = inputs.get_key_value(&path).unwrap().0.as_str();
            result.push((path, source));
        } else if line.starts_with("\\input") && line != "\\input{data/ftoo_index.tex}"
            || line.starts_with("\\include")
            || line.contains("\\appendix")
            || line.contains("\\section")
            || line.contains("\\subsection")
        {
            return Err(DestinationError::UnsupportedOutline(format!(
                "{label} at documents/paper/main.tex:{}",
                index + 1
            )));
        }
    }
    if !body || !initialized || !ended || result.is_empty() {
        return Err(DestinationError::UnsupportedOutline(format!(
            "{label} at documents/paper/main.tex"
        )));
    }
    Ok(result)
}

fn result_number(
    section: i32,
    ordinal: u32,
    appendix: bool,
    file: &str,
) -> Result<String, DestinationError> {
    let section_name = if appendix {
        let letter = u8::try_from(section)
            .ok()
            .filter(|value| *value < 26)
            .map(|value| char::from(b'A' + value))
            .ok_or_else(|| {
                DestinationError::UnsupportedOutline(format!("result section at {file}"))
            })?;
        letter.to_string()
    } else {
        section.to_string()
    };
    Ok(format!("{section_name}.{ordinal}"))
}

/// Count result numbers and reference evidence in captured paper order, including
/// unconverted result kinds before a selected slot.
type ResultInventory = (
    BTreeMap<String, String>,
    BTreeMap<String, (String, String, String)>,
);

#[allow(clippy::too_many_lines)] // The source-order traversal keeps section resets and result steps together.
fn result_inventory(
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
    complete: bool,
) -> Result<ResultInventory, DestinationError> {
    use ftoo_manifest::corpus::{BlockFields, BlockKind, ResultHeader, SlotBlock, import_source};
    let selected: BTreeMap<_, _> = slots
        .iter()
        .filter_map(|(id, slot)| match slot.blocks() {
            [SlotBlock::Result { header, .. }] => Some((id.as_str(), header.key())),
            _ => None,
        })
        .collect();
    if !complete && selected.is_empty() {
        return Ok((BTreeMap::new(), BTreeMap::new()));
    }
    let path = "documents/paper/macros_overlap.tex";
    let macros = inputs
        .get(path)
        .ok_or_else(|| DestinationError::MissingSource(path.into()))?;
    if macros.as_slice() != super::inherited_support::compared_macros().as_bytes() {
        return Err(DestinationError::UnsupportedOutline(format!(
            "result counter declaration at {path}"
        )));
    }
    let mut section = -1_i32;
    let mut ordinal = 0_u32;
    let mut appendix = false;
    let mut found = BTreeMap::new();
    let mut references = BTreeMap::new();
    let known = [
        "theorem",
        "proposition",
        "lemma",
        "corollary",
        "definition",
        "postulate",
        "insight",
        "remark",
    ];
    for (file, source) in master_sources("result", inputs)? {
        for (index, raw) in source.lines().enumerate() {
            let line = without_comment(raw);
            if [
                "\\setcounter{section}",
                "\\addtocounter{section}",
                "\\stepcounter{section}",
                "\\refstepcounter{section}",
                "\\counterwithin{section}",
                "\\counterwithout{section}",
                "\\numberwithin{section}",
                "\\setcounter{theorem}",
                "\\addtocounter{theorem}",
                "\\stepcounter{theorem}",
                "\\refstepcounter{theorem}",
                "\\counterwithin{theorem}",
                "\\counterwithout{theorem}",
                "\\numberwithin{theorem}",
                "\\begin{conjecture}",
                "\\begin{property}",
            ]
            .iter()
            .any(|command| line.contains(command))
            {
                return Err(DestinationError::UnsupportedOutline(format!(
                    "result counter at {file}:{}",
                    index + 1
                )));
            }
            if line.contains("\\appendix") {
                if appendix
                    || file != "documents/paper/parts/appendices.tex"
                    || line.trim() != "\\appendix"
                {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "result counter at {file}:{}",
                        index + 1
                    )));
                }
                appendix = true;
                section = -1;
                ordinal = 0;
            }
        }
        let markers: Vec<_> = slots
            .iter()
            .filter(|(_, slot)| slot.document() == "paper-pilot")
            .map(|(id, _)| (id.clone(), "corpus-slot".into()))
            .collect();
        let imported = import_source(file, source.as_bytes(), "captured".into(), &markers)
            .map_err(|_| {
                DestinationError::UnsupportedOutline(format!("result import at {file}"))
            })?;
        for block in &imported.blocks {
            match &block.fields {
                BlockFields::Heading {
                    level, star: false, ..
                } if block.kind == BlockKind::Heading && level == "\\section" => {
                    section = section.checked_add(1).ok_or_else(|| {
                        DestinationError::UnsupportedOutline(format!(
                            "result section at {file}:{}",
                            block.site.start_line
                        ))
                    })?;
                    ordinal = 0;
                }
                BlockFields::NativeInclusion { unit, role, .. }
                    if role == "corpus-slot"
                        && matches!(slots.get(unit).map(ftoo_manifest::corpus::CheckedSlot::blocks), Some([SlotBlock::Heading { level, star: false, .. }]) if level == "section") =>
                {
                    section = section.checked_add(1).ok_or_else(|| {
                        DestinationError::UnsupportedOutline(format!(
                            "result section at {file}:{}",
                            block.site.start_line
                        ))
                    })?;
                    ordinal = 0;
                }
                BlockFields::NativeInclusion { unit, role, .. }
                    if role == "corpus-slot" && selected.contains_key(unit.as_str()) =>
                {
                    if section < 0 {
                        return Err(DestinationError::UnsupportedOutline(format!(
                            "result before section at {file}:{}",
                            block.site.start_line
                        )));
                    }
                    ordinal = ordinal.checked_add(1).ok_or_else(|| {
                        DestinationError::UnsupportedOutline(format!(
                            "result overflow at {file}:{}",
                            block.site.start_line
                        ))
                    })?;
                    let number = result_number(section, ordinal, appendix, file)?;
                    let key = selected[unit.as_str()];
                    let kind = match slots[unit].blocks() {
                        [SlotBlock::Result { kind, .. }] => kind.name(),
                        _ => {
                            return Err(DestinationError::UnsupportedOutline(format!(
                                "result kind at {file}:{}",
                                block.site.start_line
                            )));
                        }
                    };
                    if let Some(key) = key
                        && references
                            .insert(key.into(), (kind.into(), number.clone(), file.into()))
                            .is_some()
                    {
                        return Err(DestinationError::DuplicateTarget(key.into()));
                    }
                    if found.insert(unit.clone(), number).is_some() {
                        return Err(DestinationError::DuplicateTarget(unit.clone()));
                    }
                }
                _ if block.kind == BlockKind::TheoremContainer => {
                    let beginning = source.get(block.site.start_byte..).ok_or_else(|| {
                        DestinationError::UnsupportedOutline(format!(
                            "result range at {file}:{}",
                            block.site.start_line
                        ))
                    })?;
                    let kind = beginning
                        .strip_prefix("\\begin{")
                        .and_then(|rest| rest.split_once('}'))
                        .map(|(name, _)| name)
                        .filter(|name| known.contains(name))
                        .ok_or_else(|| {
                            DestinationError::UnsupportedOutline(format!(
                                "result kind at {file}:{}",
                                block.site.start_line
                            ))
                        })?;
                    if section < 0 {
                        return Err(DestinationError::UnsupportedOutline(format!(
                            "result before section at {file}:{}",
                            block.site.start_line
                        )));
                    }
                    ordinal = ordinal.checked_add(1).ok_or_else(|| {
                        DestinationError::UnsupportedOutline(format!(
                            "result overflow at {file}:{}",
                            block.site.start_line
                        ))
                    })?;
                    let authored;
                    let header = if let BlockFields::Result { header, .. } = &block.fields {
                        Some(header)
                    } else {
                        // An unsupported body can still step the source counter.
                        authored = ResultHeader::from_opening(file, source, block.site.start_byte);
                        authored.as_ref()
                    };
                    let registered = match header {
                        Some(
                            ResultHeader::Registered { key, .. }
                            | ResultHeader::Unbacked { key, .. },
                        ) => Some(key.clone()),
                        Some(ResultHeader::TitleOnly { .. }) | None => None,
                    };
                    // The slot source names its TOML. Before conversion the authored
                    // identity consists of the result kind and the decoded title.
                    if let Some(ResultHeader::TitleOnly { title, .. }) = header {
                        let number = result_number(section, ordinal, appendix, file)?;
                        for (id, key) in &selected {
                            if key.is_none()
                                && matches!(slots[*id].blocks(), [SlotBlock::Result {
                                    kind: selected_kind,
                                    header: ftoo_manifest::corpus::SlotResultHeader::TitleOnly { title: expected },
                                    ..
                                }] if selected_kind.name() == kind && expected == title)
                                && found.insert((*id).into(), number.clone()).is_some()
                            {
                                return Err(DestinationError::DuplicateTarget((*id).into()));
                            }
                        }
                    }
                    if let Some(key) = registered {
                        let number = result_number(section, ordinal, appendix, file)?;
                        if references
                            .insert(key.clone(), (kind.into(), number.clone(), file.into()))
                            .is_some()
                        {
                            return Err(DestinationError::DuplicateTarget(key.clone()));
                        }
                        for (id, selected_key) in &selected {
                            if *selected_key == Some(key.as_str())
                                && found.insert((*id).into(), number.clone()).is_some()
                            {
                                return Err(DestinationError::DuplicateTarget((*id).into()));
                            }
                        }
                    }
                }
                _ => {}
            }
            if !complete && found.len() == selected.len() {
                return Ok((found, references));
            }
        }
    }
    if let Some(id) = selected.keys().find(|id| !found.contains_key(**id)) {
        return Err(DestinationError::MissingHeading((*id).into()));
    }
    Ok((found, references))
}

pub(super) fn result_numbers(
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
) -> Result<BTreeMap<String, String>, DestinationError> {
    let (mut numbers, _) = result_inventory(inputs, slots, false)?;
    if slots.values().any(|slot| {
        matches!(
            slot.blocks(),
            [ftoo_manifest::corpus::SlotBlock::Statement { .. }
                | ftoo_manifest::corpus::SlotBlock::Epist { .. }
                | ftoo_manifest::corpus::SlotBlock::AppBlock { .. }
                | ftoo_manifest::corpus::SlotBlock::Gateway { .. }
                | ftoo_manifest::corpus::SlotBlock::SeriesList { .. }]
        )
    }) {
        let mut files = BTreeMap::new();
        number_boxes(inputs, slots, &mut numbers, &mut files)?;
        numbers.retain(|key, _| {
            !files.contains_key(key)
                || slots.values().any(|slot| {
                    matches!(slot.blocks(), [ftoo_manifest::corpus::SlotBlock::SeriesList { items }]
                if items.iter().any(|item| item.key == *key))
                })
        });
    }
    Ok(numbers)
}

const BOX_COMPANION: &str = "documents/paper/explainer/explainer.tex";

fn box_sources(
    inputs: &BTreeMap<String, Vec<u8>>,
    include_companion: bool,
) -> Result<Vec<(&str, &str)>, DestinationError> {
    let mut sources = master_sources("statement", inputs)?;

    if include_companion {
        let bytes = inputs
            .get(BOX_COMPANION)
            .ok_or_else(|| DestinationError::MissingSource(BOX_COMPANION.into()))?;
        sources.push((
            BOX_COMPANION,
            std::str::from_utf8(bytes)
                .map_err(|_| DestinationError::UnsupportedOutline(BOX_COMPANION.into()))?,
        ));
    }
    Ok(sources)
}

fn count_series(
    selected: Option<&[ftoo_manifest::corpus::SlotBlock]>,
    original: &str,
    file: &str,
    ordinals: &mut BTreeMap<ftoo_manifest::corpus::SeriesFamily, usize>,
    keys: &mut BTreeMap<String, String>,
    numbers: &mut BTreeMap<String, String>,
) -> Result<Option<String>, DestinationError> {
    use ftoo_manifest::corpus::{SeriesFamily, SlotBlock};
    if let Some([SlotBlock::SeriesList { items }]) = selected {
        let mut first = None;
        for item in items {
            if keys.insert(item.key.clone(), file.into()).is_some() {
                return Err(DestinationError::DuplicateTarget(item.key.clone()));
            }
            let ordinal = ordinals.entry(item.family).or_default();
            *ordinal += 1;
            let number = format!("{}{ordinal}", item.family.prefix());
            first.get_or_insert_with(|| number.clone());
            if numbers.insert(item.key.clone(), number).is_some() {
                return Err(DestinationError::DuplicateTarget(item.key.clone()));
            }
        }
        return Ok(first);
    }
    if let Some(command) = original.strip_prefix('\\')
        && let Some((name, body)) = command.split_once('{')
        && let Some(family) = SeriesFamily::from_name(name)
    {
        let (key, _) = body
            .split_once('}')
            .ok_or_else(|| DestinationError::UnsupportedOutline(file.into()))?;
        if !family.owns(key) || keys.insert(key.into(), file.into()).is_some() {
            return Err(DestinationError::DuplicateTarget(key.into()));
        }
        let ordinal = ordinals.entry(family).or_default();
        *ordinal += 1;
        let number = format!("{}{ordinal}", family.prefix());
        if numbers.insert(key.into(), number).is_some() {
            return Err(DestinationError::DuplicateTarget(key.into()));
        }
        return Ok(None);
    }
    Ok(None)
}

#[allow(clippy::too_many_lines)] // Selected markers and authored counter events advance in one traversal.
fn number_boxes(
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
    numbers: &mut BTreeMap<String, String>,
    series_files: &mut BTreeMap<String, String>,
) -> Result<(), DestinationError> {
    use ftoo_manifest::corpus::{CheckedSlot, SeriesFamily, SlotBlock};
    let boxes = slots
        .values()
        .filter(|slot| {
            matches!(
                slot.blocks(),
                [SlotBlock::Statement { .. }
                    | SlotBlock::Epist { .. }
                    | SlotBlock::SeriesList { .. }]
            )
        })
        .collect::<Vec<_>>();
    let mut section = -1;
    let mut appendix = false;
    let mut total = 0;
    let mut ordinals = BTreeMap::<SeriesFamily, usize>::new();
    let mut gateways = 0;
    let mut appendix_blocks = 0;
    let (mut statements, mut epistemology) = (0, 0);
    let include_companion = boxes
        .iter()
        .any(|slot| slot.document() == "explainer-pilot");
    let sources = box_sources(inputs, include_companion)?;
    for (file, source) in sources {
        let continuous = file == BOX_COMPANION;
        if continuous {
            statements = 0;
        }
        for raw in source.lines() {
            let marker = raw.trim().strip_prefix("% generated: ");
            let native = marker.and_then(|id| slots.get(id));
            let selected = native.map(CheckedSlot::blocks);
            let original = without_comment(raw).trim_start();
            if !continuous && original.starts_with("\\appendix") {
                appendix = true;
                section = -1;
            }
            if !continuous
                && (original.starts_with("\\section{")
                    || original.starts_with("\\section[")
                    || matches!(selected, Some([SlotBlock::Heading { level, star: false, .. }]) if level == "section"))
            {
                section += 1;
                statements = 0;
                epistemology = 0;
                ordinals.clear();
                appendix_blocks = 0;
            }
            if let Some([SlotBlock::Gateway { key, .. }]) = selected {
                gateways += 1;
                let roman = ["I", "II"]
                    .get(gateways - 1)
                    .ok_or_else(|| DestinationError::UnsupportedOutline(file.into()))?;
                if numbers.insert(key.clone(), (*roman).into()).is_some() {
                    return Err(DestinationError::DuplicateTarget(key.clone()));
                }
            } else if original.starts_with("\\gateway{") {
                gateways += 1;
            }
            if let Some([SlotBlock::AppBlock { key, .. }]) = selected {
                appendix_blocks += 1;
                let number = result_number(section, appendix_blocks, appendix, file)?;
                if numbers.insert(key.clone(), number).is_some() {
                    return Err(DestinationError::DuplicateTarget(key.clone()));
                }
            } else if original.starts_with("\\appblock{") || original.starts_with("\\appblockrow{")
            {
                appendix_blocks += 1;
            }
            if let Some(number) = count_series(
                selected,
                original,
                file,
                &mut ordinals,
                series_files,
                numbers,
            )? && let Some(slot) = native
            {
                if numbers.insert(slot.id().into(), number).is_some() {
                    return Err(DestinationError::DuplicateTarget(slot.id().into()));
                }
                continue;
            }
            let ordinal = if original.starts_with("\\begin{statement}")
                || matches!(selected, Some([SlotBlock::Statement { .. }]))
            {
                statements += 1;
                statements
            } else if original.starts_with("\\begin{epist}")
                || matches!(selected, Some([SlotBlock::Epist { .. }]))
            {
                total += 1;
                if continuous || total > 1 {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "episttotal at {file}"
                    )));
                }
                epistemology += 1;
                epistemology
            } else {
                continue;
            };
            if let Some(slot) = native {
                let number = if continuous {
                    ordinal.to_string()
                } else {
                    result_number(section, ordinal, appendix, file)?
                };
                if numbers.insert(slot.id().into(), number).is_some() {
                    return Err(DestinationError::DuplicateTarget(slot.id().into()));
                }
            }
        }
    }
    if let Some(slot) = boxes.iter().find(|slot| !numbers.contains_key(slot.id())) {
        return Err(DestinationError::MissingHeading(slot.id().into()));
    }
    Ok(())
}

fn result_prefix(kind: &str, main: &str) -> Result<&'static str, DestinationError> {
    let (prefix, declaration) = match kind {
        "theorem" => (
            "Thm.",
            r"\zcLanguageSetup{english}{ type=theorem,     Name-sg={Thm.},   name-sg={Thm.},   Name-pl={Thms.},   name-pl={Thms.} }",
        ),
        "proposition" => (
            "Prop.",
            r"\zcLanguageSetup{english}{ type=proposition, Name-sg={Prop.},  name-sg={Prop.},  Name-pl={Props.},  name-pl={Props.} }",
        ),
        "lemma" => (
            "Lem.",
            r"\zcLanguageSetup{english}{ type=lemma,       Name-sg={Lem.},   name-sg={Lem.},   Name-pl={Lems.},   name-pl={Lems.} }",
        ),
        "corollary" => (
            "Cor.",
            r"\zcLanguageSetup{english}{ type=corollary,   Name-sg={Cor.},   name-sg={Cor.},   Name-pl={Cors.},   name-pl={Cors.} }",
        ),
        "definition" => (
            "Def.",
            r"\zcLanguageSetup{english}{ type=definition,  Name-sg={Def.},   name-sg={Def.},   Name-pl={Defs.},   name-pl={Defs.} }",
        ),
        "remark" => (
            "Rem.",
            r"\zcLanguageSetup{english}{ type=remark,      Name-sg={Rem.},   name-sg={Rem.},   Name-pl={Rems.},   name-pl={Rems.} }",
        ),
        "postulate" => (
            "Post.",
            r"\zcLanguageSetup{english}{ type=postulate,   Name-sg={Post.},  name-sg={Post.},  Name-pl={Posts.},  name-pl={Posts.} }",
        ),
        _ => {
            return Err(DestinationError::UnsupportedOutline(format!(
                "result reference kind {kind}"
            )));
        }
    };
    if main
        .lines()
        .filter(|line| line.trim() == declaration)
        .count()
        != 1
    {
        return Err(DestinationError::UnsupportedOutline(format!(
            "result reference declaration {kind} at documents/paper/main.tex"
        )));
    }
    Ok(prefix)
}

fn result_target(
    label: &str,
    file: &str,
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
) -> Result<Target, DestinationError> {
    let (_, references) = result_inventory(inputs, slots, true)?;
    let (kind, number, actual_file) = references
        .get(label)
        .ok_or_else(|| DestinationError::MissingHeading(label.into()))?;
    if actual_file != file {
        return Err(DestinationError::UnsupportedOutline(format!(
            "{label} in {actual_file}, declared in {file}"
        )));
    }
    let main = inputs
        .get("documents/paper/main.tex")
        .ok_or_else(|| DestinationError::MissingSource("documents/paper/main.tex".into()))?;
    let main = std::str::from_utf8(main)
        .map_err(|_| DestinationError::UnsupportedOutline("documents/paper/main.tex".into()))?;
    let prefix = result_prefix(kind, main)?;
    let locator = format!("{prefix} {number}");
    Ok(Target {
        document: Reading::Paper,
        label: label.into(),
        decoded_title: format!("{} {number}", kind[..1].to_ascii_uppercase() + &kind[1..]),
        address: Address::Result,
        available: false,
        locator,
    })
}

#[derive(Clone)]
enum EquationEvent {
    Section,
    Appendix,
    AssignSection(i32),
    Display(ftoo_manifest::corpus::EquationDraft),
}

fn equation_error(file: &str, line: usize, reason: &str) -> DestinationError {
    DestinationError::UnsupportedOutline(format!("equation {reason} at {file}:{line}"))
}

fn equation_number(
    section: i32,
    ordinal: u32,
    appendix: bool,
    file: &str,
    line: usize,
) -> Result<String, DestinationError> {
    if appendix {
        let letter = u8::try_from(section)
            .ok()
            .filter(|value| *value < 26)
            .ok_or_else(|| equation_error(file, line, "appendix section"))?;
        Ok(format!("{}.{}", char::from(b'A' + letter), ordinal))
    } else {
        Ok(format!("{section}.{ordinal}"))
    }
}

#[allow(clippy::too_many_arguments)] // The source-order counter and both destination maps advance together.
fn count_equation(
    draft: &ftoo_manifest::corpus::EquationDraft,
    file: &str,
    section: i32,
    appendix: bool,
    ordinal: &mut u32,
    found: &mut BTreeMap<String, (String, String)>,
    fragments: &mut BTreeSet<String>,
    row_numbers: &mut EquationRowNumbers,
) -> Result<(), DestinationError> {
    use ftoo_manifest::corpus::{EquationKind, NumberingKind, Suppression};
    for (row_index, row) in draft.rows.iter().enumerate() {
        let suppressed = draft.starred || row.suppression != Suppression::None;
        let event = draft
            .numbering
            .iter()
            .find(|event| event.row == row_index)
            .ok_or_else(|| equation_error(file, row.site.start_line, "missing numbering event"))?;
        let expected = if draft.starred {
            NumberingKind::Starred
        } else {
            match row.suppression {
                Suppression::None => NumberingKind::Automatic,
                Suppression::Notag => NumberingKind::Notag,
                Suppression::Nonumber => NumberingKind::Nonumber,
            }
        };
        if event.kind != expected
            || draft
                .numbering
                .iter()
                .filter(|event| event.row == row_index)
                .count()
                != 1
        {
            return Err(equation_error(
                file,
                row.site.start_line,
                "contradictory suppression",
            ));
        }
        if draft.kind == EquationKind::Equation && row_index > 0 {
            return Err(equation_error(
                file,
                row.site.start_line,
                "outer equation rows",
            ));
        }
        if suppressed && (row.label.is_some() || row.tag.is_some()) {
            return Err(equation_error(
                file,
                row.site.start_line,
                "label on suppressed row",
            ));
        }
        if row.label.is_some() && row.tag.is_some() {
            return Err(equation_error(
                file,
                row.site.start_line,
                "ambiguous row labels",
            ));
        }
        if suppressed {
            continue;
        }
        *ordinal = ordinal
            .checked_add(1)
            .ok_or_else(|| equation_error(file, row.site.start_line, "counter overflow"))?;
        let number = equation_number(section, *ordinal, appendix, file, row.site.start_line)?;
        row_numbers.insert(
            (file.into(), draft.site.start_byte, row_index),
            number.clone(),
        );
        for key in row
            .label
            .iter()
            .map(|label| label.key.as_str())
            .chain(row.tag.iter().map(|tag| tag.key.as_str()))
        {
            let fragment = equation_fragment(key)
                .ok_or_else(|| DestinationError::InvalidFragment(key.into()))?;
            if !fragments.insert(fragment)
                || found
                    .insert(key.into(), (number.clone(), file.into()))
                    .is_some()
            {
                return Err(DestinationError::DuplicateTarget(key.into()));
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)] // The traversal state is updated together in source order.
fn apply_equation_event(
    event: EquationEvent,
    file: &str,
    line: usize,
    section: &mut i32,
    ordinal: &mut u32,
    appendix: &mut bool,
    found: &mut BTreeMap<String, (String, String)>,
    fragments: &mut BTreeSet<String>,
    row_numbers: &mut EquationRowNumbers,
) -> Result<(), DestinationError> {
    match event {
        EquationEvent::Section => {
            *section = section
                .checked_add(1)
                .ok_or_else(|| equation_error(file, line, "section overflow"))?;
            *ordinal = 0;
        }
        EquationEvent::Appendix => {
            if *appendix {
                return Err(equation_error(file, line, "duplicate appendix"));
            }
            *appendix = true;
            *section = -1;
        }
        EquationEvent::AssignSection(value) => *section = value,
        EquationEvent::Display(draft) => {
            count_equation(
                &draft,
                file,
                *section,
                *appendix,
                ordinal,
                found,
                fragments,
                row_numbers,
            )?;
        }
    }
    Ok(())
}

type EquationTargets = BTreeMap<String, (String, String)>;
pub(super) type EquationRowNumbers = BTreeMap<(String, usize, usize), String>;

pub(super) fn slot_displays(
    block: &ftoo_manifest::corpus::SlotBlock,
) -> Vec<&ftoo_manifest::corpus::EquationDraft> {
    use ftoo_manifest::corpus::{ResultChild, SlotBlock};
    fn visit<'a>(
        children: &'a [ResultChild],
        displays: &mut Vec<&'a ftoo_manifest::corpus::EquationDraft>,
    ) {
        for child in children.iter().flat_map(ResultChild::leaves) {
            if let ResultChild::Equation(draft) = child {
                displays.push(draft);
            }
        }
    }
    let mut displays = Vec::new();
    match block {
        SlotBlock::Equation { draft } => displays.push(draft),
        SlotBlock::Result { children, .. }
        | SlotBlock::AppBlock { children, .. }
        | SlotBlock::Statement { children, .. }
        | SlotBlock::Epist { children, .. }
        | SlotBlock::Granting { children, .. } => visit(children, &mut displays),
        SlotBlock::SeriesList { items } => {
            for item in items {
                visit(&item.children, &mut displays);
            }
        }
        SlotBlock::Heading { .. }
        | SlotBlock::Gateway { .. }
        | SlotBlock::Use { .. }
        | SlotBlock::Table { .. }
        | SlotBlock::Paragraph { .. }
        | SlotBlock::Refrain { .. }
        | SlotBlock::FormalNote { .. }
        | SlotBlock::RefrainBody { .. }
        | SlotBlock::Itemize { .. } => {}
    }
    displays
}

#[allow(clippy::too_many_lines)] // One source-order pass keeps headings, assignments, and displays adjacent.
fn equation_inventory(
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
) -> Result<(EquationTargets, usize, EquationRowNumbers), DestinationError> {
    use ftoo_manifest::corpus::{BlockFields, decode_authored_equation_numbering, import_source};
    let path = "documents/paper/macros_overlap.tex";
    let macros = inputs
        .get(path)
        .ok_or_else(|| DestinationError::MissingSource(path.into()))?;
    if macros.as_slice() != super::inherited_support::compared_macros().as_bytes()
        || !std::str::from_utf8(macros)
            .is_ok_and(|text| text.contains(r"\numberwithin{equation}{section}"))
    {
        return Err(DestinationError::UnsupportedOutline(format!(
            "equation declaration at {path}"
        )));
    }
    let mut section = -1_i32;
    let mut ordinal = 0_u32;
    let mut appendix = false;
    let mut found = BTreeMap::new();
    let mut fragments = BTreeSet::new();
    let mut numbered_rows = 0usize;
    let mut row_numbers = EquationRowNumbers::new();
    for (file, source) in master_sources("equation", inputs)? {
        let markers = slots
            .iter()
            .filter(|(_, slot)| slot.document() == "paper-pilot")
            .map(|(id, _)| (id.clone(), "corpus-slot".into()))
            .collect::<Vec<_>>();
        let imported = import_source(file, source.as_bytes(), "captured".into(), &markers)
            .map_err(|_| equation_error(file, 1, "import"))?;
        let mut events = Vec::new();
        let mut offset = 0;
        for (index, raw) in source.split_inclusive('\n').enumerate() {
            let line = without_comment(raw).trim();
            if line == r"\appendix" {
                events.push((offset, EquationEvent::Appendix));
            } else if line.starts_with(r"\section") {
                if line.starts_with(r"\section{") || line == r"\section" {
                    events.push((offset, EquationEvent::Section));
                } else if !line.starts_with(r"\section*{") {
                    return Err(equation_error(file, index + 1, "section form"));
                }
            } else if line.starts_with(r"\setcounter{section}") {
                let value = line
                    .strip_prefix(r"\setcounter{section}{")
                    .and_then(|rest| rest.strip_suffix('}'))
                    .and_then(|value| value.parse::<i32>().ok())
                    .ok_or_else(|| equation_error(file, index + 1, "section assignment"))?;
                events.push((offset, EquationEvent::AssignSection(value)));
            } else if [
                r"\setcounter{equation}",
                r"\addtocounter{equation}",
                r"\stepcounter{equation}",
                r"\refstepcounter{equation}",
                r"\counterwithin{equation}",
                r"\counterwithout{equation}",
                r"\numberwithin{equation}",
                r"\addtocounter{section}",
                r"\stepcounter{section}",
                r"\refstepcounter{section}",
            ]
            .iter()
            .any(|command| line.contains(command))
            {
                return Err(equation_error(file, index + 1, "counter command"));
            }
            offset += raw.len();
        }
        for block in &imported.blocks {
            match &block.fields {
                BlockFields::NativeInclusion { unit, role, .. } if role == "corpus-slot" => {
                    if let Some(slot) = slots.get(unit) {
                        for child in slot.blocks() {
                            if matches!(child, ftoo_manifest::corpus::SlotBlock::Heading { level, star: false, .. } if level == "section")
                            {
                                events.push((block.site.start_byte, EquationEvent::Section));
                            }
                            for draft in slot_displays(child) {
                                events.push((
                                    block.site.start_byte,
                                    EquationEvent::Display(draft.clone()),
                                ));
                            }
                        }
                    }
                }
                _ => {
                    for draft in decode_authored_equation_numbering(
                        file,
                        source,
                        block.site.start_byte,
                        block.site.end_byte,
                    )
                    .map_err(|fault| {
                        equation_error(
                            file,
                            block.site.start_line,
                            &format!("numbering projection {fault:?}"),
                        )
                    })? {
                        events.push((draft.site.start_byte, EquationEvent::Display(draft)));
                    }
                }
            }
        }
        events.sort_by_key(|event| event.0);
        for (at, event) in events {
            let line = source[..at].bytes().filter(|byte| *byte == b'\n').count() + 1;
            let display = matches!(event, EquationEvent::Display(_));
            let before = ordinal;
            apply_equation_event(
                event,
                file,
                line,
                &mut section,
                &mut ordinal,
                &mut appendix,
                &mut found,
                &mut fragments,
                &mut row_numbers,
            )?;
            if display {
                numbered_rows = numbered_rows
                    .checked_add(
                        usize::try_from(ordinal - before)
                            .map_err(|_| equation_error(file, line, "row count"))?,
                    )
                    .ok_or_else(|| equation_error(file, line, "row count overflow"))?;
            }
        }
    }
    Ok((found, numbered_rows, row_numbers))
}

pub(super) fn equation_row_numbers(
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
) -> Result<EquationRowNumbers, DestinationError> {
    equation_inventory(inputs, slots).map(|inventory| inventory.2)
}

/// Count the inherited economics events in paper order, including a converted marker.
#[allow(clippy::too_many_lines)] // Counter events and their source-order refusals form one bounded reader.
#[cfg(test)]
pub(super) fn economics_number(
    unit: &str,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> Result<String, DestinationError> {
    economics_number_with_slots(unit, inputs, &BTreeMap::new())
}

#[allow(clippy::too_many_lines)] // The economics counter retains source-order section and environment events.
pub(super) fn economics_number_with_slots(
    unit: &str,
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
) -> Result<String, DestinationError> {
    let support = inputs
        .get("documents/paper/econ_membrane.tex")
        .ok_or_else(|| {
            DestinationError::MissingSource("documents/paper/econ_membrane.tex".into())
        })?;
    let support = std::str::from_utf8(support)
        .map_err(|_| DestinationError::UnsupportedOutline(unit.into()))?;
    if support
        .lines()
        .filter(|line| line.trim() == "\\newcounter{economics}[section]")
        .count()
        != 1
        || support
            .lines()
            .filter(|line| {
                line.trim() == "\\renewcommand{\\theeconomics}{\\thesection.\\arabic{economics}}"
            })
            .count()
            != 1
    {
        return Err(DestinationError::UnsupportedOutline(
            "economics counter definition".into(),
        ));
    }
    let mut section = -1_i32;
    let mut economics = 0_u32;
    let mut found = None;
    let mut open = false;
    for (file, source) in master_sources(unit, inputs)? {
        let mut body = false;
        for (index, raw) in source.lines().enumerate() {
            let marker = raw.trim().strip_prefix("% generated: ");
            let econ_child =
                marker
                    .and_then(|marker| slots.get(marker))
                    .and_then(|slot| match slot.blocks() {
                        [ftoo_manifest::corpus::SlotBlock::Use { unit, role }]
                            if role == "econ" =>
                        {
                            Some(unit.as_str())
                        }
                        _ => None,
                    });
            if body && (marker == Some(unit) || econ_child.is_some()) {
                if open
                    || section < 0
                    || found.is_some() && (marker == Some(unit) || econ_child == Some(unit))
                {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "{file}:{}",
                        index + 1
                    )));
                }
                economics += 1;
                if marker == Some(unit) || econ_child == Some(unit) {
                    found = Some(format!("{section}.{economics}"));
                }
                continue;
            }
            let line = without_comment(raw).trim();
            if line == "\\begin{document}" {
                body = true;
                continue;
            }
            if line == "\\end{document}" {
                body = false;
                continue;
            }
            if !body {
                continue;
            }
            if let Some(marker) = raw.trim().strip_prefix("% generated: ") {
                if matches!(slots.get(marker).map(ftoo_manifest::corpus::CheckedSlot::blocks), Some([ftoo_manifest::corpus::SlotBlock::Heading { level, star: false, .. }]) if level == "section")
                {
                    section += 1;
                    economics = 0;
                }
            } else if line.starts_with("\\section{") {
                argument(line, "\\section")
                    .filter(|(_, tail)| tail.is_empty())
                    .ok_or_else(|| {
                        DestinationError::UnsupportedOutline(format!("{file}:{}", index + 1))
                    })?;
                section += 1;
                economics = 0;
            } else if line.starts_with("\\begin{econ}") {
                if open || section < 0 {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "{file}:{}",
                        index + 1
                    )));
                }
                economics += 1;
                open = true;
            } else if line == "\\end{econ}"
                || line
                    .strip_prefix("\\PaperBoxEnding{")
                    .is_some_and(|rest| rest.contains('}') && rest.ends_with("\\end{econ}"))
            {
                if !open {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "{file}:{}",
                        index + 1
                    )));
                }
                open = false;
            } else if [
                "\\setcounter{section}",
                "\\setcounter{economics}",
                "\\stepcounter{section}",
                "\\stepcounter{economics}",
                "\\addtocounter{section}",
                "\\addtocounter{economics}",
            ]
            .iter()
            .any(|word| line.contains(word))
            {
                return Err(DestinationError::UnsupportedOutline(format!(
                    "{file}:{}",
                    index + 1
                )));
            }
        }
    }
    if open {
        return Err(DestinationError::UnsupportedOutline(
            "unclosed economics environment".into(),
        ));
    }
    found.ok_or_else(|| DestinationError::MissingSource(unit.into()))
}

/// Decode only the literal heading spelling carried by the checked paper manifest.
pub(super) fn economics_title(
    target: &str,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> Result<String, DestinationError> {
    let source = inputs
        .get("documents/paper/data/ftoo_manifest.tex")
        .ok_or_else(|| {
            DestinationError::MissingSource("documents/paper/data/ftoo_manifest.tex".into())
        })?;
    let source = std::str::from_utf8(source)
        .map_err(|_| DestinationError::UnsupportedOutline(target.into()))?;
    let prefix = format!("\\prop_gput:Nnn \\g_ftoo_id_to_heading_prop {{ {target} }} {{ ");
    let found: Vec<_> = source
        .lines()
        .filter_map(|line| {
            line.strip_prefix(&prefix)
                .and_then(|tail| tail.strip_suffix(" }"))
        })
        .collect();
    if found.len() != 1
        || found[0]
            .chars()
            .any(|c| !c.is_ascii_alphabetic() && c != '~' && c != ' ')
    {
        return Err(DestinationError::MissingHeading(target.into()));
    }
    Ok(found[0].replace('~', " "))
}

#[cfg(test)]
pub(super) fn target_from_inputs(
    label: &str,
    mints: &BTreeMap<String, ftoo_manifest::MintOrigin>,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> Result<Target, DestinationError> {
    target_from_inputs_with_slots(label, mints, inputs, &BTreeMap::new())
}

fn equation_destination(
    label: &str,
    number: &str,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> Result<Target, DestinationError> {
    let main = std::str::from_utf8(
        inputs
            .get("documents/paper/main.tex")
            .ok_or_else(|| DestinationError::MissingSource("documents/paper/main.tex".into()))?,
    )
    .map_err(|_| DestinationError::UnsupportedOutline("main equation prefix".into()))?;
    if !main.contains("type=equation, Name-sg={Eq.}, name-sg={Eq.}") {
        return Err(DestinationError::UnsupportedOutline(
            "main equation prefix".into(),
        ));
    }
    Ok(Target {
        document: Reading::Paper,
        label: label.into(),
        decoded_title: format!("Equation {number}"),
        address: Address::Equation,
        available: false,
        locator: format!("Eq. {number}"),
    })
}

#[allow(clippy::too_many_lines)] // Heading and checked equation destinations share one source scan.
pub(super) fn target_from_inputs_with_slots(
    label: &str,
    mints: &BTreeMap<String, ftoo_manifest::MintOrigin>,
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
) -> Result<Target, DestinationError> {
    use ftoo_manifest::{LabelSite, MintKind, MintOrigin};
    let file = match mints.get(label) {
        Some(MintOrigin {
            kind: MintKind::PaperTex,
            site: LabelSite::PaperMintFile { file },
        }) => file,
        Some(MintOrigin {
            kind: MintKind::UnitPaperMint,
            site: LabelSite::UnitPaperMint { unit, selector, .. },
        }) => {
            slots
                .get(unit.as_str())
                .filter(|slot| {
                    slot.document() == "paper-pilot"
                        && slot
                            .equation_mints()
                            .iter()
                            .any(|mint| mint.key == label && mint.selector == *selector)
                })
                .ok_or_else(|| DestinationError::UnknownTarget(label.into()))?;
            let inventory = equation_inventory(inputs, slots)?.0;
            let (number, _) = inventory
                .get(label)
                .ok_or_else(|| DestinationError::UnknownTarget(label.into()))?;
            return equation_destination(label, number, inputs);
        }
        _ => return Err(DestinationError::UnknownTarget(label.into())),
    };
    if [
        ftoo_manifest::corpus::SeriesFamily::Buildable,
        ftoo_manifest::corpus::SeriesFamily::Refusal,
        ftoo_manifest::corpus::SeriesFamily::Theorem,
        ftoo_manifest::corpus::SeriesFamily::Will,
    ]
    .into_iter()
    .any(|family| family.owns(label))
    {
        let mut numbers = BTreeMap::new();
        let mut files = BTreeMap::new();
        number_boxes(inputs, slots, &mut numbers, &mut files)?;
        if let Some(actual) = files.get(label) {
            if actual != file {
                return Err(DestinationError::UnsupportedOutline(label.into()));
            }
            return Ok(Target {
                document: Reading::Paper,
                label: label.into(),
                decoded_title: format!("Series item {}", numbers[label]),
                address: Address::Result,
                available: false,
                locator: numbers.remove(label).expect("counted series item"),
            });
        }
    }
    let sources = master_sources(label, inputs)?;
    let mut outline = Outline {
        label,
        document: Reading::Paper,
        section: -1,
        subsection: 0,
        appendix: None,
        pending: None,
        found: None,
        located_errors: true,
    };
    let mut outline_fault = None;
    for (path, source) in sources {
        if let Err(error) = scan_source(&mut outline, path, source, slots) {
            if matches!(error, DestinationError::MissingHeading(_)) {
                outline_fault = Some(error);
                break;
            }
            return Err(error);
        }
    }
    if outline.found.is_none() {
        let owns_label = |draft: &ftoo_manifest::corpus::EquationDraft| {
            draft.rows.iter().any(|row| {
                row.label.as_ref().is_some_and(|value| value.key == label)
                    || row.tag.as_ref().is_some_and(|value| value.key == label)
            })
        };
        let slot_owns_label = slots.values().any(|slot| {
            slot.document() == "paper-pilot"
                && slot.blocks().iter().flat_map(slot_displays).any(owns_label)
        });
        let authored_owns_label = inputs.get(file).is_some_and(|source| {
            std::str::from_utf8(source).is_ok_and(|text| {
                let marker = format!("{{{label}}}");
                let has_display =
                    text.contains(r"\begin{equation") || text.contains(r"\begin{align");
                let located_marker = [r"\label", r"\ftoolabel", r"\eqtag", r"\eqtag*"]
                    .iter()
                    .any(|command| {
                        let needle = format!("{command}{marker}");
                        text.match_indices(&needle).any(|(at, _)| {
                            let begin = [r"\begin{equation", r"\begin{align"]
                                .iter()
                                .filter_map(|command| text[..at].rfind(command))
                                .max();
                            let end = [r"\end{equation", r"\end{align"]
                                .iter()
                                .filter_map(|command| text[..at].rfind(command))
                                .max();
                            begin.is_some_and(|begin| end.is_none_or(|end| begin > end))
                        })
                    });
                has_display
                    && match ftoo_manifest::corpus::decode_authored_equation_numbering(
                        file,
                        text,
                        0,
                        text.len(),
                    ) {
                        Ok(drafts) => drafts.iter().any(&owns_label) || located_marker,
                        Err(_) => located_marker,
                    }
            })
        });
        if slot_owns_label || authored_owns_label {
            let inventory = equation_inventory(inputs, slots)?.0;
            if let Some((number, actual_file)) = inventory.get(label) {
                if actual_file != file {
                    return Err(DestinationError::UnsupportedOutline(format!(
                        "{label} in {actual_file}, declared in {file}"
                    )));
                }
                return equation_destination(label, number, inputs);
            }
        }
    }
    if let Some(error) = outline_fault {
        return Err(error);
    }
    let Some((target, actual_file)) = outline.found else {
        let marker = format!("\\hdr{{{label}}}");
        let authored = inputs.get(file).and_then(|bytes| std::str::from_utf8(bytes).ok())
            .is_some_and(|text| text.contains(&marker) || text.match_indices("\\begin{").any(|(start, _)| {
                matches!(ftoo_manifest::corpus::ResultHeader::from_opening(file, text, start), Some(ftoo_manifest::corpus::ResultHeader::Unbacked { key, .. }) if key == label)
            }));
        if !authored {
            return Err(DestinationError::MissingHeading(label.into()));
        }
        return result_target(label, file, inputs, slots);
    };
    if &actual_file != file {
        return Err(DestinationError::UnsupportedOutline(format!(
            "{label} in {actual_file}, declared in {file}"
        )));
    }
    Ok(target)
}

pub(super) fn fragment(target: &Target) -> Result<String, DestinationError> {
    let candidate = match &target.address {
        Address::Heading { override_fragment } => override_fragment
            .clone()
            .or_else(|| title_fragment(&target.decoded_title)),
        Address::Result => result_fragment(&target.label),
        Address::Equation => equation_fragment(&target.label),
        Address::Virtue => Some(format!("virtue-{}", target.decoded_title)),
    }
    .ok_or_else(|| DestinationError::InvalidFragment(target.label.clone()))?;
    if !valid_fragment(&candidate) {
        return Err(DestinationError::InvalidFragment(target.label.clone()));
    }
    Ok(candidate)
}

/// Resolve each referenced unavailable target once, in first-reference order.
pub(super) fn resolve(
    targets: &[Target],
    references: &[Reference],
    body_fragments: &[(Reading, String)],
    language: &str,
) -> Result<Vec<IndexEntry>, DestinationError> {
    let message =
        message(language).ok_or_else(|| DestinationError::MissingMessage(language.to_owned()))?;
    let mut known = BTreeMap::new();
    let mut fragments = BTreeSet::new();
    for (document, fragment) in body_fragments {
        if !valid_fragment(fragment) {
            return Err(DestinationError::InvalidFragment(fragment.clone()));
        }
        if !fragments.insert((*document, fragment.clone())) {
            return Err(DestinationError::DuplicateFragment {
                document: *document,
                fragment: fragment.clone(),
            });
        }
    }
    for target in targets {
        if known.insert(target.label.as_str(), target).is_some() {
            return Err(DestinationError::DuplicateTarget(target.label.clone()));
        }
    }
    let mut references = references.to_vec();
    references.sort_by_key(|reference| (reference.document, reference.position));
    let mut first = BTreeMap::new();
    for reference in references {
        let target = known
            .get(reference.target.as_str())
            .ok_or_else(|| DestinationError::UnknownTarget(reference.target.clone()))?;
        if target.available {
            let fragment = fragment(target)?;
            if !fragments.contains(&(target.document, fragment.clone())) {
                return Err(DestinationError::MissingBody {
                    document: target.document,
                    fragment,
                });
            }
            continue;
        }
        if matches!(target.address, Address::Equation) {
            return Err(DestinationError::MissingBody {
                document: target.document,
                fragment: fragment(target)?,
            });
        }
        first
            .entry(target.label.as_str())
            .or_insert((reference.document, reference.position));
    }
    let mut entries = Vec::new();
    for (label, (document, position)) in first {
        let target = known[label];
        let fragment = fragment(target)?;
        if !fragments.insert((target.document, fragment.clone())) {
            return Err(DestinationError::DuplicateFragment {
                document: target.document,
                fragment,
            });
        }
        let entry = IndexEntry {
            document: target.document,
            language: language.into(),
            fragment,
            title: target.decoded_title.clone(),
            locator: target.locator.clone(),
            message,
        };
        entries.push((document, position, entry));
    }
    entries.sort_by(|left, right| {
        (left.0, left.1, &left.2.fragment).cmp(&(right.0, right.1, &right.2.fragment))
    });
    for (_, _, entry) in &entries {
        let reader = format!("{} {} {}", entry.fragment, entry.title, entry.message);
        if let Some(label) = known.keys().find(|label| reader.contains(**label)) {
            return Err(DestinationError::ReaderLabel((*label).to_owned()));
        }
        if let Some(range) = ftoo_manifest::reader_label_literals(&reader).first() {
            return Err(DestinationError::ReaderLabel(
                reader[range.clone()].to_owned(),
            ));
        }
    }
    Ok(entries.into_iter().map(|(_, _, entry)| entry).collect())
}

/// A complete release cannot retain an unavailable destination or content gap.
pub(super) fn release(entries: &[IndexEntry], gaps: bool) -> Result<(), DestinationError> {
    if entries.is_empty() && !gaps {
        Ok(())
    } else {
        Err(DestinationError::ReleaseUnavailable {
            entries: entries.len(),
            gaps,
        })
    }
}

#[cfg(test)]
pub(super) fn expand_heading_markers(
    root: &std::path::Path,
    inputs: &mut BTreeMap<String, Vec<u8>>,
) {
    for (path, bytes) in inputs.iter_mut() {
        if !path.starts_with("documents/paper/parts/") {
            continue;
        }
        let source = String::from_utf8(bytes.clone()).expect("fixture source is UTF-8");
        let expanded = source
            .lines()
            .map(|line| {
                let Some(unit) = line.trim().strip_prefix("% generated: ") else {
                    return format!("{line}\n");
                };
                let fragment = root.join(format!(
                    "generated/documents/paper-pilot/{}.tex",
                    unit.replace(':', "-")
                ));
                let Ok(body) = std::fs::read_to_string(fragment) else {
                    return format!("{line}\n");
                };
                if [
                    "\\section{",
                    "\\subsection{",
                    "\\part{",
                    "\\part*{",
                    "\\coda{",
                ]
                .iter()
                .any(|prefix| body.starts_with(prefix))
                {
                    body
                } else {
                    format!("{line}\n")
                }
            })
            .collect::<String>();
        *bytes = expanded.into_bytes();
    }
}

pub(super) fn table_fragment(key: &str) -> String {
    format!("table-{}", key.replace(':', "-"))
}

/// Use the checked auxiliary locator for the paper. The explainer's three
/// caption events belong to a separate counter and a separate fragment set.
pub(super) fn table_sites<'a>(
    tables: impl Iterator<Item = (&'a str, &'a str)>,
    paired: &BTreeMap<String, super::registry::CompanionTarget>,
    sites: &mut BTreeMap<String, String>,
    routes: &mut BTreeMap<String, String>,
    explainer: bool,
) {
    let mut ids = BTreeSet::new();
    let mut ordinal = 0;
    for (key, title) in tables {
        let id = table_fragment(key);
        assert!(ids.insert(id.clone()), "duplicate table destination {id}");
        let old = routes.insert(key.into(), format!("#{id}"));
        assert!(!old.is_some_and(|route| route.starts_with('#')));
        if title.is_empty() || key == "visible-index" {
            continue;
        }
        let locator = if explainer {
            assert!(key.starts_with("xtbl:"));
            ordinal += 1;
            format!("Table {ordinal}")
        } else {
            assert!(key.starts_with("tbl:"));
            let locator = &paired[key].locator;
            assert!(
                locator.starts_with("Table ") || locator.starts_with("appendix "),
                "{key}"
            );
            locator.clone()
        };
        sites.insert(key.into(), locator);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equation(source: &str) -> ftoo_manifest::corpus::EquationDraft {
        ftoo_manifest::corpus::decode_equation("fixture.tex", source, 0, &mut |_| {
            Ok(ftoo_manifest::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap()
    }

    #[test]
    fn statement_and_series_number_displays_in_child_order() {
        use ftoo_manifest::corpus::{ResultChild, SeriesFamily, SeriesItem, SlotBlock};
        let display = |key| {
            ResultChild::Equation(equation(&format!(
                "\\begin{{equation}}x\\label{{{key}}}\\end{{equation}}"
            )))
        };
        let blocks = [
            SlotBlock::Statement {
                label: String::new(),
                title: Vec::new(),
                grade: None,
                children: vec![display("eq:statement")],
            },
            SlotBlock::SeriesList {
                items: vec![SeriesItem {
                    family: SeriesFamily::Theorem,
                    key: "T:series".into(),
                    title: Vec::new(),
                    children: vec![display("eq:first"), display("eq:second")],
                }],
            },
        ];
        let displays: Vec<_> = blocks.iter().flat_map(slot_displays).collect();
        let labels: Vec<_> = displays
            .iter()
            .map(|draft| draft.rows[0].label.as_ref().unwrap().key.as_str())
            .collect();
        assert_eq!(labels, ["eq:statement", "eq:first", "eq:second"]);
    }

    #[test]
    fn equation_rows_assignments_and_appendix_follow_source_order() {
        let mut section = -1;
        let mut ordinal = 0;
        let mut appendix = false;
        let mut found = BTreeMap::new();
        let mut fragments = BTreeSet::new();
        let mut row_numbers = EquationRowNumbers::new();
        macro_rules! apply {
            ($event:expr) => {
                apply_equation_event(
                    $event,
                    "fixture.tex",
                    1,
                    &mut section,
                    &mut ordinal,
                    &mut appendix,
                    &mut found,
                    &mut fragments,
                    &mut row_numbers,
                )
                .unwrap()
            };
        }
        apply!(EquationEvent::Display(equation(
            r"\begin{equation}x\label{eq:before}\end{equation}"
        )));
        assert_eq!(found["eq:before"].0, "-1.1");
        apply!(EquationEvent::AssignSection(5));
        assert_eq!(ordinal, 1);
        apply!(EquationEvent::Display(equation(
            r"\begin{align}x&y\label{eq:first}\\z&w\notag\\a&b\label{eq:last}\end{align}"
        )));
        assert_eq!(found["eq:first"].0, "5.2");
        assert_eq!(found["eq:last"].0, "5.3");
        apply!(EquationEvent::Section);
        assert_eq!((section, ordinal), (6, 0));
        apply!(EquationEvent::Appendix);
        apply!(EquationEvent::Section);
        apply!(EquationEvent::Display(equation(
            r"\begin{equation}x\label{eq:appendix}\end{equation}"
        )));
        assert_eq!(found["eq:appendix"].0, "A.1");
    }

    #[test]
    #[allow(clippy::too_many_lines)] // The refusal cases share one counter and collision state.
    fn equation_labels_suppression_tags_duplicates_and_overflow_refuse() {
        use ftoo_manifest::corpus::{EquationLabel, NumberingKind, Suppression};
        let mut found = BTreeMap::new();
        let mut fragments = BTreeSet::new();
        let mut row_numbers = EquationRowNumbers::new();
        let mut ordinal = 0;
        let tagged = equation(r"\begin{equation}x\eqtag*{eq:tag}{reader $x$}\end{equation}");
        count_equation(
            &tagged,
            "fixture.tex",
            0,
            false,
            &mut ordinal,
            &mut found,
            &mut fragments,
            &mut row_numbers,
        )
        .unwrap();
        assert_eq!(found["eq:tag"].0, "0.1");
        assert!(!found.contains_key("reader"));
        let mut suppressed = equation(r"\begin{align}x&y\notag\end{align}");
        suppressed.rows[0].label = Some(EquationLabel {
            key: "eq:bad".into(),
            owner_row: 0,
            site: suppressed.rows[0].site.clone(),
        });
        assert!(
            count_equation(
                &suppressed,
                "fixture.tex",
                0,
                false,
                &mut ordinal,
                &mut found,
                &mut fragments,
                &mut row_numbers
            )
            .is_err()
        );
        suppressed.rows[0].label = None;
        suppressed.rows[0].suppression = Suppression::Nonumber;
        assert!(
            count_equation(
                &suppressed,
                "fixture.tex",
                0,
                false,
                &mut ordinal,
                &mut found,
                &mut fragments,
                &mut row_numbers
            )
            .is_err()
        );
        let mut ambiguous = tagged.clone();
        ambiguous.rows[0].label = Some(EquationLabel {
            key: "eq:other".into(),
            owner_row: 0,
            site: ambiguous.rows[0].site.clone(),
        });
        assert!(
            count_equation(
                &ambiguous,
                "fixture.tex",
                0,
                false,
                &mut ordinal,
                &mut found,
                &mut fragments,
                &mut row_numbers
            )
            .is_err()
        );
        assert!(
            count_equation(
                &tagged,
                "fixture.tex",
                0,
                false,
                &mut ordinal,
                &mut found,
                &mut fragments,
                &mut row_numbers
            )
            .is_err()
        );
        let mut overflow = u32::MAX;
        let plain = equation(r"\begin{equation}x\end{equation}");
        assert!(
            count_equation(
                &plain,
                "fixture.tex",
                0,
                false,
                &mut overflow,
                &mut found,
                &mut fragments,
                &mut row_numbers
            )
            .is_err()
        );
        assert_eq!(tagged.numbering[0].kind, NumberingKind::Automatic);
        assert!(requires_zcref(&Address::Equation));
    }

    #[test]
    fn equation_general_tags_and_missing_screen_body_refuse() {
        for source in [
            r"\begin{equation}x\tag{one}\end{equation}",
            r"\begin{equation}x\tag*{one}\end{equation}",
        ] {
            assert!(
                ftoo_manifest::corpus::decode_equation("fixture.tex", source, 0, &mut |_| {
                    Ok(ftoo_manifest::ExprDraft::Literal { value: "x".into() })
                })
                .is_err()
            );
        }
        let target = Target {
            document: Reading::Paper,
            label: "eq:forward".into(),
            decoded_title: "Equation 0.1".into(),
            address: Address::Equation,
            available: false,
            locator: "Eq. 0.1".into(),
        };
        let reference = Reference {
            document: Reading::Paper,
            position: 0,
            target: "eq:forward".into(),
        };
        assert!(matches!(
            resolve(
                std::slice::from_ref(&target),
                std::slice::from_ref(&reference),
                &[],
                "en"
            ),
            Err(DestinationError::MissingBody { .. })
        ));
        let fragment = fragment(&target).unwrap();
        let mut available = target;
        available.available = true;
        assert_eq!(
            resolve(
                &[available],
                &[reference],
                &[(Reading::Paper, fragment)],
                "en"
            ),
            Ok(Vec::new())
        );
    }

    #[test]
    fn real_equation_target_uses_source_order() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut inputs = real_outline_inputs();
        let macros = "documents/paper/macros_overlap.tex";
        inputs.insert(macros.into(), std::fs::read(root.join(macros)).unwrap());
        let (inventory, numbered_rows, row_numbers) =
            equation_inventory(&inputs, &BTreeMap::new()).unwrap();
        assert_eq!(inventory.len(), 187);
        assert_eq!(numbered_rows, 188);
        assert_eq!(row_numbers.len(), 188);
        for (key, number) in [
            ("gen:obj", "0.1"),
            ("eq:gen:goods", "0.2"),
            ("eq:gen:trich", "0.8"),
            ("op:cos", "2.1"),
            ("f:ambiv", "2.19"),
            ("dyn:formclose", "4.5"),
            ("eq:dyn:stand", "8.14"),
            ("eq:op:vmoral", "11.1"),
            ("eq:normative:lived-return", "12.1"),
            ("eq:pr:span", "13.5"),
            ("eq:pr:span-proof", "13.8"),
            ("eq:T:certnull-ceiling", "21.1"),
            ("eq:T:justice", "21.3"),
            ("recov:estimand", "A.1"),
            ("eq:recov:component", "A.31"),
        ] {
            assert_eq!(inventory[key].0, number, "{key}");
        }
        let target =
            real_target("eq:gen:trich", "documents/paper/parts/front.tex", &inputs).unwrap();
        assert_eq!(target.address, Address::Equation);
        assert!(target.locator.starts_with("Eq. "));
        assert!(fragment(&target).unwrap().starts_with("equation-"));
        for (key, file, locator) in [
            ("gen:obj", "documents/paper/parts/front.tex", "Eq. 0.1"),
            ("op:cos", "documents/paper/parts/partA.tex", "Eq. 2.1"),
        ] {
            let target = real_target(key, file, &inputs).unwrap();
            assert_eq!(target.address, Address::Equation);
            assert_eq!(target.locator, locator);
        }
    }

    fn real_outline_inputs() -> BTreeMap<String, Vec<u8>> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let list = std::fs::read_to_string(root.join("documents/paper-build/sources.tsv")).unwrap();
        let mut inputs: BTreeMap<_, _> = list
            .lines()
            .filter(|path| {
                *path == "documents/paper/main.tex" || path.starts_with("documents/paper/parts/")
            })
            .map(|path| (path.into(), std::fs::read(root.join(path)).unwrap()))
            .chain(std::iter::once((
                "documents/paper-build/sources.tsv".into(),
                list.as_bytes().to_vec(),
            )))
            .collect();
        expand_heading_markers(&root, &mut inputs);
        inputs
    }

    fn real_target(
        label: &str,
        file: &str,
        inputs: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Target, DestinationError> {
        let mints = BTreeMap::from([(
            label.into(),
            ftoo_manifest::MintOrigin {
                kind: ftoo_manifest::MintKind::PaperTex,
                site: ftoo_manifest::LabelSite::PaperMintFile { file: file.into() },
            },
        )]);
        target_from_inputs(label, &mints, inputs)
    }

    #[test]
    fn series_reference_counts_authored_items_and_rejects_duplicate_anchors() {
        let mut inputs = real_outline_inputs();
        let file = "documents/paper/parts/partG.tex";
        let target = real_target("B:salience", file, &inputs).unwrap();
        assert_eq!(target.locator, "B4");
        assert!(requires_zcref(&target.address));
        assert_eq!(fragment(&target).unwrap(), "result-b-salience");
        replace_input(&mut inputs, file, "B:record", "B:salience");
        assert!(matches!(
            real_target("B:salience", file, &inputs),
            Err(DestinationError::DuplicateTarget(_))
        ));
    }

    #[test]
    fn result_counter_uses_all_preceding_kinds_and_the_compared_declaration() {
        use ftoo_manifest::corpus::admit_slot;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut inputs = real_outline_inputs();
        let support = "documents/paper/macros_overlap.tex";
        inputs.insert(support.into(), std::fs::read(root.join(support)).unwrap());
        let mut slots = BTreeMap::new();
        for fixture in ["result-pool.toml", "result-modest.toml"] {
            let file = format!("units/fixtures/{fixture}");
            let draft = crate::parse_slot(&crate::UnitSource {
                file: file.clone(),
                bytes: std::fs::read(root.join(&file)).unwrap(),
            })
            .unwrap();
            let checked = admit_slot(draft, &file, |_, _, _| false).unwrap();
            slots.insert(checked.id().into(), checked);
        }
        let original = result_numbers(&inputs, &slots).unwrap();
        assert_eq!(original.len(), 2);
        assert!(
            original
                .values()
                .all(|number| number.split_once('.').is_some())
        );
        let mut changed = inputs.clone();
        let source_path = "documents/paper/parts/partA.tex";
        let mut source = String::from_utf8(changed[source_path].clone()).unwrap();
        let begin = source.find("\\begin{definition}[\\hdr{f:eff}]").unwrap();
        let end =
            begin + source[begin..].find("\\end{definition}").unwrap() + "\\end{definition}".len();
        source.replace_range(begin..end, "");
        changed.insert(source_path.into(), source.into_bytes());
        let altered = result_numbers(&changed, &slots).unwrap();
        assert_ne!(altered["result:f:pool"], original["result:f:pool"]);
        assert_eq!(altered["result:nrm:modest"], original["result:nrm:modest"]);

        for event in [
            "\\appendix\n",
            "\\setcounter{section}{2}\n",
            "\\begin{conjecture}\n",
        ] {
            let mut changed = inputs.clone();
            let source = format!(
                "{event}{}",
                String::from_utf8(changed[source_path].clone()).unwrap()
            );
            changed.insert(source_path.into(), source.into_bytes());
            assert!(matches!(
                result_numbers(&changed, &slots),
                Err(DestinationError::UnsupportedOutline(message))
                    if message == format!("result counter at {source_path}:1")
            ));
        }

        let mut changed = inputs;
        replace_input(
            &mut changed,
            support,
            "\\newtheorem{insight}[theorem]{Insight}",
            "\\newtheorem{insight}[theorem]{Result}",
        );
        assert!(matches!(
            result_numbers(&changed, &slots),
            Err(DestinationError::UnsupportedOutline(_))
        ));
    }

    #[test]
    fn registered_result_reference_uses_source_order_and_configured_kind() {
        use ftoo_manifest::corpus::admit_slot;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut inputs = real_outline_inputs();
        let support = "documents/paper/macros_overlap.tex";
        inputs.insert(support.into(), std::fs::read(root.join(support)).unwrap());
        let mut slots = BTreeMap::new();
        for fixture in ["result-pool.toml", "result-modest.toml"] {
            let file = format!("units/fixtures/{fixture}");
            let draft = crate::parse_slot(&crate::UnitSource {
                file: file.clone(),
                bytes: std::fs::read(root.join(&file)).unwrap(),
            })
            .unwrap();
            let checked = admit_slot(draft, &file, |_, _, _| false).unwrap();
            slots.insert(checked.id().into(), checked);
        }
        let file = "documents/paper/parts/partB.tex";
        let mints = BTreeMap::from([(
            "maint:ident".into(),
            ftoo_manifest::MintOrigin {
                kind: ftoo_manifest::MintKind::PaperTex,
                site: ftoo_manifest::LabelSite::PaperMintFile { file: file.into() },
            },
        )]);
        let original =
            target_from_inputs_with_slots("maint:ident", &mints, &inputs, &slots).unwrap();
        assert_eq!(original.locator, "Prop. 7.6");
        assert_eq!(fragment(&original).unwrap(), "result-maint-ident");
        let mut authored = inputs.clone();
        replace_input(
            &mut authored,
            file,
            "\\begin{proposition}[\\hdr{maint:ident}]",
            "\\begin{proposition}[\\hdrtitleonly{Identity}]",
        );
        let fixture = "units/fixtures/result-pool.toml";
        let mut draft = crate::parse_slot(&crate::UnitSource {
            file: fixture.into(),
            bytes: std::fs::read(root.join(fixture)).unwrap(),
        })
        .unwrap();
        draft.id = "result:authored:title".into();
        draft.paper_mint = None;
        let [ftoo_manifest::corpus::SlotBlock::Result { header, kind, .. }] =
            draft.blocks.as_mut_slice()
        else {
            unreachable!()
        };
        *kind = ftoo_manifest::corpus::ResultKind::Proposition;
        *header = ftoo_manifest::corpus::SlotResultHeader::TitleOnly {
            title: "Identity".into(),
        };
        let checked = admit_slot(draft, fixture, |_, _, _| false).unwrap();
        let id = checked.id().to_owned();
        let mut title_slots = slots.clone();
        title_slots.insert(id.clone(), checked);
        let (numbers, references) = result_inventory(&authored, &title_slots, false).unwrap();
        assert_eq!(numbers[&id], original.locator.split_once(' ').unwrap().1);
        assert!(!references.contains_key("maint:ident"));
        let mut unbacked = inputs.clone();
        replace_input(
            &mut unbacked,
            file,
            "\\begin{proposition}[\\hdr{maint:ident}]",
            "\\begin{proposition}[\\hdrunbacked{Identity}{maint:ident}]",
        );
        assert_eq!(
            target_from_inputs_with_slots("maint:ident", &mints, &unbacked, &slots)
                .unwrap()
                .locator,
            original.locator
        );
        let mut changed = inputs.clone();
        replace_input(
            &mut changed,
            file,
            "\\begin{proposition}[\\hdr{maint:ident}]",
            "\\begin{proposition}[\\hdr{maint:other}]",
        );
        assert!(matches!(
            target_from_inputs_with_slots("maint:ident", &mints, &changed, &slots),
            Err(DestinationError::MissingHeading(_))
        ));
        let main = "documents/paper/main.tex";
        replace_input(
            &mut inputs,
            main,
            "Name-sg={Prop.}",
            "Name-sg={Proposition}",
        );
        assert!(matches!(
            target_from_inputs_with_slots("maint:ident", &mints, &inputs, &slots),
            Err(DestinationError::UnsupportedOutline(_))
        ));
    }

    #[test]
    fn registered_result_kind_names_are_checked_against_the_paper_setup() {
        let inputs = real_outline_inputs();
        let main = std::str::from_utf8(&inputs["documents/paper/main.tex"]).unwrap();
        for (kind, prefix) in [
            ("theorem", "Thm."),
            ("proposition", "Prop."),
            ("lemma", "Lem."),
            ("corollary", "Cor."),
            ("definition", "Def."),
            ("remark", "Rem."),
            ("postulate", "Post."),
        ] {
            assert_eq!(result_prefix(kind, main).unwrap(), prefix);
            let changed = main.replacen(
                &format!("type={kind},"),
                &format!("type=changed-{kind},"),
                1,
            );
            assert!(matches!(
                result_prefix(kind, &changed),
                Err(DestinationError::UnsupportedOutline(_))
            ));
        }
    }

    #[test]
    fn result_counter_uses_appendix_section_letter() {
        use ftoo_manifest::corpus::admit_slot;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut inputs = real_outline_inputs();
        let support = "documents/paper/macros_overlap.tex";
        inputs.insert(support.into(), std::fs::read(root.join(support)).unwrap());
        let file = "units/fixtures/result-pool.toml";
        let fixture = std::fs::read_to_string(root.join(file)).unwrap();
        let fixture = fixture.replace("f:pool", "recov:ext");
        let draft = crate::parse_slot(&crate::UnitSource {
            file: file.into(),
            bytes: fixture.into_bytes(),
        })
        .unwrap();
        let checked = admit_slot(draft, file, |_, _, _| false).unwrap();
        let slots = BTreeMap::from([(checked.id().to_owned(), checked)]);
        let source_path = "documents/paper/parts/appendices.tex";
        let mut source = String::from_utf8(inputs[source_path].clone()).unwrap();
        let marker = "% generated: result:recov:ext";
        if !source.contains(marker) {
            let begin = source.find("\\begin{insight}[\\hdr{recov:ext}]").unwrap();
            let end =
                begin + source[begin..].find("\\end{insight}").unwrap() + "\\end{insight}".len();
            source.replace_range(begin..end, marker);
        }
        inputs.insert(source_path.into(), source.into_bytes());
        assert_eq!(
            result_numbers(&inputs, &slots).unwrap()["result:recov:ext"],
            "A.5"
        );

        let mut changed = inputs;
        let source = String::from_utf8(changed[source_path].clone()).unwrap();
        changed.insert(
            source_path.into(),
            source
                .replacen("\\appendix", "\\appendix\n\\appendix", 1)
                .into_bytes(),
        );
        assert!(
            matches!(result_numbers(&changed, &slots), Err(DestinationError::UnsupportedOutline(site)) if site.starts_with("result counter at documents/paper/parts/appendices.tex:"))
        );
    }

    #[test]
    fn regular_headings_follow_real_master_and_counter_events() {
        let inputs = real_outline_inputs();
        for (label, file, locator, title) in [
            (
                "sec:generators",
                "documents/paper/parts/front.tex",
                "§0",
                "The object, the stance, the generators",
            ),
            (
                "subsec:ont:opposition",
                "documents/paper/parts/partA.tex",
                "§2.7",
                "Gradient opposition, and the sign that sets it",
            ),
            (
                "subsec:prof:gates",
                "documents/paper/parts/partE.tex",
                "§17.0",
                "The reachability gates",
            ),
            (
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                "§22.1",
                "The three tenses",
            ),
            (
                "app:self-limit",
                "documents/paper/parts/appendices.tex",
                "appendix G",
                "The method’s self-limit",
            ),
        ] {
            let target = real_target(label, file, &inputs).unwrap();
            assert_eq!(target.locator, locator, "{label}");
            assert_eq!(target.decoded_title, title, "{label}");
        }
    }

    fn replace_input(inputs: &mut BTreeMap<String, Vec<u8>>, path: &str, old: &str, new: &str) {
        let current = String::from_utf8(inputs[path].clone()).unwrap();
        assert!(current.contains(old), "{path}: {old}");
        inputs.insert(path.into(), current.replacen(old, new, 1).into_bytes());
    }

    #[test]
    fn economics_number_and_title_follow_the_bound_paper_sources() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut inputs = real_outline_inputs();
        for path in [
            "documents/paper/econ_membrane.tex",
            "documents/paper/data/ftoo_manifest.tex",
        ] {
            inputs.insert(path.into(), std::fs::read(root.join(path)).unwrap());
        }
        let unit = "sec:coda:flourishing-pole";
        assert_eq!(economics_number(unit, &inputs).unwrap(), "22.1");
        assert_eq!(
            economics_title("sem:membrane:capability", &inputs).unwrap(),
            "The flourishing pole"
        );
        let marker = "% generated: sec:coda:flourishing-pole";
        let mut earlier = inputs.clone();
        replace_input(
            &mut earlier,
            "documents/paper/parts/coda.tex",
            marker,
            &format!("\\begin{{econ}}[label=other]\n\\end{{econ}}\n{marker}"),
        );
        assert_eq!(economics_number(unit, &earlier).unwrap(), "22.2");
        let mut unsupported = inputs.clone();
        replace_input(
            &mut unsupported,
            "documents/paper/parts/coda.tex",
            marker,
            &format!("\\setcounter{{economics}}{{0}}\n{marker}"),
        );
        assert!(matches!(
            economics_number(unit, &unsupported),
            Err(DestinationError::UnsupportedOutline(site)) if site.contains("coda.tex")
        ));
        let mut changed_title = inputs;
        replace_input(
            &mut changed_title,
            "documents/paper/data/ftoo_manifest.tex",
            "\\g_ftoo_id_to_heading_prop { sem:membrane:capability } { The~flourishing~pole }",
            "\\g_ftoo_id_to_heading_prop { sem:membrane:capability } { Another~flourishing~pole }",
        );
        assert_eq!(
            economics_title("sem:membrane:capability", &changed_title).unwrap(),
            "Another flourishing pole"
        );
    }

    #[test]
    fn statement_sections_restart_and_explainer_continues() {
        use ftoo_manifest::corpus::{ResultChild, SlotBlock, SlotDraft, SlotRun, admit_slot};
        let mut inputs = real_outline_inputs();
        let mut slots = BTreeMap::new();
        for (index, (file, order)) in [
            ("documents/paper/parts/partC.tex", 1),
            ("documents/paper/parts/partF.tex", 0),
            ("documents/paper/parts/partG.tex", 1),
            (BOX_COMPANION, 1),
            (BOX_COMPANION, 0),
        ]
        .into_iter()
        .enumerate()
        {
            let bytes = inputs.entry(file.into()).or_insert_with(|| {
                std::fs::read(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../..")
                        .join(file),
                )
                .unwrap()
            });
            let id = format!("block:counter:test{index}");
            let source = std::str::from_utf8(bytes).unwrap();
            let (start, _) = source
                .match_indices("\\begin{statement}")
                .nth(order)
                .unwrap();
            let closing = "\\end{statement}";
            let end = start + source[start..].find(closing).unwrap() + closing.len();
            let draft = SlotDraft {
                schema: 1,
                id: id.clone(),
                document: if file == BOX_COMPANION {
                    "explainer-pilot"
                } else {
                    "paper-pilot"
                }
                .into(),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint: None,
                handle_mints: Vec::new(),
                equation_mints: Vec::new(),
                blocks: vec![SlotBlock::Statement {
                    label: String::new(),
                    title: vec![SlotRun::Text("Heading".into())],
                    grade: None,
                    children: vec![ResultChild::Paragraph(vec![SlotRun::Text("Body.".into())])],
                }],
            };
            let checked = admit_slot(draft, "boxes.toml", |_, _, _| false).unwrap();
            bytes.splice(start..end, format!("% generated: {id}\n").bytes());
            slots.insert(id, checked);
        }
        let numbers = result_numbers(&inputs, &slots).unwrap();
        assert_eq!(
            numbers["block:counter:test0"].split_once('.').unwrap().1,
            "1"
        );
        assert_eq!(
            numbers["block:counter:test1"].split_once('.').unwrap().1,
            "1"
        );
        assert_eq!(
            numbers["block:counter:test2"].split_once('.').unwrap().1,
            "2"
        );
        assert_eq!(numbers["block:counter:test3"], "2");
        assert_eq!(numbers["block:counter:test4"], "1");
        let file = "documents/paper/parts/partF.tex";
        inputs.get_mut(file).unwrap().extend_from_slice(b"\n\\begin{epist}[label=epist:x, title={Other}, ref=op:recess]\nEvidence.\n\\end{epist}\n");
        assert!(result_numbers(&inputs, &slots).is_err());
    }

    #[test]
    fn corpus_economics_marker_counts_once_and_refuses_a_second_use() {
        use ftoo_manifest::corpus::admit_slot;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let file = "units/corpus/econ-pow.toml";
        let draft = crate::parse_slot(&crate::UnitSource {
            file: file.into(),
            bytes: std::fs::read(root.join(file)).unwrap(),
        })
        .unwrap();
        let checked = admit_slot(draft, file, |_, _, _| true).unwrap();
        let marker = format!("% generated: {}", checked.id());
        let slots = BTreeMap::from([(checked.id().to_owned(), checked)]);
        let mut inputs = real_outline_inputs();
        inputs.insert(
            "documents/paper/econ_membrane.tex".into(),
            std::fs::read(root.join("documents/paper/econ_membrane.tex")).unwrap(),
        );
        let number = economics_number_with_slots("sec:econ:pow", &inputs, &slots).unwrap();
        assert_eq!(number, "13.1");
        let mut duplicate = inputs;
        replace_input(
            &mut duplicate,
            "documents/paper/parts/partD.tex",
            &marker,
            &format!("{marker}\n{marker}"),
        );
        assert!(matches!(
            economics_number_with_slots("sec:econ:pow", &duplicate, &slots),
            Err(DestinationError::UnsupportedOutline(site)) if site.contains("partD.tex:")
        ));
    }

    #[test]
    fn heading_counter_events_and_master_order_are_source_decided() {
        let base = real_outline_inputs();
        let coda = |inputs: &BTreeMap<_, _>| {
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                inputs,
            )
            .unwrap()
            .locator
        };
        let base_coda = coda(&base);
        assert_eq!(base_coda, "§22.1");
        let (base_section, base_subsection) = base_coda
            .strip_prefix('§')
            .unwrap()
            .split_once('.')
            .unwrap();
        let base_section: i32 = base_section.parse().unwrap();
        let mut earlier = base.clone();
        replace_input(
            &mut earlier,
            "documents/paper/parts/partA.tex",
            "\\section{The epistemic basin}",
            "\\section{Inserted}\n\\section{The epistemic basin}",
        );
        assert_eq!(
            coda(&earlier),
            format!("§{}.{}", base_section + 1, base_subsection)
        );
        let mut reordered = base.clone();
        replace_input(
            &mut reordered,
            "documents/paper/main.tex",
            "\\subfile{parts/partA}\n\\subfile{parts/partB}",
            "\\subfile{parts/partB}\n\\subfile{parts/partA}",
        );
        assert_eq!(
            real_target(
                "subsec:ont:opposition",
                "documents/paper/parts/partA.tex",
                &reordered
            )
            .unwrap()
            .locator,
            "§7.7"
        );
        let mut reset = base.clone();
        replace_input(
            &mut reset,
            "documents/paper/parts/partE.tex",
            "\\setcounter{subsection}{-1}%",
            "",
        );
        let base_gates = real_target(
            "subsec:prof:gates",
            "documents/paper/parts/partE.tex",
            &base,
        )
        .unwrap()
        .locator;
        let (gates_section, gates_subsection) = base_gates
            .strip_prefix('§')
            .unwrap()
            .split_once('.')
            .unwrap();
        let gates_subsection: i32 = gates_subsection.parse().unwrap();
        assert_eq!(
            real_target(
                "subsec:prof:gates",
                "documents/paper/parts/partE.tex",
                &reset
            )
            .unwrap()
            .locator,
            format!("§{gates_section}.{}", gates_subsection + 1)
        );
    }

    #[test]
    fn master_preamble_refuses_outline_changes_but_ignores_title_format() {
        let base = real_outline_inputs();
        let mut preamble = base.clone();
        replace_input(
            &mut preamble,
            "documents/paper/main.tex",
            "\\begin{document}",
            "\\titleformat{\\subsection}[runin]\n\\titlespacing*{\\subsection}{0pt}\n\\begin{document}",
        );
        assert_eq!(
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                &preamble
            )
            .unwrap()
            .locator,
            "§22.1"
        );
        replace_input(
            &mut preamble,
            "documents/paper/main.tex",
            "\\begin{document}",
            "\\input{unlisted-outline}\n\\begin{document}",
        );
        assert!(matches!(
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                &preamble
            ),
            Err(DestinationError::UnsupportedOutline(site)) if site.contains("main.tex:")
        ));
        let mut depth = base.clone();
        replace_input(
            &mut depth,
            "documents/paper/main.tex",
            "\\begin{document}",
            "\\setcounter{secnumdepth}{1}\n\\begin{document}",
        );
        assert!(matches!(
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                &depth
            ),
            Err(DestinationError::UnsupportedOutline(site)) if site.contains("main.tex:")
        ));
    }

    #[test]
    fn exact_counter_admissions_and_master_appendix_boundary_refuse_changes() {
        let base = real_outline_inputs();
        let target = |inputs: &BTreeMap<_, _>| {
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                inputs,
            )
        };
        let mut penalty = base.clone();
        replace_input(
            &mut penalty,
            "documents/paper/main.tex",
            "\\setcounter{biburllcpenalty}{7000}",
            "\\setcounter{biburllcpenalty}{7001}",
        );
        assert!(
            matches!(target(&penalty), Err(DestinationError::UnsupportedOutline(site)) if site.contains("main.tex:61"))
        );
        let mut body_penalty = base.clone();
        replace_input(
            &mut body_penalty,
            "documents/paper/main.tex",
            "\\begin{document}",
            "\\begin{document}\n\\setcounter{biburllcpenalty}{7000}",
        );
        assert!(
            matches!(target(&body_penalty), Err(DestinationError::UnsupportedOutline(site)) if site.contains("main.tex:132"))
        );
        let mut preamble_appendix = base.clone();
        replace_input(
            &mut preamble_appendix,
            "documents/paper/main.tex",
            "\\begin{document}",
            "\\appendix\n\\begin{document}",
        );
        assert!(
            matches!(target(&preamble_appendix), Err(DestinationError::UnsupportedOutline(site)) if site.contains("main.tex:131"))
        );
        let mut misplaced_reset = base.clone();
        replace_input(
            &mut misplaced_reset,
            "documents/paper/parts/coda.tex",
            "\\subsection{The three tenses}",
            "\\setcounter{subsection}{-1}\n\\subsection{The three tenses}",
        );
        assert!(
            matches!(target(&misplaced_reset), Err(DestinationError::UnsupportedOutline(site)) if site.contains("coda.tex:8"))
        );
    }

    #[test]
    fn heading_resolution_refuses_unsupported_or_unowned_events() {
        let base = real_outline_inputs();
        let target = |inputs: &BTreeMap<_, _>| {
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                inputs,
            )
        };
        let mut missing = base.clone();
        missing.remove("documents/paper/parts/coda.tex");
        assert_eq!(
            target(&missing),
            Err(DestinationError::MissingSource(
                "documents/paper/parts/coda.tex".into()
            ))
        );
        let mut undeclared = base.clone();
        replace_input(
            &mut undeclared,
            "documents/paper/main.tex",
            "\\subfile{parts/coda}",
            "\\subfile{parts/undeclared}",
        );
        assert!(
            matches!(target(&undeclared), Err(DestinationError::UnsupportedOutline(site)) if site.contains("main.tex:"))
        );
        let mut duplicate = base.clone();
        replace_input(
            &mut duplicate,
            "documents/paper/parts/coda.tex",
            "\\label{subsec:coda:tenses}",
            "\\label{subsec:coda:tenses}\n\\label{subsec:coda:tenses}",
        );
        assert!(
            matches!(target(&duplicate), Err(DestinationError::DuplicateTarget(site)) if site.contains("subsec:coda:tenses at documents/paper/parts/coda.tex:10"))
        );
        assert!(matches!(
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/partB.tex",
                &base
            ),
            Err(DestinationError::UnsupportedOutline(site)) if site.contains("declared in documents/paper/parts/partB.tex")
        ));
        let mut mention = base.clone();
        replace_input(
            &mut mention,
            "documents/paper/parts/coda.tex",
            "\\label{subsec:coda:tenses}",
            "\\zcref{subsec:coda:tenses}",
        );
        assert_eq!(
            target(&mention),
            Err(DestinationError::MissingHeading(
                "subsec:coda:tenses".into()
            ))
        );
        let mut intervening = base.clone();
        replace_input(
            &mut intervening,
            "documents/paper/parts/coda.tex",
            "\\label{subsec:coda:tenses}",
            "Intervening prose.\n\\label{subsec:coda:tenses}",
        );
        assert!(
            matches!(target(&intervening), Err(DestinationError::MissingHeading(site)) if site.contains("coda.tex:10"))
        );
    }

    #[test]
    fn heading_scan_refuses_unadmitted_events_and_bounds_the_part_body() {
        let base = real_outline_inputs();
        let target = |inputs: &BTreeMap<_, _>| {
            real_target(
                "subsec:coda:tenses",
                "documents/paper/parts/coda.tex",
                inputs,
            )
        };
        for replacement in [
            "\\stepcounter{section}\n\\subsection{The three tenses}",
            "\\setcounter{secnumdepth}{1}\n\\subsection{The three tenses}",
            "\\addtocounter{secnumdepth}{-1}\n\\subsection{The three tenses}",
            "\\setcounter {secnumdepth}{1}\n\\subsection{The three tenses}",
            "\\counterwithin{subsection}{section}\n\\subsection{The three tenses}",
            "\\counterwithout{subsection}{section}\n\\subsection{The three tenses}",
            "\\@addtoreset{subsection}{section}\n\\subsection{The three tenses}",
            "\\@removefromreset{subsection}{section}\n\\subsection{The three tenses}",
            "\\numberwithin{subsection}{section}\n\\subsection{The three tenses}",
            "\\renewcommand{\\thesection}{Roman}\n\\subsection{The three tenses}",
            "\\renewcommand{\\thesubsection}{Roman}\n\\subsection{The three tenses}",
            "\\iffalse\n\\subsection{The three tenses}",
            "\\begin{comment}\n\\subsection{The three tenses}",
            "\\subsection*{The three tenses}",
            "\\subsection[Short]{The three tenses}",
            "\\subsection{The $\\beta$ tenses}",
        ] {
            let mut changed = base.clone();
            replace_input(
                &mut changed,
                "documents/paper/parts/coda.tex",
                "\\subsection{The three tenses}",
                replacement,
            );
            assert!(
                matches!(target(&changed), Err(DestinationError::UnsupportedOutline(site)) if site.contains("coda.tex:8")),
                "{replacement}"
            );
        }
        let mut prefixed = base.clone();
        replace_input(
            &mut prefixed,
            "documents/paper/parts/partA.tex",
            "\\PaperNeedLines{5}\\subsection{The two rewards}",
            "\\Unknown{5}\\subsection{The two rewards}",
        );
        let source = prefixed.get("documents/paper/parts/partA.tex").unwrap();
        let changed = b"\\Unknown{5}\\subsection{The two rewards}";
        let offset = source
            .windows(changed.len())
            .position(|part| part == changed)
            .unwrap();
        let line = source[..offset].split(|byte| *byte == b'\n').count();
        assert!(
            matches!(target(&prefixed), Err(DestinationError::UnsupportedOutline(site)) if site.contains(&format!("partA.tex:{line}")))
        );
        let mut master_appendix = base.clone();
        replace_input(
            &mut master_appendix,
            "documents/paper/main.tex",
            "\\subfile{parts/coda}",
            "\\appendix\n\\subfile{parts/coda}",
        );
        assert!(
            matches!(target(&master_appendix), Err(DestinationError::UnsupportedOutline(site)) if site.contains("main.tex:"))
        );
        let mut before_body = base.clone();
        replace_input(
            &mut before_body,
            "documents/paper/parts/coda.tex",
            "\\begin{document}",
            "\\section{Ignored in the part preamble}\n\\begin{document}",
        );
        assert_eq!(
            target(&before_body).unwrap().locator,
            target(&base).unwrap().locator
        );
        let mut no_end = base.clone();
        replace_input(
            &mut no_end,
            "documents/paper/parts/coda.tex",
            "\\end{document}",
            "",
        );
        assert!(
            matches!(target(&no_end), Err(DestinationError::UnsupportedOutline(site)) if site.contains("coda.tex:"))
        );
    }

    fn target(label: &str, title: &str) -> Target {
        Target {
            document: Reading::Paper,
            label: label.into(),
            decoded_title: title.into(),
            address: Address::Heading {
                override_fragment: None,
            },
            available: false,
            locator: "appendix A".into(),
        }
    }

    fn reference(document: Reading, position: usize, target: &str) -> Reference {
        Reference {
            document,
            position,
            target: target.into(),
        }
    }

    #[test]
    fn first_reference_order_filters_into_owner_index() {
        let targets = [target("app:first", "First"), target("app:second", "Second")];
        let references = [
            reference(Reading::Explainer, 1, "app:first"),
            reference(Reading::Paper, 3, "app:second"),
            reference(Reading::Paper, 8, "app:first"),
        ];
        let entries = resolve(&targets, &references, &[], "en").unwrap();
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.title.as_str())
                .collect::<Vec<_>>(),
            ["Second", "First"]
        );
        assert!(entries.iter().all(|entry| entry.document == Reading::Paper));
        assert_eq!(entries[0].message, "Not yet available in this rendering.");
    }

    #[test]
    fn heading_override_retains_the_checked_address() {
        let mut target = target("app:self-limit", "The method’s self-limit");
        assert_eq!(fragment(&target), Ok("the-methods-self-limit".into()));
        target.address = Address::Heading {
            override_fragment: Some("method-self-limit".into()),
        };
        assert_eq!(fragment(&target), Ok("method-self-limit".into()));
    }

    #[test]
    fn one_entry_or_one_gap_refuses_release() {
        let entries = resolve(
            &[target("app:first", "First")],
            &[reference(Reading::Paper, 0, "app:first")],
            &[],
            "en",
        )
        .unwrap();
        assert_eq!(
            release(&entries, false),
            Err(DestinationError::ReleaseUnavailable {
                entries: 1,
                gaps: false
            })
        );
        assert_eq!(
            release(&[], true),
            Err(DestinationError::ReleaseUnavailable {
                entries: 0,
                gaps: true
            })
        );
        assert_eq!(release(&[], false), Ok(()));
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn duplicate_fragment_and_reader_label_refuse() {
        let targets = [target("app:first", "First"), target("app:second", "First")];
        let refs = [
            reference(Reading::Paper, 0, "app:first"),
            reference(Reading::Paper, 1, "app:second"),
        ];
        assert_eq!(
            resolve(&targets, &refs, &[], "en"),
            Err(DestinationError::DuplicateFragment {
                document: Reading::Paper,
                fragment: "first".into()
            })
        );
        assert_eq!(
            resolve(
                &targets[..1],
                &refs[..1],
                &[(Reading::Paper, "first".into())],
                "en"
            ),
            Err(DestinationError::DuplicateFragment {
                document: Reading::Paper,
                fragment: "first".into()
            })
        );
        let leaking = target("app:first", "The label app:first");
        assert_eq!(
            resolve(&[leaking], &refs[..1], &[], "en"),
            Err(DestinationError::ReaderLabel("app:first".into()))
        );
        let unrelated = target("app:first", "The label def:fixture:one");
        assert_eq!(
            resolve(&[unrelated], &refs[..1], &[], "en"),
            Err(DestinationError::ReaderLabel("def:fixture:one".into()))
        );
    }

    #[test]
    fn available_target_moves_out_of_index() {
        let mut available = target("app:first", "First");
        available.available = true;
        let reference = reference(Reading::Paper, 0, "app:first");
        assert_eq!(
            resolve(
                std::slice::from_ref(&available),
                std::slice::from_ref(&reference),
                &[],
                "en",
            ),
            Err(DestinationError::MissingBody {
                document: Reading::Paper,
                fragment: "first".into()
            })
        );
        assert_eq!(
            resolve(
                &[available],
                &[reference],
                &[(Reading::Paper, "first".into())],
                "en"
            ),
            Ok(Vec::new())
        );
    }

    #[test]
    fn appendix_number_tracks_source_order_and_refuses_an_unsupported_edit() {
        let source = "\\begin{document}\n\\appendix\n\\section{First}\n\\label{app:first}\n\\section{The method's self-limit}\n\\label{app:self-limit}\n\\end{document}\n";
        let target = appendix_target(source, "app:self-limit", Reading::Paper).unwrap();
        assert_eq!(target.locator, "appendix B");
        assert_eq!(target.decoded_title, "The method’s self-limit");
        assert_eq!(fragment(&target), Ok("method-self-limit".into()));
        let changed = source.replace(
            "\\section{The method's self-limit}",
            "\\section{Added}\n\\label{app:added}\n\\section{The method's self-limit}",
        );
        assert_eq!(
            appendix_target(&changed, "app:self-limit", Reading::Paper)
                .unwrap()
                .locator,
            "appendix C"
        );
        assert_eq!(
            appendix_target(
                &source.replace("\\label{app:self-limit}", ""),
                "app:self-limit",
                Reading::Paper
            ),
            Err(DestinationError::MissingHeading("app:self-limit".into()))
        );
        let unsupported = source.replace(
            "\\section{First}",
            "\\setcounter{section}{3}\n\\section{First}",
        );
        assert_eq!(
            appendix_target(&unsupported, "app:self-limit", Reading::Paper),
            Err(DestinationError::UnsupportedOutline(
                "app:self-limit".into()
            ))
        );
    }

    #[test]
    fn source_outline_locates_the_first_index_target() {
        let inputs = real_outline_inputs();
        let source = std::str::from_utf8(&inputs["documents/paper/parts/appendices.tex"]).unwrap();
        let target = appendix_target(source, "app:self-limit", Reading::Paper).unwrap();
        assert!(target.locator.starts_with("appendix "));
        assert_eq!(target.decoded_title, "The method’s self-limit");
    }

    #[test]
    fn unsupported_section_forms_and_titles_refuse_before_numbering() {
        let ordinary = "\\begin{document}\n\\appendix\n\\section{First}\n\\label{app:first}\n\\end{document}\n";
        for changed in [
            ordinary.replace("\\section{First}", "\\section[Short]{First}"),
            ordinary.replace("\\section{First}", "\\section {First}"),
            ordinary.replace("\\section{First}", "\\section*{First}"),
            ordinary.replace(
                "\\section{First}",
                "\\stepcounter{section}\n\\section{First}",
            ),
            ordinary.replace(
                "\\section{First}",
                "\\refstepcounter{section}\n\\section{First}",
            ),
            ordinary.replace(
                "\\section{First}",
                "\\setcounter{secnumdepth}{1}\n\\section{First}",
            ),
            ordinary.replace(
                "\\section{First}",
                "\\addtocounter{secnumdepth}{-1}\n\\section{First}",
            ),
            ordinary.replace("\\section{First}", "\\input{extra}\n\\section{First}"),
            ordinary.replace("\\section{First}", "\\include{extra}\n\\section{First}"),
            ordinary.replace("\\section{First}", "\\subfile{extra}\n\\section{First}"),
            ordinary.replace("\\section{First}", "\\section{First--part}"),
            ordinary.replace("\\section{First}", "\\section{First~part}"),
            ordinary.replace("\\section{First}", "\\section{First`part}"),
            ordinary.replace("\\section{First}", "\\section{First''part}"),
            ordinary.replace("\\section{First}", "\\section{First\"part}"),
            ordinary.replace("\\section{First}", "\\section{First$part}"),
            ordinary.replace("\\section{First}", "\\section{First<part}"),
            ordinary.replace("\\section{First}", "\\section{First>part}"),
            ordinary.replace("\\section{First}", "\\section{First|part}"),
        ] {
            assert_eq!(
                appendix_target(&changed, "app:first", Reading::Paper),
                Err(DestinationError::UnsupportedOutline("app:first".into())),
                "{changed}"
            );
        }
    }

    #[test]
    fn missing_declared_target_refuses_before_emission() {
        assert_eq!(
            target_from_inputs("app:absent", &BTreeMap::new(), &BTreeMap::new()),
            Err(DestinationError::UnknownTarget("app:absent".into()))
        );
    }
}

use super::plan::DisplayBody;
use ftoo_manifest::{DisplayLayout, DocumentTarget, PictureCommand};

pub(super) enum Part {
    Structure(String),
    Region(usize),
}
pub(super) fn parts(body: &DisplayBody, target: DocumentTarget) -> Vec<Part> {
    let mut parts = Vec::new();
    match &body.layout {
        DisplayLayout::Table {
            columns,
            rows,
            rules,
        } => {
            if target == DocumentTarget::Latex {
                parts.push(Part::Structure(format!(
                    "\\begin{{center}}\n\\begin{{tabular}}{{{}}}\n",
                    columns.concat()
                )));
            }
            for (row, cells) in rows.iter().enumerate() {
                if target == DocumentTarget::Markdown {
                    parts.push(Part::Structure("| ".into()));
                } else if rules.contains(&row) {
                    parts.push(Part::Structure("\\hline\n".into()));
                }
                for (column, region) in cells.iter().enumerate() {
                    if column > 0 {
                        parts.push(Part::Structure(if target == DocumentTarget::Markdown {
                            " | ".into()
                        } else {
                            " & ".into()
                        }));
                    }
                    parts.push(Part::Region(*region));
                }
                parts.push(Part::Structure(if target == DocumentTarget::Markdown {
                    " |\n".into()
                } else {
                    " \\\\\n".into()
                }));
                if target == DocumentTarget::Markdown && row == 0 {
                    parts.push(Part::Structure(format!("| {} |\n", columns.join(" | "))));
                }
            }
            if target == DocumentTarget::Latex {
                parts.push(Part::Structure("\\end{tabular}\n\\end{center}\n".into()));
            }
        }
        DisplayLayout::Quote { rows } => {
            for region in rows {
                if let Some(region) = region {
                    parts.push(Part::Structure("> ".into()));
                    parts.push(Part::Region(*region));
                } else {
                    parts.push(Part::Structure(">".into()));
                }
                parts.push(Part::Structure("\n".into()));
            }
        }
        DisplayLayout::Picture {
            width,
            height,
            commands,
        } => {
            parts.push(Part::Structure(format!("\\begingroup\\setlength{{\\unitlength}}{{1pt}}\n\\begin{{picture}}({width},{height})\n")));
            for command in commands {
                match command {
                    PictureCommand::Label { x, y, region } => {
                        parts.push(Part::Structure(format!("\\put({x},{y}){{")));
                        parts.push(Part::Region(*region));
                        parts.push(Part::Structure("}\n".into()));
                    }
                    PictureCommand::Line {
                        x,
                        y,
                        dx,
                        dy,
                        length,
                        vector,
                    } => {
                        let command = if *vector { "vector" } else { "line" };
                        parts.push(Part::Structure(format!(
                            "\\put({x},{y}){{\\{command}({dx},{dy}){{{length}}}}}\n"
                        )));
                    }
                }
            }
            parts.push(Part::Structure("\\end{picture}\n\\endgroup\n".into()));
        }
    }
    parts
}
pub(super) fn render(body: &DisplayBody, target: DocumentTarget) -> String {
    let mut output = String::new();
    for part in parts(body, target) {
        match part {
            Part::Structure(value) => output.push_str(&value),
            Part::Region(index) => match target {
                DocumentTarget::Markdown => {
                    super::markdown::inline(&mut output, &body.regions[index].runs);
                }
                DocumentTarget::Latex => {
                    super::latex::prose_inline(&mut output, &body.regions[index].runs);
                }
            },
        }
    }
    output
}

/// The public caption and geometry are shared by all three writers.
#[derive(Clone, Debug)]
pub(super) struct Grid {
    pub key: String,
    pub caption: String,
    pub cells: ftoo_manifest::StructuredTable<Content>,
    pub columns: String,
}

#[derive(Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code))] // Fixed register cells are constructed by the observation reader.
pub(super) enum Content {
    Text(String),
    Strong(String),
    Link(String, String),
    Group(String),
}

impl From<String> for Content {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl Content {
    fn observed(&self) -> bool {
        let text = self.value();
        if text.contains("--")
            || text.trim() != text
            || text.chars().any(char::is_control)
            || text.contains(['|', '<', '>', '&', '$', '\\'])
        {
            return false;
        }
        match self {
            Self::Text(_) => true,
            Self::Link(_, target) => {
                !text.is_empty()
                    && target.strip_prefix('#').map_or_else(
                        || {
                            target
                                .strip_prefix("../../../generated/paper/paper.pdf#page=")
                                .is_some_and(|page| {
                                    !page.starts_with('0')
                                        && page.bytes().all(|b| b.is_ascii_digit())
                                        && page.parse::<usize>().is_ok()
                                })
                        },
                        |id| {
                            !id.is_empty()
                                && id.bytes().all(|b| {
                                    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'
                                })
                        },
                    )
            }
            Self::Group(_) | Self::Strong(_) => !text.is_empty(),
        }
    }

    pub(super) fn value(&self) -> &str {
        match self {
            Self::Text(text) | Self::Strong(text) | Self::Group(text) | Self::Link(text, _) => text,
        }
    }
}

impl Grid {
    pub(super) fn from_slot(columns: &str, header: &[String], rows: &[Vec<String>]) -> Self {
        let body = rows
            .iter()
            .map(|row| match row.as_slice() {
                [label] if columns.len() == 2 => vec![Content::Group(label.clone())],
                _ => row.iter().cloned().map(Content::Text).collect(),
            })
            .collect();
        let head = header.iter().cloned().map(Content::Text).collect();
        Self::new("", "", columns, head, body).expect("checked slot geometry")
    }

    #[cfg(test)]
    pub(super) fn body(columns: &str, rows: &[Vec<String>]) -> Self {
        Self::from_slot(columns, &[], rows)
    }

    pub(super) fn new(
        key: &str,
        caption: &str,
        columns: &str,
        header: Vec<Content>,
        rows: Vec<Vec<Content>>,
    ) -> Option<Self> {
        use ftoo_manifest::{StructuredTable, TableCell, TableColumn, TableRows};
        if caption
            .strip_prefix("Table ")
            .is_some_and(|tail| tail.starts_with(|c: char| c.is_ascii_digit()))
            || caption.contains("--")
            || caption.chars().any(char::is_control)
            || !columns.bytes().all(|c| matches!(c, b'l' | b'c' | b'r'))
            || key.is_empty() != caption.is_empty()
            || !key
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || caption.contains(['|', '\n', '<', '>', '&'])
        {
            return None;
        }
        let width = columns.len();
        let checked = columns
            .chars()
            .map(|c| TableColumn::parse(&c.to_string()))
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let row = |cells: Vec<Content>| {
            let single = cells.len() == 1;
            cells
                .into_iter()
                .enumerate()
                .map(|(column, content)| {
                    let span = matches!(content, Content::Group(_));
                    if (span && (!single || width < 2)) || !content.observed() {
                        return None;
                    }
                    Some(TableCell {
                        alignment: None,
                        column,
                        column_span: if span { width } else { 1 },
                        row_span: 1,
                        content,
                    })
                })
                .collect::<Option<Vec<_>>>()
        };
        let groups = TableRows {
            header: if header.is_empty() {
                vec![]
            } else {
                vec![row(header)?]
            },
            body: rows.into_iter().map(row).collect::<Option<_>>()?,
            footer: Vec::new(),
        };
        Some(Self {
            key: key.into(),
            caption: caption.into(),
            columns: columns.into(),
            cells: StructuredTable::new(checked, groups).ok()?,
        })
    }

    /// HTML preserves both row groups and headerless bodies.
    pub(super) fn screen_admitted(&self) -> bool {
        let groups = self.cells.rows();
        !self.caption.contains(['|', '\\', '$', '<', '>', '&'])
            && ftoo_manifest::reader_label_literals(&self.caption).is_empty()
            && self
                .ordered()
                .flatten()
                .all(|cell| ftoo_manifest::reader_label_literals(cell.content.value()).is_empty())
            && (groups.header.is_empty()
                || matches!(groups.header.as_slice(), [cells] if cells.iter().all(|cell| {
                    cell.column_span == 1 && cell.row_span == 1
                        && matches!(&cell.content, Content::Text(value) if cell.column == 0 || !value.is_empty())
                        && cell.content.observed()
                })))
            && groups.footer.is_empty()
            && groups.body.iter().all(|row| {
                row.iter().all(|cell| {
                    cell.row_span == 1
                        && cell.content.observed()
                        && match cell.content {
                            Content::Group(_) => {
                                row.len() == 1
                                    && cell.column_span == self.columns.len()
                                    && cell.column_span > 1
                            }
                            _ => cell.column_span == 1,
                        }
                })
            })
    }

    // A padded pipe row loses the group association even when it looks aligned.
    pub(super) fn forge_admitted(&self) -> bool {
        self.screen_admitted()
            && !self.cells.rows().header.is_empty()
            && self.ordered().flatten().all(|cell| cell.column_span == 1)
    }

    pub(super) fn ordered(&self) -> impl Iterator<Item = &Vec<ftoo_manifest::TableCell<Content>>> {
        self.cells
            .rows()
            .header
            .iter()
            .chain(&self.cells.rows().body)
    }
}

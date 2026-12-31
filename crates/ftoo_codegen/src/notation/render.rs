use super::{MAX_NOTATION_OUTPUT_BYTES, Result, admission, rendered_site};
use ftoo_manifest::{
    Callee, CheckedNotation, DefinitionId, DefinitionKind, DelimiterSize, ExprDraft, FractionStyle,
    MathPrintEvent, MathPrintKind, NotationFault, NotationOrigin, NotationPathPart,
    NotationResource, NotationSite, NotationStage, PendingReason, PrimitiveOperation, RenderOwner,
    RenderTarget, RuleId,
};
use std::{collections::BTreeSet, rc::Rc};

#[derive(Debug)]
pub(super) struct Candidate {
    pub source: String,
    pub origins: Vec<NotationOrigin>,
    pub printer_group: Vec<Vec<usize>>,
    pub printer_subtract: Vec<Vec<usize>>,
}
impl Candidate {
    pub fn site(&self, owner: RenderOwner, case: &str) -> NotationSite {
        rendered_site(owner, case, &self.source, self.origins.clone())
    }
}
#[derive(Clone, Debug)]
pub(super) struct Declaration {
    pub id: DefinitionId,
    pub command: String,
    pub arity: u8,
    pub source: String,
    pub range: std::ops::Range<usize>,
    pub inherited: bool,
}
#[derive(Clone)]
struct Frame<'a> {
    expr: &'a ExprDraft,
    environment: Rc<Vec<Self>>,
    definition: Option<DefinitionId>,
    path: Vec<NotationPathPart>,
    origins: Vec<NotationOrigin>,
    position: Option<Vec<usize>>,
}
impl<'a> Frame<'a> {
    fn child(&self, expr: &'a ExprDraft, index: usize) -> Self {
        let mut path = self.path.clone();
        path.extend([
            NotationPathPart::Field("arguments".into()),
            NotationPathPart::Argument(index),
        ]);
        let position = self.position.as_ref().map(|parent| {
            let mut child = parent.clone();
            child.push(index);
            child
        });
        Self {
            expr,
            environment: self.environment.clone(),
            definition: self.definition.clone(),
            path,
            origins: self.origins.clone(),
            position,
        }
    }
    fn origin(&self) -> NotationOrigin {
        NotationOrigin {
            definition: self.definition.clone(),
            path: self.path.clone(),
        }
    }
}
enum Action<'a> {
    Text(String, Vec<NotationOrigin>),
    Visit(Frame<'a>),
}
#[derive(Clone, Copy)]
enum Part {
    Fixed(&'static str),
    Argument(usize),
    NegatedArgument(usize),
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum SpellingMode {
    Inline,
    Display,
}
#[derive(Clone, Copy, Eq, PartialEq)]
enum InvocationContext {
    Native,
    Temporary,
}
impl InvocationContext {
    fn for_catalogue<Use>(notation: &CheckedNotation<'_, '_, Use>) -> Self {
        if notation.diagnostic_only() {
            Self::Temporary
        } else {
            Self::Native
        }
    }
}
#[allow(clippy::too_many_lines)] // One closed operation table keeps both target spellings together.
fn parts(operation: PrimitiveOperation, target: RenderTarget, spelling: SpellingMode) -> Vec<Part> {
    use Part::{Argument as A, Fixed as F};
    use PrimitiveOperation::{
        Add, Alpha, Beta, Calligraphic, CapitalOmega, CapitalXi, CenteredDotMark, Chi, Dimension,
        Dot, Equal, Eta, Exists, ForAll, Fraction, Gamma, Juxtapose, Lambda, LessEqual, MinusMark,
        Mu, Multiply, Nabla, Negate, Nu, NumberSign, Omega, Parentheses, PerpendicularMark, Phi,
        PlusMark, Sigma, Slash, Subscript, Subtract, Superscript, Tau, Theta, TightJoin, Times,
        Underbrace, UprightK, UprightLowerA, UprightNet, UprightS, UprightVir, VariantEpsilon,
        VariantRho, Zeta,
    };
    match operation {
        PrimitiveOperation::PrimeMark => vec![F(r"\prime{}")],
        PrimitiveOperation::AsteriskMark => vec![F(r"\ast{}")],
        PrimitiveOperation::ParallelMark => vec![F(r"\parallel{}")],
        PrimitiveOperation::EmptyIndex => vec![F(r"\mathord{}")],
        PrimitiveOperation::Condition => vec![A(0), F(":"), A(1)],
        PrimitiveOperation::Restriction => vec![F("{"), A(0), F(r"}\big|_{"), A(1), F("}")],

        PrimitiveOperation::UprightActual => vec![F("\\mathrm{actual}")],
        PrimitiveOperation::UprightAnch => vec![F("\\mathrm{anch}")],
        PrimitiveOperation::UprightAuth => vec![F("\\mathrm{auth}")],
        PrimitiveOperation::UprightAuthor => vec![F("\\mathrm{author}")],
        PrimitiveOperation::UprightBio => vec![F("\\mathrm{bio}")],
        PrimitiveOperation::UprightBld => vec![F("\\mathrm{bld}")],
        PrimitiveOperation::UprightCap => vec![F("\\mathrm{cap}")],
        PrimitiveOperation::UprightCertificate => vec![F("\\mathrm{certificate}")],
        PrimitiveOperation::UprightCol => vec![F("\\mathrm{col}")],
        PrimitiveOperation::UprightCrit => vec![F("\\mathrm{crit}")],
        PrimitiveOperation::UprightDeep => vec![F("\\mathrm{deep}")],
        PrimitiveOperation::UprightDef => vec![F("\\mathrm{def}")],
        PrimitiveOperation::UprightDir => vec![F("\\mathrm{dir}")],
        PrimitiveOperation::UprightEff => vec![F("\\mathrm{eff}")],
        PrimitiveOperation::UprightEnemy => vec![F("\\mathrm{enemy}")],
        PrimitiveOperation::UprightEnl => vec![F("\\mathrm{enl}")],
        PrimitiveOperation::UprightEv => vec![F("\\mathrm{ev}")],
        PrimitiveOperation::UprightExp => vec![F("\\mathrm{exp}")],
        PrimitiveOperation::UprightFab => vec![F("\\mathrm{fab}")],
        PrimitiveOperation::UprightFact => vec![F("\\mathrm{fact}")],
        PrimitiveOperation::UprightFund => vec![F("\\mathrm{fund}")],
        PrimitiveOperation::UprightHon => vec![F("\\mathrm{hon}")],
        PrimitiveOperation::UprightId => vec![F("\\mathrm{id}")],
        PrimitiveOperation::UprightIm => vec![F("\\mathrm{im}")],
        PrimitiveOperation::UprightInfo => vec![F("\\mathrm{info}")],
        PrimitiveOperation::UprightInt => vec![F("\\mathrm{int}")],
        PrimitiveOperation::UprightLoop => vec![F("\\mathrm{loop}")],
        PrimitiveOperation::UprightMaint => vec![F("\\mathrm{maint}")],
        PrimitiveOperation::UprightNar => vec![F("\\mathrm{nar}")],
        PrimitiveOperation::UprightNull => vec![F("\\mathrm{null}")],
        PrimitiveOperation::UprightOp => vec![F("\\mathrm{op}")],
        PrimitiveOperation::UprightPool => vec![F("\\mathrm{pool}")],
        PrimitiveOperation::UprightRate => vec![F("\\mathrm{rate}")],
        PrimitiveOperation::UprightRdr => vec![F("\\mathrm{rdr}")],
        PrimitiveOperation::UprightRec => vec![F("\\mathrm{rec}")],
        PrimitiveOperation::UprightRelease => vec![F("\\mathrm{release}")],
        PrimitiveOperation::UprightRep => vec![F("\\mathrm{rep}")],
        PrimitiveOperation::UprightRes => vec![F("\\mathrm{res}")],
        PrimitiveOperation::UprightRight => vec![F("\\mathrm{right}")],
        PrimitiveOperation::UprightRot => vec![F("\\mathrm{rot}")],
        PrimitiveOperation::UprightSelf => vec![F("\\mathrm{self}")],
        PrimitiveOperation::UprightSev => vec![F("\\mathrm{sev}")],
        PrimitiveOperation::UprightSn => vec![F("\\mathrm{sn}")],
        PrimitiveOperation::UprightSpan => vec![F("\\mathrm{span}")],
        PrimitiveOperation::UprightStock => vec![F("\\mathrm{stock}")],
        PrimitiveOperation::UprightTremor => vec![F("\\mathrm{tremor}")],
        PrimitiveOperation::UprightVel => vec![F("\\mathrm{vel}")],
        PrimitiveOperation::UprightVer => vec![F("\\mathrm{ver}")],
        PrimitiveOperation::UprightWedge => vec![F("\\mathrm{wedge}")],
        PrimitiveOperation::OperatorUpperIm => vec![F("\\operatorname{Im}")],
        PrimitiveOperation::OperatorRealPart => vec![F("\\operatorname{Re}")],
        PrimitiveOperation::OperatorVar => vec![F("\\operatorname{Var}")],
        PrimitiveOperation::OperatorCol => vec![F("\\operatorname{col}")],
        PrimitiveOperation::OperatorColour => vec![F("\\operatorname{colour}")],
        PrimitiveOperation::OperatorLowerIm => vec![F("\\operatorname{im}")],
        PrimitiveOperation::OperatorIntegrity => vec![F("\\operatorname{integrity}")],
        PrimitiveOperation::OperatorReport => vec![F("\\operatorname{report}")],
        PrimitiveOperation::OperatorSign => vec![F("\\operatorname{sign}")],
        PrimitiveOperation::OperatorStake => vec![F("\\operatorname{stake}")],
        PrimitiveOperation::OperatorSupp => vec![F("\\operatorname{supp}")],
        PrimitiveOperation::OperatorReach => vec![F("\\operatorname{reach}")],
        PrimitiveOperation::OperatorInfo => vec![F("\\operatorname{info}")],
        PrimitiveOperation::OperatorVerdict => vec![F("\\operatorname{verdict}")],
        PrimitiveOperation::OperatorDiag => vec![F("\\operatorname{diag}")],
        PrimitiveOperation::OperatorRank => vec![F("\\operatorname{rank}")],
        PrimitiveOperation::OperatorArgMax => vec![F("\\operatorname*{arg\\,max}")],
        PrimitiveOperation::OperatorArgMin => vec![F("\\operatorname*{arg\\,min}")],
        PrimitiveOperation::Bold => vec![F("\\mathbf{"), A(0), F("}")],
        PrimitiveOperation::SansSerif => vec![F("\\mathsf{"), A(0), F("}")],
        PrimitiveOperation::Blackboard => vec![F("\\mathbb{"), A(0), F("}")],
        NumberSign => vec![F("\\#")],
        UprightK => vec![F("\\mathrm{K}")],
        UprightLowerA => vec![F("\\mathrm{a}")],
        PlusMark => vec![F("{+}")],
        MinusMark => vec![F(if target == RenderTarget::Macro {
            "{-}"
        } else {
            "{−}"
        })],
        PerpendicularMark => vec![F("{\\perp}")],
        CenteredDotMark => vec![F("{\\cdot}")],
        Slash => vec![A(0), F("/"), A(1)],
        Nu | VariantRho | ForAll | Exists => {
            if target == RenderTarget::Macro {
                vec![F(operation.host_tokens()[0]), F("{}")]
            } else if let Some(scalar) = operation.unicode_scalar() {
                vec![F(scalar)]
            } else {
                vec![F(operation.host_tokens()[0]), F("{}")]
            }
        }
        Alpha | Beta | Omega | CapitalOmega | CapitalXi | Chi | Eta | Lambda | Mu | Phi | Tau
        | Theta | VariantEpsilon | Zeta | Nabla => {
            if target == RenderTarget::Macro {
                vec![F(operation.host_tokens()[0]), F("{}")]
            } else {
                vec![F(operation
                    .unicode_scalar()
                    .expect("closed scalar operation"))]
            }
        }
        Calligraphic => vec![F("\\mathcal{"), A(0), F("}")],
        UprightVir => vec![F("\\mathrm{vir}")],
        UprightS => vec![F("\\mathrm{S}")],
        UprightNet => vec![F("\\mathrm{net}")],
        Sigma | Gamma => {
            if target == RenderTarget::Macro {
                if spelling == SpellingMode::Display {
                    vec![F(operation.host_tokens()[0])]
                } else {
                    vec![F(operation.host_tokens()[0]), F("{}")]
                }
            } else {
                vec![F(operation.unicode_scalar().expect("closed scalar"))]
            }
        }
        Dot => vec![F("\\dot{"), A(0), F("}")],
        Underbrace => vec![F("\\underbrace{"), A(0), F("}_{"), A(1), F("}")],
        Times => vec![
            A(0),
            F(if target == RenderTarget::Macro {
                "\\times{}"
            } else {
                "×"
            }),
            A(1),
        ],
        TightJoin => vec![A(0), A(1)],
        Subtract if spelling == SpellingMode::Inline => vec![
            A(0),
            F(if target == RenderTarget::Macro {
                "-"
            } else {
                "−"
            }),
            A(1),
        ],
        Subtract => vec![
            A(0),
            F(if target == RenderTarget::Macro {
                "\\;-\\;"
            } else {
                "\\;−\\;"
            }),
            A(1),
        ],
        Fraction => vec![
            F(operation.host_tokens()[0]),
            F("{"),
            A(0),
            F("}{"),
            A(1),
            F("}"),
        ],
        Subscript => vec![F("{"), A(0), F("}_{"), A(1), F("}")],
        Superscript => vec![F("{"), A(0), F("}^{"), A(1), F("}")],
        Add if spelling == SpellingMode::Display => vec![A(0), F("\\;+\\;"), A(1)],
        Equal if spelling == SpellingMode::Display => vec![A(0), F("\\;=\\;"), A(1)],
        LessEqual => vec![
            A(0),
            F(if target == RenderTarget::Macro {
                "\\le{}"
            } else {
                "≤"
            }),
            A(1),
        ],
        Add => vec![A(0), F("+"), A(1)],
        Equal => vec![A(0), F("="), A(1)],
        Negate => vec![
            F(if target == RenderTarget::Macro {
                "-"
            } else {
                "−"
            }),
            A(0),
        ],
        Multiply => {
            let mut parts = vec![A(0)];
            if target == RenderTarget::Macro {
                parts.extend([F(operation.host_tokens()[0]), F("{}")]);
            } else {
                parts.push(F(operation
                    .unicode_scalar()
                    .expect("closed scalar operation")));
            }
            parts.push(A(1));
            parts
        }
        Juxtapose => vec![
            F("{"),
            A(0),
            F("}"),
            F(operation.host_tokens()[0]),
            F("{"),
            A(1),
            F("}"),
        ],
        Parentheses => vec![F("("), A(0), F(")")],
        Dimension => vec![F("["), A(0), F("]")],
        PrimitiveOperation::Comma => vec![A(0), F(","), A(1)],
        PrimitiveOperation::Wedge | PrimitiveOperation::PlusMinus => {
            let middle = if target == RenderTarget::Unicode {
                operation.unicode_scalar().expect("closed scalar")
            } else if operation == PrimitiveOperation::Wedge {
                "\\wedge{}"
            } else {
                "\\pm{}"
            };
            vec![A(0), F(middle), A(1)]
        }
        PrimitiveOperation::PlusMinusPrefix => vec![F("\\pm{}"), A(0)],
        PrimitiveOperation::Root => vec![F("\\sqrt[{"), A(0), F("}]{"), A(1), F("}")],
        PrimitiveOperation::SquareRoot => vec![F("\\sqrt{"), A(0), F("}")],
        PrimitiveOperation::Bar
        | PrimitiveOperation::Hat
        | PrimitiveOperation::Overline
        | PrimitiveOperation::WideHat
        | PrimitiveOperation::WideTilde => {
            vec![F(operation.host_tokens()[0]), F("{"), A(0), F("}")]
        }
        PrimitiveOperation::Braces => vec![F("\\{"), A(0), F("\\}")],
        PrimitiveOperation::Absolute => vec![F("|"), A(0), F("|")],
        PrimitiveOperation::Norm => vec![F("\\lVert "), A(0), F("\\rVert{}")],
        PrimitiveOperation::AngleBrackets => vec![F("\\langle "), A(0), F("\\rangle{}")],
        PrimitiveOperation::ArcTan
        | PrimitiveOperation::Cos
        | PrimitiveOperation::Kernel
        | PrimitiveOperation::Maximum
        | PrimitiveOperation::Minimum
        | PrimitiveOperation::Limit
        | PrimitiveOperation::Integral
        | PrimitiveOperation::Sin
        | PrimitiveOperation::Sum
        | PrimitiveOperation::BigDirectSum => vec![F(operation.host_tokens()[0]), F("{}")],
        PrimitiveOperation::CapitalDelta
        | PrimitiveOperation::CapitalPhi
        | PrimitiveOperation::CapitalPi
        | PrimitiveOperation::CapitalSigma
        | PrimitiveOperation::Angle
        | PrimitiveOperation::Asterisk
        | PrimitiveOperation::Bullet
        | PrimitiveOperation::Delta
        | PrimitiveOperation::Dots
        | PrimitiveOperation::Ell
        | PrimitiveOperation::Infinity
        | PrimitiveOperation::Kappa
        | PrimitiveOperation::Partial
        | PrimitiveOperation::Pi
        | PrimitiveOperation::Psi
        | PrimitiveOperation::Rho
        | PrimitiveOperation::Star
        | PrimitiveOperation::VariantPi
        | PrimitiveOperation::MediumBlackSquare => {
            if target == RenderTarget::Macro || operation.unicode_scalar().is_none() {
                vec![F(operation.host_tokens()[0]), F("{}")]
            } else {
                vec![F(operation.unicode_scalar().expect("closed scalar"))]
            }
        }
        PrimitiveOperation::Less | PrimitiveOperation::Greater => {
            vec![A(0), F(operation.host_tokens()[0]), A(1)]
        }
        PrimitiveOperation::LongDoubleArrow
        | PrimitiveOperation::LongImplies
        | PrimitiveOperation::Implies
        | PrimitiveOperation::Approximate
        | PrimitiveOperation::Equivalent
        | PrimitiveOperation::GreaterEqual
        | PrimitiveOperation::MuchGreater
        | PrimitiveOperation::Iff
        | PrimitiveOperation::Member
        | PrimitiveOperation::LeftArrow
        | PrimitiveOperation::DoubleArrow
        | PrimitiveOperation::LessSimilar
        | PrimitiveOperation::MuchLess
        | PrimitiveOperation::LongMapsTo
        | PrimitiveOperation::MapsTo
        | PrimitiveOperation::NotEqual
        | PrimitiveOperation::NotMember
        | PrimitiveOperation::Parallel
        | PrimitiveOperation::Perpendicular
        | PrimitiveOperation::Proportional
        | PrimitiveOperation::Similar
        | PrimitiveOperation::StrictSubset
        | PrimitiveOperation::StrictSuperset
        | PrimitiveOperation::RightArrow => {
            if target == RenderTarget::Macro || operation.unicode_scalar().is_none() {
                vec![A(0), F(operation.host_tokens()[0]), F("{}"), A(1)]
            } else {
                vec![
                    A(0),
                    F(operation.unicode_scalar().expect("closed scalar")),
                    A(1),
                ]
            }
        }
    }
}
fn operation_of<Use>(
    notation: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
) -> Option<PrimitiveOperation> {
    let expanded;
    let expr = if matches!(
        expr,
        ExprDraft::Call {
            callee: Callee::Definition(_),
            ..
        }
    ) {
        expanded = notation.expanded_draft(expr)?;
        &expanded
    } else {
        expr
    };
    let ExprDraft::Call {
        callee: Callee::Primitive(id),
        ..
    } = expr
    else {
        return None;
    };
    notation
        .primitives()
        .iter()
        .find(|row| row.id() == *id)
        .map(ftoo_manifest::PrimitiveSpec::operation)
}
fn binding(operation: PrimitiveOperation) -> u8 {
    use PrimitiveOperation::{
        Add, Equal, Juxtapose, LessEqual, Multiply, Negate, Subscript, Subtract, Superscript,
        TightJoin, Times,
    };
    match operation {
        Equal
        | LessEqual
        | PrimitiveOperation::Approximate
        | PrimitiveOperation::Equivalent
        | PrimitiveOperation::GreaterEqual
        | PrimitiveOperation::Less
        | PrimitiveOperation::Greater
        | PrimitiveOperation::MuchGreater
        | PrimitiveOperation::Iff
        | PrimitiveOperation::Member
        | PrimitiveOperation::LeftArrow
        | PrimitiveOperation::DoubleArrow
        | PrimitiveOperation::LessSimilar
        | PrimitiveOperation::MuchLess
        | PrimitiveOperation::LongMapsTo
        | PrimitiveOperation::MapsTo
        | PrimitiveOperation::NotEqual
        | PrimitiveOperation::NotMember
        | PrimitiveOperation::Parallel
        | PrimitiveOperation::Perpendicular
        | PrimitiveOperation::Proportional
        | PrimitiveOperation::Similar
        | PrimitiveOperation::StrictSubset
        | PrimitiveOperation::StrictSuperset
        | PrimitiveOperation::RightArrow
        | PrimitiveOperation::LongDoubleArrow
        | PrimitiveOperation::LongImplies
        | PrimitiveOperation::Implies => 1,
        Add | Subtract | PrimitiveOperation::PlusMinus => 2,
        Multiply | Times | PrimitiveOperation::Slash | PrimitiveOperation::Wedge => 3,
        PrimitiveOperation::Comma | PrimitiveOperation::Condition => 0,
        TightJoin | Juxtapose => 4,
        Negate | PrimitiveOperation::PlusMinusPrefix => 5,
        Subscript | Superscript | PrimitiveOperation::Restriction => 6,
        _ => 7,
    }
}
fn needs_group<Use>(
    notation: &CheckedNotation<'_, '_, Use>,
    parent: PrimitiveOperation,
    child: &ExprDraft,
    index: usize,
) -> bool {
    if binding(parent) >= 7
        || (matches!(
            parent,
            PrimitiveOperation::Subscript | PrimitiveOperation::Superscript
        ) && index == 1)
    {
        return false;
    }
    let Some(inner) = operation_of(notation, child) else {
        return false;
    };
    let child_binding = binding(inner);
    let parent_binding = binding(parent);
    child_binding < parent_binding
        || (child_binding == parent_binding
            && (index != 0 || parent_binding == 1)
            && parent_binding <= 4)
}
fn definition_argument_groups<Use>(
    notation: &CheckedNotation<'_, '_, Use>,
    id: &DefinitionId,
    arguments: &[ExprDraft],
) -> Result<Vec<bool>> {
    let template = notation
        .expanded_definition_template(id.clone())
        .ok_or_else(|| {
            admission(
                RuleId::M051,
                NotationStage::Ast,
                NotationSite::Expression { path: vec![] },
                NotationFault::SourcePresentation {
                    reason: "definition template cannot expand for grouping".into(),
                },
            )
        })?;
    let mut groups = vec![false; arguments.len()];
    let mut pending = vec![(&template, None)];
    while let Some((part, parent)) = pending.pop() {
        match part {
            ExprDraft::Slot { index } => {
                if let Some((operation, position)) = parent
                    && let Some(argument) = arguments.get(usize::from(*index))
                    && needs_group(notation, operation, argument, position)
                {
                    groups[usize::from(*index)] = true;
                }
            }
            ExprDraft::Call {
                callee: Callee::Primitive(id),
                arguments: children,
            } => {
                let operation = notation
                    .primitives()
                    .iter()
                    .find(|row| row.id() == *id)
                    .expect("checked primitive")
                    .operation();
                for (position, child) in children.iter().enumerate() {
                    pending.push((child, Some((operation, position))));
                }
            }
            ExprDraft::Call { .. } | ExprDraft::Literal { .. } | ExprDraft::Text { .. } => {}
        }
    }
    Ok(groups)
}
fn print_kind(print: Option<&[MathPrintEvent]>, frame: &Frame<'_>, kind: MathPrintKind) -> bool {
    frame.position.as_ref().is_some_and(|position| {
        print.is_some_and(|events| {
            events
                .iter()
                .any(|event| event.path == *position && event.kind == kind)
        })
    })
}
fn fraction_style(print: Option<&[MathPrintEvent]>, frame: &Frame<'_>) -> FractionStyle {
    frame
        .position
        .as_ref()
        .and_then(|position| {
            print.and_then(|events| {
                events.iter().find_map(|event| {
                    if event.path == *position
                        && let MathPrintKind::FractionStyle(style) = event.kind
                    {
                        return Some(style);
                    }
                    None
                })
            })
        })
        .unwrap_or(FractionStyle::Automatic)
}
fn delimiter_style(
    print: Option<&[MathPrintEvent]>,
    frame: &Frame<'_>,
) -> (DelimiterSize, DelimiterSize) {
    frame
        .position
        .as_ref()
        .and_then(|position| {
            print.and_then(|events| {
                events.iter().find_map(|event| {
                    if event.path == *position
                        && let MathPrintKind::DelimiterStyle { left, right } = event.kind
                    {
                        return Some((left, right));
                    }
                    None
                })
            })
        })
        .unwrap_or((DelimiterSize::Natural, DelimiterSize::Natural))
}
fn styled_delimiter(
    operation: PrimitiveOperation,
    sizes: (DelimiterSize, DelimiterSize),
) -> Option<Vec<Part>> {
    use Part::{Argument as A, Fixed as F};
    let (open, close) = match operation {
        PrimitiveOperation::Parentheses => ("(", ")"),
        PrimitiveOperation::Dimension => ("[", "]"),
        PrimitiveOperation::Braces => ("\\{", "\\}"),
        PrimitiveOperation::Absolute => ("|", "|"),
        PrimitiveOperation::Norm => ("\\lVert", "\\rVert"),
        PrimitiveOperation::AngleBrackets => ("\\langle", "\\rangle"),
        _ => return None,
    };
    if sizes == (DelimiterSize::Natural, DelimiterSize::Natural) {
        return None;
    }
    let prefix = |size| match size {
        DelimiterSize::Natural => "",
        DelimiterSize::Automatic => "\\left",
        DelimiterSize::Big1 => "\\bigl",
        DelimiterSize::Big2 => "\\Bigl",
    };
    let suffix = |size| match size {
        DelimiterSize::Natural => "",
        DelimiterSize::Automatic => "\\right",
        DelimiterSize::Big1 => "\\bigr",
        DelimiterSize::Big2 => "\\Bigr",
    };
    let mut pieces = vec![
        F(prefix(sizes.0)),
        F(open),
        A(0),
        F(suffix(sizes.1)),
        F(close),
    ];
    if open.starts_with('\\') {
        pieces.insert(2, F(" "));
    }
    if close.starts_with('\\') {
        pieces.push(F("{}"));
    }
    Some(pieces)
}
fn spacing_parts(
    pieces: Vec<Part>,
    print: Option<&[MathPrintEvent]>,
    frame: &Frame<'_>,
    operation: PrimitiveOperation,
) -> Vec<Part> {
    let Some(position) = &frame.position else {
        return pieces;
    };
    let mut events: Vec<_> = print
        .into_iter()
        .flatten()
        .filter_map(|event| {
            if event.path != *position {
                return None;
            }
            let MathPrintKind::Spacing { boundary, intent } = event.kind else {
                return None;
            };
            let command = match intent {
                ftoo_manifest::MathSpacingIntent::Thin => "\\,",
                ftoo_manifest::MathSpacingIntent::NegativeThin => "\\!",
                ftoo_manifest::MathSpacingIntent::ExplicitSpace => "\\ ",
                _ => return None,
            };
            Some((boundary, event.bytes.start, command))
        })
        .collect();
    if events.is_empty() {
        return pieces;
    }
    events.sort_by_key(|event| event.1);
    let mut out = Vec::new();
    let mut seen = 0;
    let mut emitted = vec![false; events.len()];
    // A delimiter owns the final gap just inside its closing token.
    let delimiter = matches!(
        operation,
        PrimitiveOperation::Braces
            | PrimitiveOperation::Parentheses
            | PrimitiveOperation::Dimension
    );

    for part in pieces {
        if operation == PrimitiveOperation::Juxtapose
            && matches!(part, Part::Fixed("\\,"))
            && events.iter().any(|e| e.0 == 1)
        {
            for (index, (boundary, _, command)) in events.iter().enumerate() {
                if *boundary == 1 {
                    out.push(Part::Fixed(command));
                    emitted[index] = true;
                }
            }
            continue;
        }
        if matches!(part, Part::Argument(_) | Part::NegatedArgument(_)) {
            for (index, (boundary, _, command)) in events.iter().enumerate() {
                if usize::from(*boundary) == seen && !emitted[index] {
                    out.push(Part::Fixed(command));
                    emitted[index] = true;
                }
            }
            seen += 1;
        }
        out.push(part);
        if delimiter && matches!(part, Part::Argument(0)) {
            for (index, (boundary, _, command)) in events.iter().enumerate() {
                if *boundary == 1 && !emitted[index] {
                    out.push(Part::Fixed(command));
                    emitted[index] = true;
                }
            }
        }
    }
    for (index, (_, _, command)) in events.iter().enumerate() {
        if !emitted[index] {
            out.push(Part::Fixed(command));
        }
    }
    out
}

#[cfg(test)]
fn normalize_printer_node(
    node: &ExprDraft,
    position: &mut Vec<usize>,
    groups: &BTreeSet<Vec<usize>>,
    minus: &BTreeSet<Vec<usize>>,
    seen_groups: &mut BTreeSet<Vec<usize>>,
    seen_minus: &mut BTreeSet<Vec<usize>>,
) -> Option<ExprDraft> {
    let node = if groups.contains(position) {
        let ExprDraft::Call {
            callee: Callee::Primitive(ftoo_manifest::PrimitiveId::Parentheses),
            arguments,
        } = node
        else {
            return None;
        };
        if arguments.len() != 1 {
            return None;
        }
        seen_groups.insert(position.clone());
        &arguments[0]
    } else {
        node
    };
    if minus.contains(position) {
        let ExprDraft::Call {
            callee: Callee::Primitive(ftoo_manifest::PrimitiveId::Add),
            arguments,
        } = node
        else {
            return None;
        };
        if arguments.len() != 2 {
            return None;
        }
        let ExprDraft::Call {
            callee: Callee::Primitive(ftoo_manifest::PrimitiveId::Negate),
            arguments: negated,
        } = &arguments[1]
        else {
            return None;
        };
        if negated.len() != 1 {
            return None;
        }
        seen_minus.insert(position.clone());
        position.push(0);
        let left = normalize_printer_node(
            &arguments[0],
            position,
            groups,
            minus,
            seen_groups,
            seen_minus,
        )?;
        position.pop();
        position.push(1);
        let right = normalize_printer_node(
            &negated[0],
            position,
            groups,
            minus,
            seen_groups,
            seen_minus,
        )?;
        position.pop();
        return Some(ExprDraft::Call {
            callee: Callee::Primitive(ftoo_manifest::PrimitiveId::Subtract),
            arguments: vec![left, right],
        });
    }
    match node {
        ExprDraft::Call { callee, arguments } => {
            let mut restored = Vec::with_capacity(arguments.len());
            for (index, child) in arguments.iter().enumerate() {
                position.push(index);
                restored.push(normalize_printer_node(
                    child,
                    position,
                    groups,
                    minus,
                    seen_groups,
                    seen_minus,
                )?);
                position.pop();
            }
            Some(ExprDraft::Call {
                callee: callee.clone(),
                arguments: restored,
            })
        }
        _ => Some(node.clone()),
    }
}

/// Remove only recorded printer fences and restore only recorded inline minus spellings.
#[cfg(test)]
pub(super) fn normalized_reparse(candidate: &Candidate, parsed: &ExprDraft) -> Option<ExprDraft> {
    let groups: BTreeSet<_> = candidate.printer_group.iter().cloned().collect();
    let minus: BTreeSet<_> = candidate.printer_subtract.iter().cloned().collect();
    if groups.len() != candidate.printer_group.len()
        || minus.len() != candidate.printer_subtract.len()
    {
        return None;
    }
    let mut seen_groups = BTreeSet::new();
    let mut seen_minus = BTreeSet::new();
    let restored = normalize_printer_node(
        parsed,
        &mut vec![],
        &groups,
        &minus,
        &mut seen_groups,
        &mut seen_minus,
    )?;
    (seen_groups == groups && seen_minus == minus).then_some(restored)
}
pub(super) fn append(
    output: &mut Candidate,
    text: &str,
    origins: Vec<NotationOrigin>,
    owner: RenderOwner,
    case: &str,
) -> Result<()> {
    if output.source.len() + text.len() > MAX_NOTATION_OUTPUT_BYTES {
        return Err(admission(
            RuleId::M051,
            NotationStage::Names,
            NotationSite::Rendered {
                owner,
                case: case.into(),
                bytes: output.source.len()..output.source.len() + text.len(),
                origins,
            },
            NotationFault::NotationLimit {
                resource: NotationResource::OutputBytes,
                limit: MAX_NOTATION_OUTPUT_BYTES,
                actual: MAX_NOTATION_OUTPUT_BYTES + 1,
            },
        ));
    }
    output.source.push_str(text);
    for origin in origins {
        if !output.origins.contains(&origin) {
            output.origins.push(origin);
        }
    }
    Ok(())
}
#[allow(clippy::needless_pass_by_value)] // Keep the checked-render lookup API stable.
fn marked<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    id: DefinitionId,
) -> bool {
    let reasons = effective.map_or_else(
        || {
            n.definition(id.clone())
                .expect("checked render identity")
                .status()
                .map(ftoo_manifest::SymbolStatus::reasons)
        },
        |view| {
            view.effective_status(id.clone())
                .map(ftoo_audit::retention::EffectiveSymbolStatus::reasons)
        },
    );
    reasons.is_some_and(should_mark)
}
pub(super) fn should_mark(reasons: &[PendingReason]) -> bool {
    reasons
        .iter()
        .any(|reason| !matches!(reason, PendingReason::InheritedUnbound { .. }))
}
#[derive(Clone, Copy)]
enum Mode {
    Expression,
    Declaration,
    PendingBody,
}
fn definition<'a, Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &'a CheckedNotation<'_, '_, Use>,
    id: DefinitionId,
    environment: Rc<Vec<Frame<'a>>>,
    mut origins: Vec<NotationOrigin>,
    stack: &mut Vec<Action<'a>>,
    unmarked: bool,
) {
    let decorate = marked(effective, n, id.clone());
    if !unmarked && decorate {
        stack.push(Action::Text("}_{\\text{pending}}".into(), origins.clone()));
    }
    match n
        .definition(id.clone())
        .expect("checked render identity")
        .spec()
        .kind()
    {
        DefinitionKind::Alias { target, .. } => {
            origins.push(NotationOrigin {
                definition: Some(id),
                path: vec![NotationPathPart::Field("target".into())],
            });
            definition(
                effective,
                n,
                target.clone(),
                environment,
                origins.clone(),
                stack,
                unmarked,
            );
        }
        DefinitionKind::Canonical { body, .. }
        | DefinitionKind::Constructor { body }
        | DefinitionKind::Inherited { body } => stack.push(Action::Visit(Frame {
            expr: body,
            environment,
            definition: Some(id),
            path: vec![NotationPathPart::Field("body".into())],
            origins: origins.clone(),
            position: None,
        })),
    }
    if !unmarked && decorate {
        stack.push(Action::Text("\\underbrace{".into(), origins));
    }
}
std::thread_local! {
    static DISPLAY_GROUPS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl super::RenderableNotation<'_, '_, '_> {
    pub(crate) fn with_display_groups<T>(render: impl FnOnce() -> T) -> T {
        struct Restore(bool);
        impl Drop for Restore {
            fn drop(&mut self) {
                DISPLAY_GROUPS.set(self.0);
            }
        }
        let _restore = Restore(DISPLAY_GROUPS.replace(true));
        render()
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // One renderer carries target, owner, case and spelling boundaries.
fn emit<'a, Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &'a CheckedNotation<'_, '_, Use>,
    mut stack: Vec<Action<'a>>,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
    mode: Mode,
    spelling: SpellingMode,
    print: Option<&[MathPrintEvent]>,
    invocation: InvocationContext,
) -> Result<Candidate> {
    // Display projection may supply invisible grouping only where the
    // source-aware reparse checks the expanded tree and print events.
    let display_group = DISPLAY_GROUPS.get() && print.is_some();

    let unmarked = matches!(mode, Mode::PendingBody);
    let mut output = Candidate {
        source: String::new(),
        origins: vec![],
        printer_group: vec![],
        printer_subtract: vec![],
    };
    while let Some(action) = stack.pop() {
        match action {
            Action::Text(text, origins) => {
                append(&mut output, &text, origins, owner.clone(), case)?;
            }
            Action::Visit(frame) => {
                let mut origins = frame.origins.clone();
                origins.push(frame.origin());
                let definition_groups = if let ExprDraft::Call {
                    callee: Callee::Definition(id),
                    arguments,
                } = frame.expr
                {
                    let groups = if print.is_some() || target == RenderTarget::Macro {
                        Some(definition_argument_groups(n, id, arguments)?)
                    } else {
                        None
                    };
                    if !display_group
                        && print.is_some()
                        && groups
                            .as_ref()
                            .is_some_and(|groups| groups.iter().any(|group| *group))
                    {
                        return Err(admission(
                            RuleId::M051,
                            NotationStage::Ast,
                            NotationSite::Expression { path: vec![] },
                            NotationFault::SourcePresentation {
                                reason: "missing source grouping for operand".into(),
                            },
                        ));
                    }
                    groups
                } else {
                    None
                };
                match frame.expr {
                    ExprDraft::Literal { value } => {
                        // A script consisting of one literal has no argument
                        // boundary for spacing_parts to visit.
                        if display_group && let Some(path) = &frame.position {
                            for event in print.into_iter().flatten().filter(|e| e.path == *path) {
                                if let MathPrintKind::Spacing {
                                    boundary: 0,
                                    intent: ftoo_manifest::MathSpacingIntent::Thin,
                                } = event.kind
                                {
                                    append(
                                        &mut output,
                                        r"\,",
                                        origins.clone(),
                                        owner.clone(),
                                        case,
                                    )?;
                                }
                            }
                        }
                        append(&mut output, value, origins, owner.clone(), case)?;
                    }
                    ExprDraft::Text { runs } => {
                        let mut source = String::from("\\text{");
                        for run in runs {
                            source.push_str(&run.text);
                        }
                        source.push('}');
                        append(&mut output, &source, origins, owner.clone(), case)?;
                    }
                    ExprDraft::Slot { index } if matches!(mode, Mode::Declaration) => append(
                        &mut output,
                        &format!("#{}", index + 1),
                        origins,
                        owner.clone(),
                        case,
                    )?,
                    ExprDraft::Slot { index } => {
                        let mut argument = frame.environment[usize::from(*index)].clone();
                        argument.origins = origins;
                        stack.push(Action::Visit(argument));
                    }
                    ExprDraft::Call {
                        callee: Callee::Primitive(id),
                        arguments,
                    } => {
                        let operation = n
                            .primitives()
                            .iter()
                            .find(|p| p.id() == *id)
                            .expect("checked primitive")
                            .operation();
                        if operation == PrimitiveOperation::Subtract
                            && spelling == SpellingMode::Inline
                            && print.is_none()
                            && let Some(position) = &frame.position
                        {
                            output.printer_subtract.push(position.clone());
                        }
                        let mut pieces = parts(operation, target, spelling);
                        // Keep the display operator as the script nucleus. Grouping
                        // it as an ordinary base changes where TeX puts the limit.
                        if print.is_some() && operation == PrimitiveOperation::Limit {
                            pieces = vec![Part::Fixed("\\lim")];
                        }
                        if print.is_some()
                            && operation == PrimitiveOperation::Subscript
                            && operation_of(n, &arguments[0]) == Some(PrimitiveOperation::Limit)
                        {
                            pieces = vec![
                                Part::Argument(0),
                                Part::Fixed("_{"),
                                Part::Argument(1),
                                Part::Fixed("}"),
                            ];
                        }
                        if let Some(styled) =
                            styled_delimiter(operation, delimiter_style(print, &frame))
                        {
                            pieces = styled;
                        }
                        if operation == PrimitiveOperation::Fraction {
                            pieces[0] = Part::Fixed(match fraction_style(print, &frame) {
                                FractionStyle::Automatic => "\\frac",
                                FractionStyle::Text => "\\tfrac",
                                FractionStyle::Display => "\\dfrac",
                            });
                        }
                        pieces = spacing_parts(pieces, print, &frame, operation);
                        if operation == PrimitiveOperation::Negate
                            && print.is_none()
                            && matches!(mode, Mode::Expression)
                        {
                            pieces = vec![
                                Part::Fixed(if target == RenderTarget::Macro {
                                    "{-"
                                } else {
                                    "{−"
                                }),
                                Part::Argument(0),
                                Part::Fixed("}"),
                            ];
                        }
                        if operation == PrimitiveOperation::Add
                            && spelling == SpellingMode::Inline
                            && matches!(
                                operation_of(n, &arguments[1]),
                                Some(PrimitiveOperation::Negate)
                            )
                            && (print.is_none()
                                || print_kind(print, &frame, MathPrintKind::BinaryMinus))
                        {
                            pieces = vec![
                                Part::Argument(0),
                                Part::Fixed(if target == RenderTarget::Macro {
                                    "-"
                                } else {
                                    "−"
                                }),
                                Part::NegatedArgument(1),
                            ];
                        }
                        for part in pieces.into_iter().rev() {
                            match part {
                                Part::Fixed(text) => {
                                    stack.push(Action::Text(text.into(), origins.clone()));
                                }
                                Part::Argument(i) | Part::NegatedArgument(i) => {
                                    let child = frame.child(&arguments[i], i);
                                    let child = if matches!(part, Part::NegatedArgument(_)) {
                                        let ExprDraft::Call {
                                            arguments: nested, ..
                                        } = &arguments[i]
                                        else {
                                            unreachable!()
                                        };
                                        child.child(&nested[0], 0)
                                    } else {
                                        child
                                    };
                                    let substituted = if let ExprDraft::Slot { index } = child.expr
                                    {
                                        frame
                                            .environment
                                            .get(usize::from(*index))
                                            .map_or(child.expr, |bound| bound.expr)
                                    } else {
                                        child.expr
                                    };
                                    let formal_boundary = matches!(mode, Mode::Declaration)
                                        && matches!(child.expr, ExprDraft::Slot { .. })
                                        && (binding(operation) < 7
                                            || matches!(
                                                operation,
                                                PrimitiveOperation::Dimension
                                                    | PrimitiveOperation::Parentheses
                                            ))
                                        && !(matches!(
                                            operation,
                                            PrimitiveOperation::Subscript
                                                | PrimitiveOperation::Superscript
                                        ) && i == 1);
                                    let required = formal_boundary
                                        || needs_group(n, operation, substituted, i);
                                    let authored =
                                        print_kind(print, &child, MathPrintKind::InvisibleGroup);
                                    if required || authored {
                                        let nonprinting_juxtapose = matches!(
                                            operation,
                                            PrimitiveOperation::Juxtapose
                                                | PrimitiveOperation::TightJoin
                                        ) && binding(
                                            operation_of(n, substituted).unwrap_or(operation),
                                        ) == binding(operation);
                                        let definition_juxtapose = nonprinting_juxtapose
                                            && matches!(
                                                substituted,
                                                ExprDraft::Call {
                                                    callee: Callee::Definition(_),
                                                    ..
                                                }
                                            );
                                        if !display_group
                                            && required
                                            && !definition_juxtapose
                                            && print.is_some()
                                            && !authored
                                            && child.position.is_some()
                                        {
                                            return Err(admission(
                                                RuleId::M051,
                                                NotationStage::Ast,
                                                NotationSite::Expression { path: vec![] },
                                                NotationFault::SourcePresentation {
                                                    reason: "missing source grouping for operand"
                                                        .into(),
                                                },
                                            ));
                                        }
                                        let braces = display_group
                                            || formal_boundary
                                            || authored
                                            || nonprinting_juxtapose;
                                        let (open, close) =
                                            if braces { ("{", "}") } else { ("(", ")") };
                                        if !braces
                                            && print.is_none()
                                            && let Some(position) = &child.position
                                        {
                                            output.printer_group.push(position.clone());
                                        }
                                        stack.push(Action::Text(close.into(), origins.clone()));
                                        stack.push(Action::Visit(child));
                                        stack.push(Action::Text(open.into(), origins.clone()));
                                    } else {
                                        stack.push(Action::Visit(child));
                                    }
                                }
                            }
                        }
                    }
                    ExprDraft::Call {
                        callee: Callee::Definition(id),
                        arguments,
                    } if target == RenderTarget::Macro && !unmarked => {
                        let context = invocation;
                        let generated = match id {
                            DefinitionId::Generated(generated) => Some(generated),
                            _ => None,
                        };
                        if context == InvocationContext::Native
                            && generated.is_some_and(|generated| generated.command() == "transpose")
                        {
                            stack.push(Action::Text("\\transpose".into(), origins.clone()));
                            stack.push(Action::Visit(frame.child(&arguments[0], 0)));
                            continue;
                        }
                        let groups = definition_groups
                            .as_ref()
                            .expect("macro groups computed once");
                        let generated_declaration = !matches!(
                            n.definition(id.clone())
                                .expect("checked definition")
                                .spec()
                                .kind(),
                            DefinitionKind::Inherited { .. }
                        );
                        if arguments.is_empty()
                            && spelling != SpellingMode::Display
                            && !(context == InvocationContext::Native && generated.is_some())
                        {
                            stack.push(Action::Text("{}".into(), origins.clone()));
                        }
                        for (i, arg) in arguments.iter().enumerate().rev() {
                            let child = frame.child(arg, i);
                            let group = print.is_none() && generated_declaration && groups[i];
                            if group && let Some(position) = &child.position {
                                output.printer_group.push(position.clone());
                            }
                            let optional_bracket = context == InvocationContext::Native
                                && generated.is_some_and(|generated| {
                                    generated.variant() == "present-populated"
                                });
                            stack.push(Action::Text(
                                if optional_bracket { "]" } else { "}" }.into(),
                                origins.clone(),
                            ));
                            if group {
                                stack.push(Action::Text(")".into(), origins.clone()));
                            }
                            stack.push(Action::Visit(child));
                            if group {
                                stack.push(Action::Text("(".into(), origins.clone()));
                            }
                            stack.push(Action::Text(
                                if optional_bracket { "[" } else { "{" }.into(),
                                origins.clone(),
                            ));
                        }
                        stack.push(Action::Text(
                            if context == InvocationContext::Temporary {
                                n.definition(id.clone())
                                    .expect("checked render identity")
                                    .spec()
                                    .temporary_command()
                            } else {
                                n.definition(id.clone())
                                    .expect("checked render identity")
                                    .command()
                                    .into()
                            },
                            origins,
                        ));
                    }
                    ExprDraft::Call {
                        callee: Callee::Definition(id),
                        arguments,
                    } => {
                        let environment = Rc::new(
                            arguments
                                .iter()
                                .enumerate()
                                .map(|(i, arg)| frame.child(arg, i))
                                .collect(),
                        );
                        definition(
                            effective,
                            n,
                            id.clone(),
                            environment,
                            origins,
                            &mut stack,
                            unmarked,
                        );
                    }
                }
            }
        }
    }
    if target == RenderTarget::Unicode {
        complete(&output, owner, case)?;
    }
    Ok(output)
}
pub(super) fn complete(output: &Candidate, owner: RenderOwner, case: &str) -> Result<()> {
    let position = output.source.find("\\Ftoo").or_else(|| {
        output.source.char_indices().find_map(|(index, character)| {
            (character == '#'
                && output.source[..index]
                    .bytes()
                    .rev()
                    .take_while(|byte| *byte == b'\\')
                    .count()
                    % 2
                    == 0)
                .then_some(index)
        })
    });
    if let Some(start) = position {
        let remaining = output.source[start..]
            .chars()
            .take_while(|c| c.is_ascii_alphabetic() || matches!(c, '\\' | '#' | '0'..='9'))
            .collect();
        let origin = output.origins.first().cloned().unwrap_or(NotationOrigin {
            definition: None,
            path: vec![],
        });
        return Err(admission(
            RuleId::M051,
            NotationStage::Names,
            output.site(owner, case),
            NotationFault::IncompleteExpansion { remaining, origin },
        ));
    }
    Ok(())
}
pub(super) fn expression_with_print<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
    print: Option<&[MathPrintEvent]>,
) -> Result<Candidate> {
    expression_with_context(
        effective,
        n,
        expr,
        target,
        owner,
        case,
        print,
        InvocationContext::for_catalogue(n),
    )
}
pub(super) fn temporary_expression_with_print<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
    print: Option<&[MathPrintEvent]>,
) -> Result<Candidate> {
    expression_with_context(
        effective,
        n,
        expr,
        target,
        owner,
        case,
        print,
        InvocationContext::Temporary,
    )
}
#[allow(clippy::too_many_arguments)]
fn expression_with_context<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
    print: Option<&[MathPrintEvent]>,
    invocation: InvocationContext,
) -> Result<Candidate> {
    let mut stack = vec![Action::Visit(Frame {
        expr,
        environment: Rc::new(vec![]),
        definition: None,
        path: vec![],
        origins: vec![],
        position: Some(vec![]),
    })];
    if print.is_some_and(|events| {
        events
            .iter()
            .any(|event| event.path.is_empty() && event.kind == MathPrintKind::InvisibleGroup)
    }) {
        stack.insert(0, Action::Text("}".into(), vec![]));
        stack.push(Action::Text("{".into(), vec![]));
    }
    emit(
        effective,
        n,
        stack,
        target,
        owner,
        case,
        Mode::Expression,
        SpellingMode::Inline,
        print,
        invocation,
    )
}
pub(super) fn temporary_expression<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    owner: RenderOwner,
    case: &str,
) -> Result<Candidate> {
    expression_with_context(
        effective,
        n,
        expr,
        RenderTarget::Macro,
        owner,
        case,
        None,
        InvocationContext::Temporary,
    )
}
pub(super) fn expression<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
) -> Result<Candidate> {
    expression_with_print(effective, n, expr, target, owner, case, None)
}
pub(super) fn display_expression_with_print<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
    print: Option<&[MathPrintEvent]>,
) -> Result<Candidate> {
    display_expression_with_context(
        effective,
        n,
        expr,
        target,
        owner,
        case,
        print,
        InvocationContext::for_catalogue(n),
    )
}
pub(super) fn temporary_display_expression_with_print<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
    print: Option<&[MathPrintEvent]>,
) -> Result<Candidate> {
    display_expression_with_context(
        effective,
        n,
        expr,
        target,
        owner,
        case,
        print,
        InvocationContext::Temporary,
    )
}
#[allow(clippy::too_many_arguments)]
fn display_expression_with_context<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
    expr: &ExprDraft,
    target: RenderTarget,
    owner: RenderOwner,
    case: &str,
    print: Option<&[MathPrintEvent]>,
    invocation: InvocationContext,
) -> Result<Candidate> {
    if has_display_chain(expr) && !first_display_chain(expr) {
        return Err(admission(
            RuleId::M053,
            NotationStage::Ast,
            NotationSite::Expression { path: vec![] },
            NotationFault::DisplayShape,
        ));
    }
    emit(
        effective,
        n,
        vec![Action::Visit(Frame {
            expr,
            environment: Rc::new(vec![]),
            definition: None,
            path: vec![],
            origins: vec![],
            position: Some(vec![]),
        })],
        target,
        owner,
        case,
        Mode::Expression,
        SpellingMode::Display,
        print,
        invocation,
    )
}
fn primitive_call(expr: &ExprDraft, id: ftoo_manifest::PrimitiveId) -> Option<&[ExprDraft]> {
    let ExprDraft::Call {
        callee: Callee::Primitive(actual),
        arguments,
    } = expr
    else {
        return None;
    };
    (*actual == id).then_some(arguments)
}
fn has_display_chain(expr: &ExprDraft) -> bool {
    let mut pending = vec![expr];
    while let Some(node) = pending.pop() {
        if let ExprDraft::Call {
            callee: Callee::Primitive(id),
            arguments,
        } = node
        {
            if matches!(
                id,
                ftoo_manifest::PrimitiveId::Equal
                    | ftoo_manifest::PrimitiveId::Add
                    | ftoo_manifest::PrimitiveId::Subtract
            ) {
                return true;
            }
            pending.extend(arguments);
        } else if let ExprDraft::Call { arguments, .. } = node {
            pending.extend(arguments);
        }
    }
    false
}
fn first_display_chain(expr: &ExprDraft) -> bool {
    use ftoo_manifest::PrimitiveId::{Add, Equal, Subtract, Underbrace};
    let Some(equal) = primitive_call(expr, Equal) else {
        return false;
    };
    if equal.len() != 2 || primitive_call(&equal[0], Underbrace).is_none() {
        return false;
    }
    let Some(add) = primitive_call(&equal[1], Add) else {
        return false;
    };
    if add.len() != 2 || primitive_call(&add[1], Underbrace).is_none() {
        return false;
    }
    let Some(subtract) = primitive_call(&add[0], Subtract) else {
        return false;
    };
    subtract.len() == 2
        && primitive_call(&subtract[0], Underbrace).is_some()
        && primitive_call(&subtract[1], Underbrace).is_some()
        && [&equal[0], &subtract[0], &subtract[1], &add[1]]
            .iter()
            .all(|operand| {
                let arguments = primitive_call(operand, Underbrace).expect("underbrace profile");
                arguments.len() == 2 && !arguments.iter().any(has_display_chain)
            })
}
#[cfg(test)]
pub(super) fn fixture_body<Use>(
    n: &CheckedNotation<'_, '_, Use>,
    body: &ExprDraft,
    arguments: &[ExprDraft],
) -> Result<Candidate> {
    let effective = None;
    let environment = Rc::new(
        arguments
            .iter()
            .enumerate()
            .map(|(i, expr)| Frame {
                expr,
                environment: Rc::new(vec![]),
                definition: None,
                path: vec![
                    NotationPathPart::Field("arguments".into()),
                    NotationPathPart::Argument(i),
                ],
                origins: vec![],
                position: None,
            })
            .collect(),
    );
    emit(
        effective,
        n,
        vec![Action::Visit(Frame {
            expr: body,
            environment,
            definition: Some(DefinitionId::Product),
            path: vec![NotationPathPart::Field("body".into())],
            origins: vec![],
            position: None,
        })],
        RenderTarget::Unicode,
        RenderOwner::Definition(DefinitionId::Product),
        "fixture",
        Mode::Expression,
        SpellingMode::Inline,
        None,
        InvocationContext::for_catalogue(n),
    )
}
pub(super) fn combine(prefix: &str, source: &str, site: NotationSite) -> Result<String> {
    if prefix.len() + source.len() > MAX_NOTATION_OUTPUT_BYTES {
        return Err(admission(
            RuleId::M051,
            NotationStage::Names,
            site,
            NotationFault::NotationLimit {
                resource: NotationResource::OutputBytes,
                limit: MAX_NOTATION_OUTPUT_BYTES,
                actual: MAX_NOTATION_OUTPUT_BYTES + 1,
            },
        ));
    }
    Ok(format!("{prefix}{source}"))
}
fn dependencies(kind: &DefinitionKind) -> BTreeSet<DefinitionId> {
    let mut dependencies = BTreeSet::new();
    let mut stack = match kind {
        DefinitionKind::Alias { target, .. } => {
            dependencies.insert(target.clone());
            vec![]
        }
        DefinitionKind::Canonical { body, .. }
        | DefinitionKind::Constructor { body }
        | DefinitionKind::Inherited { body } => vec![body],
    };
    while let Some(expr) = stack.pop() {
        if let ExprDraft::Call { callee, arguments } = expr {
            if let Callee::Definition(id) = callee {
                dependencies.insert(id.clone());
            }
            stack.extend(arguments);
        }
    }
    dependencies
}
#[allow(clippy::too_many_lines)] // The declaration loop keeps all checked source forms in one order.
pub(super) fn declarations<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
) -> Result<Vec<Declaration>> {
    let mut remaining: Vec<_> = n.definitions().iter().collect();
    remaining.sort_by_key(|d| d.spec().token());
    let mut emitted = BTreeSet::new();
    let mut records = vec![];
    let mut offset = 0;
    while !remaining.is_empty() {
        let i = remaining
            .iter()
            .position(|d| dependencies(d.spec().kind()).is_subset(&emitted))
            .expect("checked acyclic definitions");
        let d = remaining.remove(i);
        let id = d.spec().id();
        let alias;
        let body = match d.spec().kind() {
            DefinitionKind::Alias { target, .. } => {
                alias = ExprDraft::Call {
                    callee: Callee::Definition(target.clone()),
                    arguments: vec![],
                };
                &alias
            }
            DefinitionKind::Canonical { body, .. }
            | DefinitionKind::Constructor { body }
            | DefinitionKind::Inherited { body } => body,
        };
        let field = if matches!(d.spec().kind(), DefinitionKind::Alias { .. }) {
            "target"
        } else {
            "body"
        };
        let inherited = matches!(d.spec().kind(), DefinitionKind::Inherited { .. });
        let mut body = emit(
            effective,
            n,
            vec![Action::Visit(Frame {
                expr: body,
                environment: Rc::new(vec![]),
                definition: Some(id.clone()),
                path: vec![NotationPathPart::Field(field.into())],
                origins: vec![],
                position: None,
            })],
            if inherited && !matches!(&id, DefinitionId::Generated(_)) {
                RenderTarget::Unicode
            } else {
                RenderTarget::Macro
            },
            RenderOwner::Definition(id.clone()),
            "declaration",
            Mode::Declaration,
            SpellingMode::Inline,
            None,
            if matches!(&id, DefinitionId::Generated(_)) {
                InvocationContext::Temporary
            } else {
                InvocationContext::for_catalogue(n)
            },
        )?;
        if marked(effective, n, id.clone()) && !inherited {
            body.source = combine(
                "\\underbrace{",
                &body.source,
                body.site(RenderOwner::Definition(id.clone()), "declaration"),
            )?;
            body.source = combine(
                &body.source,
                "}_{\\text{pending}}",
                body.site(RenderOwner::Definition(id.clone()), "declaration"),
            )?;
        }
        let source = format!(
            "\\newcommand{{{}}}[{}]{{{}}}\n",
            d.spec().temporary_command(),
            d.spec().signature().arity,
            body.source
        );
        if offset + source.len() > MAX_NOTATION_OUTPUT_BYTES {
            return Err(admission(
                RuleId::M051,
                NotationStage::Names,
                rendered_site(
                    RenderOwner::Definition(id),
                    "declaration",
                    &source,
                    body.origins,
                ),
                NotationFault::NotationLimit {
                    resource: NotationResource::OutputBytes,
                    limit: MAX_NOTATION_OUTPUT_BYTES,
                    actual: MAX_NOTATION_OUTPUT_BYTES + 1,
                },
            ));
        }
        let end = offset + source.len();
        records.push(Declaration {
            id: id.clone(),
            command: d.spec().temporary_command(),
            arity: d.spec().signature().arity,
            source,
            range: offset..end,
            inherited,
        });
        offset = end;
        emitted.insert(id);
    }
    Ok(records)
}

pub(super) fn temporary_context<Use>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>>,
    n: &CheckedNotation<'_, '_, Use>,
) -> Result<String> {
    declarations(effective, n)?
        .into_iter()
        .try_fold(String::new(), |context, declaration| {
            combine(
                &context,
                &declaration.source,
                declaration_site(&declaration),
            )
        })
}

fn declaration_site(record: &Declaration) -> NotationSite {
    rendered_site(
        RenderOwner::Definition(record.id.clone()),
        "temporary-declaration",
        &record.source,
        vec![],
    )
}

/// Private explanation mode: expand every project call without status wrappers.
pub(super) fn pending_body<Use>(
    n: &CheckedNotation<'_, '_, Use>,
    id: DefinitionId,
    target: RenderTarget,
) -> Result<Candidate> {
    let effective = None;
    let mut stack = vec![];
    let placeholders: Vec<_> = (0..n
        .definition(id.clone())
        .expect("checked pending identity")
        .spec()
        .signature()
        .arity)
        .map(|_| ExprDraft::Literal { value: "x".into() })
        .collect();
    let environment = Rc::new(
        placeholders
            .iter()
            .map(|expr| Frame {
                expr,
                environment: Rc::new(vec![]),
                definition: None,
                path: vec![],
                origins: vec![],
                position: None,
            })
            .collect(),
    );
    definition(
        effective,
        n,
        id.clone(),
        environment,
        vec![],
        &mut stack,
        true,
    );
    emit(
        effective,
        n,
        stack,
        target,
        RenderOwner::Definition(id),
        "pending-body",
        Mode::PendingBody,
        SpellingMode::Inline,
        None,
        InvocationContext::for_catalogue(n),
    )
}

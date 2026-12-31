use super::Signature;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MathFont {
    Bold,
    SansSerif,
    Calligraphic,
    Blackboard,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperatorLimits {
    Side,
    Display,
}

/// Closed semantic operations. No operation accepts authored renderer text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrimitiveOperation {
    UprightActual,
    UprightAnch,
    UprightAuth,
    UprightAuthor,
    UprightBio,
    UprightBld,
    UprightCap,
    UprightCertificate,
    UprightCol,
    UprightCrit,
    UprightDeep,
    UprightDef,
    UprightDir,
    UprightEff,
    UprightEnemy,
    UprightEnl,
    UprightEv,
    UprightExp,
    UprightFab,
    UprightFact,
    UprightFund,
    UprightHon,
    UprightId,
    UprightIm,
    UprightInfo,
    UprightInt,
    UprightLoop,
    UprightMaint,
    UprightNar,
    UprightNull,
    UprightOp,
    UprightPool,
    UprightRate,
    UprightRdr,
    UprightRec,
    UprightRelease,
    UprightRep,
    UprightRes,
    UprightRight,
    UprightRot,
    UprightSelf,
    UprightSev,
    UprightSn,
    UprightSpan,
    UprightStock,
    UprightTremor,
    UprightVel,
    UprightVer,
    UprightWedge,
    OperatorUpperIm,
    OperatorRealPart,
    OperatorVar,
    OperatorCol,
    OperatorColour,
    OperatorLowerIm,
    OperatorIntegrity,
    OperatorReport,
    OperatorSign,
    OperatorStake,
    OperatorSupp,
    OperatorReach,
    OperatorInfo,
    OperatorVerdict,
    OperatorDiag,
    OperatorRank,
    OperatorArgMax,
    OperatorArgMin,
    Bold,
    SansSerif,
    Blackboard,

    CapitalDelta,
    CapitalPhi,
    CapitalPi,
    CapitalSigma,
    Angle,
    Asterisk,
    Bullet,
    Delta,
    Dots,
    Ell,
    Infinity,
    Kappa,
    Partial,
    Pi,
    Psi,
    Rho,
    Star,
    VariantPi,
    MediumBlackSquare,
    ArcTan,
    Cos,
    Kernel,
    Maximum,
    Minimum,
    Limit,
    Integral,
    Sin,
    Sum,
    BigDirectSum,
    LongDoubleArrow,
    LongImplies,
    Implies,
    Approximate,
    Equivalent,
    GreaterEqual,
    Less,
    Greater,
    MuchGreater,
    Iff,
    Member,
    LeftArrow,
    DoubleArrow,
    LessSimilar,
    MuchLess,
    LongMapsTo,
    MapsTo,
    NotEqual,
    NotMember,
    Parallel,
    Perpendicular,
    Proportional,
    Similar,
    StrictSubset,
    StrictSuperset,
    RightArrow,
    Wedge,
    PlusMinus,
    Root,
    Comma,
    Bar,
    Hat,
    Overline,
    WideHat,
    WideTilde,
    SquareRoot,
    PlusMinusPrefix,
    Braces,
    Absolute,
    Norm,
    AngleBrackets,

    Alpha,
    Beta,
    Fraction,
    Subscript,
    Superscript,
    Add,
    Equal,
    Negate,
    Multiply,
    Juxtapose,
    Parentheses,
    Dimension,
    Omega,
    Calligraphic,
    UprightVir,
    UprightS,
    Dot,
    Sigma,
    Gamma,
    Times,
    Subtract,
    TightJoin,
    Underbrace,
    UprightNet,
    CapitalOmega,
    CapitalXi,
    Chi,
    Eta,
    Lambda,
    Mu,
    Phi,
    Tau,
    Theta,
    VariantEpsilon,
    Zeta,
    Nabla,
    LessEqual,
    NumberSign,
    Nu,
    VariantRho,
    UprightK,
    UprightLowerA,
    Slash,
    PlusMark,
    MinusMark,
    PerpendicularMark,
    CenteredDotMark,
    ForAll,
    Exists,
    PrimeMark,
    AsteriskMark,
    ParallelMark,
    Restriction,
    Condition,
    EmptyIndex,
}
impl PrimitiveOperation {
    /// Operations whose nullary spelling is an independent mathematical symbol.
    #[must_use]
    pub const fn is_symbol(self) -> bool {
        matches!(
            self,
            Self::Alpha
                | Self::Beta
                | Self::Omega
                | Self::Sigma
                | Self::Gamma
                | Self::CapitalOmega
                | Self::CapitalXi
                | Self::Chi
                | Self::Eta
                | Self::Lambda
                | Self::Mu
                | Self::Phi
                | Self::Tau
                | Self::Theta
                | Self::VariantEpsilon
                | Self::Zeta
                | Self::Nabla
                | Self::NumberSign
                | Self::Nu
                | Self::VariantRho
                | Self::ForAll
                | Self::Exists
                | Self::CapitalDelta
                | Self::CapitalPhi
                | Self::CapitalPi
                | Self::CapitalSigma
                | Self::Angle
                | Self::Asterisk
                | Self::Bullet
                | Self::Delta
                | Self::Dots
                | Self::Ell
                | Self::Infinity
                | Self::Kappa
                | Self::Partial
                | Self::Pi
                | Self::Psi
                | Self::Rho
                | Self::Star
                | Self::VariantPi
                | Self::MediumBlackSquare
        )
    }
    /// Closed host control tokens used by the renderer and the future shared
    /// mathematics lexer. Grouping punctuation is supplied by the typed writer.
    #[must_use]
    #[allow(clippy::too_many_lines, clippy::match_same_arms)]
    pub const fn host_tokens(self) -> &'static [&'static str] {
        match self {
            Self::PrimeMark => &["\\prime"],
            Self::AsteriskMark => &["\\ast"],
            Self::ParallelMark => &["\\parallel"],
            Self::Restriction => &["\\big"],
            Self::Condition => &[":"],
            Self::EmptyIndex => &["\\mathord"],

            Self::UprightActual => &["\\mathrm"],
            Self::UprightAnch => &["\\mathrm"],
            Self::UprightAuth => &["\\mathrm"],
            Self::UprightAuthor => &["\\mathrm"],
            Self::UprightBio => &["\\mathrm"],
            Self::UprightBld => &["\\mathrm"],
            Self::UprightCap => &["\\mathrm"],
            Self::UprightCertificate => &["\\mathrm"],
            Self::UprightCol => &["\\mathrm"],
            Self::UprightCrit => &["\\mathrm"],
            Self::UprightDeep => &["\\mathrm"],
            Self::UprightDef => &["\\mathrm"],
            Self::UprightDir => &["\\mathrm"],
            Self::UprightEff => &["\\mathrm"],
            Self::UprightEnemy => &["\\mathrm"],
            Self::UprightEnl => &["\\mathrm"],
            Self::UprightEv => &["\\mathrm"],
            Self::UprightExp => &["\\mathrm"],
            Self::UprightFab => &["\\mathrm"],
            Self::UprightFact => &["\\mathrm"],
            Self::UprightFund => &["\\mathrm"],
            Self::UprightHon => &["\\mathrm"],
            Self::UprightId => &["\\mathrm"],
            Self::UprightIm => &["\\mathrm"],
            Self::UprightInfo => &["\\mathrm"],
            Self::UprightInt => &["\\mathrm"],
            Self::UprightLoop => &["\\mathrm"],
            Self::UprightMaint => &["\\mathrm"],
            Self::UprightNar => &["\\mathrm"],
            Self::UprightNull => &["\\mathrm"],
            Self::UprightOp => &["\\mathrm"],
            Self::UprightPool => &["\\mathrm"],
            Self::UprightRate => &["\\mathrm"],
            Self::UprightRdr => &["\\mathrm"],
            Self::UprightRec => &["\\mathrm"],
            Self::UprightRelease => &["\\mathrm"],
            Self::UprightRep => &["\\mathrm"],
            Self::UprightRes => &["\\mathrm"],
            Self::UprightRight => &["\\mathrm"],
            Self::UprightRot => &["\\mathrm"],
            Self::UprightSelf => &["\\mathrm"],
            Self::UprightSev => &["\\mathrm"],
            Self::UprightSn => &["\\mathrm"],
            Self::UprightSpan => &["\\mathrm"],
            Self::UprightStock => &["\\mathrm"],
            Self::UprightTremor => &["\\mathrm"],
            Self::UprightVel => &["\\mathrm"],
            Self::UprightVer => &["\\mathrm"],
            Self::UprightWedge => &["\\mathrm"],
            Self::OperatorUpperIm => &["\\operatorname"],
            Self::OperatorRealPart => &["\\operatorname"],
            Self::OperatorVar => &["\\operatorname"],
            Self::OperatorCol => &["\\operatorname"],
            Self::OperatorColour => &["\\operatorname"],
            Self::OperatorLowerIm => &["\\operatorname"],
            Self::OperatorIntegrity => &["\\operatorname"],
            Self::OperatorReport => &["\\operatorname"],
            Self::OperatorSign => &["\\operatorname"],
            Self::OperatorStake => &["\\operatorname"],
            Self::OperatorSupp => &["\\operatorname"],
            Self::OperatorReach => &["\\operatorname"],
            Self::OperatorInfo => &["\\operatorname"],
            Self::OperatorVerdict => &["\\operatorname"],
            Self::OperatorDiag => &["\\operatorname"],
            Self::OperatorRank => &["\\operatorname"],
            Self::OperatorArgMax => &["\\operatorname"],
            Self::OperatorArgMin => &["\\operatorname"],
            Self::Bold => &["\\mathbf"],
            Self::SansSerif => &["\\mathsf"],
            Self::Blackboard => &["\\symbb"],
            Self::CapitalDelta => &["\\Delta"],
            Self::CapitalPhi => &["\\Phi"],
            Self::CapitalPi => &["\\Pi"],
            Self::CapitalSigma => &["\\Sigma"],
            Self::Angle => &["\\angle"],
            Self::Asterisk => &["\\ast"],
            Self::Bullet => &["\\bullet"],
            Self::Delta => &["\\delta"],
            Self::Dots => &["\\dots"],
            Self::Ell => &["\\ell"],
            Self::Infinity => &["\\infty"],
            Self::Kappa => &["\\kappa"],
            Self::Partial => &["\\partial"],
            Self::Pi => &["\\pi"],
            Self::Psi => &["\\psi"],
            Self::Rho => &["\\rho"],
            Self::Star => &["\\star"],
            Self::VariantPi => &["\\varpi"],
            Self::MediumBlackSquare => &["\\blacksquare", "\\mdlgblksquare"],
            Self::ArcTan => &["\\arctan"],
            Self::Cos => &["\\cos"],
            Self::Kernel => &["\\ker"],
            Self::Maximum => &["\\max"],
            Self::Minimum => &["\\min"],
            Self::Limit => &["\\lim"],
            Self::Integral => &["\\int"],
            Self::Sin => &["\\sin"],
            Self::Sum => &["\\sum"],
            Self::BigDirectSum => &["\\bigoplus"],
            Self::LongDoubleArrow => &["\\Longleftrightarrow"],
            Self::LongImplies => &["\\Longrightarrow"],
            Self::Implies => &["\\Rightarrow"],
            Self::Approximate => &["\\approx"],
            Self::Equivalent => &["\\equiv"],
            Self::GreaterEqual => &["\\ge"],
            Self::Less => &["<"],
            Self::Greater => &[">"],
            Self::MuchGreater => &["\\gg"],
            Self::Iff => &["\\iff"],
            Self::Member => &["\\in"],
            Self::LeftArrow => &["\\leftarrow"],
            Self::DoubleArrow => &["\\leftrightarrow"],
            Self::LessSimilar => &["\\lesssim"],
            Self::MuchLess => &["\\ll"],
            Self::LongMapsTo => &["\\longmapsto"],
            Self::MapsTo => &["\\mapsto"],
            Self::NotEqual => &["\\ne", "\\neq"],
            Self::NotMember => &["\\notin"],
            Self::Parallel => &["\\parallel"],
            Self::Perpendicular | Self::PerpendicularMark => &["\\perp"],
            Self::Proportional => &["\\propto"],
            Self::Similar => &["\\sim"],
            Self::StrictSubset => &["\\subsetneq"],
            Self::StrictSuperset => &["\\supsetneq"],
            Self::RightArrow => &["\\to", "\\rightarrow"],
            Self::Wedge => &["\\wedge"],
            Self::PlusMinus | Self::PlusMinusPrefix => &["\\pm"],
            Self::Bar => &["\\bar"],
            Self::Hat => &["\\hat"],
            Self::Overline => &["\\overline"],
            Self::WideHat => &["\\widehat"],
            Self::WideTilde => &["\\widetilde"],
            Self::SquareRoot | Self::Root => &["\\sqrt"],

            Self::Alpha => &["\\alpha"],
            Self::Beta => &["\\beta"],
            Self::Omega => &["\\omega"],
            Self::Calligraphic => &["\\symcal"],
            Self::UprightVir
            | Self::UprightS
            | Self::UprightNet
            | Self::UprightK
            | Self::UprightLowerA => &["\\mathrm"],
            Self::Dot => &["\\dot"],
            Self::Sigma => &["\\sigma"],
            Self::Gamma => &["\\gamma"],
            Self::Times => &["\\times"],
            Self::Underbrace => &["\\underbrace"],
            Self::CapitalOmega => &["\\Omega"],
            Self::CapitalXi => &["\\Xi"],
            Self::Chi => &["\\chi"],
            Self::Eta => &["\\eta"],
            Self::Lambda => &["\\lambda"],
            Self::Mu => &["\\mu"],
            Self::Phi => &["\\phi"],
            Self::Tau => &["\\tau"],
            Self::Theta => &["\\theta"],
            Self::VariantEpsilon => &["\\varepsilon"],
            Self::Zeta => &["\\zeta"],
            Self::Nabla => &["\\nabla"],
            Self::LessEqual => &["\\le"],
            Self::NumberSign => &["\\#"],
            Self::Nu => &["\\nu"],
            Self::VariantRho => &["\\varrho"],
            Self::ForAll => &["\\forall"],
            Self::Exists => &["\\exists"],
            Self::Fraction => &["\\frac"],
            Self::Multiply | Self::CenteredDotMark => &["\\cdot"],
            Self::Juxtapose => &["\\,"],
            Self::Subtract
            | Self::TightJoin
            | Self::Subscript
            | Self::Superscript
            | Self::Add
            | Self::Equal
            | Self::Negate
            | Self::Parentheses
            | Self::Dimension
            | Self::Slash
            | Self::PlusMark
            | Self::MinusMark
            | Self::Braces
            | Self::Absolute
            | Self::Norm
            | Self::AngleBrackets
            | Self::Comma => &[],
        }
    }
    /// Preferred Unicode spelling where the operation has a single scalar.
    #[must_use]
    #[allow(clippy::too_many_lines, clippy::match_same_arms)]
    pub const fn unicode_scalar(self) -> Option<&'static str> {
        match self {
            Self::PrimeMark
            | Self::AsteriskMark
            | Self::ParallelMark
            | Self::Restriction
            | Self::Condition
            | Self::EmptyIndex => None,

            Self::UprightActual
            | Self::UprightAnch
            | Self::UprightAuth
            | Self::UprightAuthor
            | Self::UprightBio
            | Self::UprightBld
            | Self::UprightCap
            | Self::UprightCertificate
            | Self::UprightCol
            | Self::UprightCrit
            | Self::UprightDeep
            | Self::UprightDef
            | Self::UprightDir
            | Self::UprightEff
            | Self::UprightEnemy
            | Self::UprightEnl
            | Self::UprightEv
            | Self::UprightExp
            | Self::UprightFab
            | Self::UprightFact
            | Self::UprightFund
            | Self::UprightHon
            | Self::UprightId
            | Self::UprightIm
            | Self::UprightInfo
            | Self::UprightInt
            | Self::UprightLoop
            | Self::UprightMaint
            | Self::UprightNar
            | Self::UprightNull
            | Self::UprightOp
            | Self::UprightPool
            | Self::UprightRate
            | Self::UprightRdr
            | Self::UprightRec
            | Self::UprightRelease
            | Self::UprightRep
            | Self::UprightRes
            | Self::UprightRight
            | Self::UprightRot
            | Self::UprightSelf
            | Self::UprightSev
            | Self::UprightSn
            | Self::UprightSpan
            | Self::UprightStock
            | Self::UprightTremor
            | Self::UprightVel
            | Self::UprightVer
            | Self::UprightWedge
            | Self::OperatorUpperIm
            | Self::OperatorRealPart
            | Self::OperatorVar
            | Self::OperatorCol
            | Self::OperatorColour
            | Self::OperatorLowerIm
            | Self::OperatorIntegrity
            | Self::OperatorReport
            | Self::OperatorSign
            | Self::OperatorStake
            | Self::OperatorSupp
            | Self::OperatorReach
            | Self::OperatorInfo
            | Self::OperatorVerdict
            | Self::OperatorDiag
            | Self::OperatorRank
            | Self::OperatorArgMax
            | Self::OperatorArgMin
            | Self::Bold
            | Self::SansSerif
            | Self::Blackboard => None,
            Self::CapitalDelta => Some("Δ"),
            Self::CapitalPhi => Some("Φ"),
            Self::CapitalPi => Some("Π"),
            Self::CapitalSigma => Some("Σ"),
            Self::Angle => Some("∠"),
            Self::Asterisk => Some("∗"),
            Self::Bullet => Some("∙"),
            Self::Delta => Some("δ"),
            Self::Dots => Some("…"),
            Self::Ell => Some("ℓ"),
            Self::Infinity => Some("∞"),
            Self::Kappa => Some("κ"),
            Self::Partial => Some("∂"),
            Self::Pi => Some("π"),
            Self::Psi => Some("ψ"),
            Self::Rho => Some("ρ"),
            Self::VariantPi => Some("ϖ"),
            Self::LongDoubleArrow | Self::Iff => Some("⟺"),
            Self::LongImplies => Some("⟹"),
            Self::Implies => Some("⇒"),
            Self::Approximate => Some("≈"),
            Self::Equivalent => Some("≡"),
            Self::GreaterEqual => Some("≥"),
            Self::Less => Some("<"),
            Self::Greater => Some(">"),
            Self::MuchGreater => Some("≫"),
            Self::Member => Some("∈"),
            Self::LeftArrow => Some("←"),
            Self::DoubleArrow => Some("↔"),
            Self::LessSimilar => Some("≲"),
            Self::MuchLess => Some("≪"),
            Self::LongMapsTo => Some("⟼"),
            Self::MapsTo => Some("↦"),
            Self::NotEqual => Some("≠"),
            Self::NotMember => Some("∉"),
            Self::Proportional => Some("∝"),
            Self::Similar => Some("∼"),
            Self::StrictSubset => Some("⊊"),
            Self::StrictSuperset => Some("⊋"),
            Self::RightArrow => Some("→"),
            Self::Wedge => Some("∧"),
            Self::PlusMinus => Some("±"),

            Self::Alpha => Some("α"),
            Self::Beta => Some("β"),
            Self::Omega => Some("ω"),
            Self::Negate => Some("−"),
            Self::Multiply => Some("⋅"),
            Self::Sigma => Some("σ"),
            Self::Gamma => Some("γ"),
            Self::Times => Some("×"),
            Self::CapitalOmega => Some("Ω"),
            Self::CapitalXi => Some("Ξ"),
            Self::Chi => Some("χ"),
            Self::Eta => Some("η"),
            Self::Lambda => Some("λ"),
            Self::Mu => Some("μ"),
            Self::Phi => Some("ϕ"),
            Self::Tau => Some("τ"),
            Self::Theta => Some("θ"),
            Self::VariantEpsilon => Some("ε"),
            Self::Zeta => Some("ζ"),
            Self::Nabla => Some("∇"),
            Self::LessEqual => Some("≤"),
            Self::Nu => Some("ν"),
            Self::VariantRho => Some("ϱ"),
            Self::ForAll => Some("∀"),
            Self::Exists => Some("∃"),
            Self::Fraction
            | Self::Calligraphic
            | Self::UprightVir
            | Self::UprightS
            | Self::Subscript
            | Self::Superscript
            | Self::Add
            | Self::Equal
            | Self::Juxtapose
            | Self::Parentheses
            | Self::Dimension
            | Self::Dot
            | Self::Subtract
            | Self::TightJoin
            | Self::Underbrace
            | Self::UprightNet
            | Self::NumberSign
            | Self::UprightK
            | Self::UprightLowerA
            | Self::Slash
            | Self::PlusMark
            | Self::MinusMark
            | Self::PerpendicularMark
            | Self::CenteredDotMark
            | Self::MediumBlackSquare
            | Self::Star
            | Self::Parallel
            | Self::Perpendicular
            | Self::ArcTan
            | Self::Cos
            | Self::Kernel
            | Self::Maximum
            | Self::Minimum
            | Self::Limit
            | Self::Integral
            | Self::Sin
            | Self::Sum
            | Self::BigDirectSum
            | Self::Root
            | Self::Comma
            | Self::Bar
            | Self::Hat
            | Self::Overline
            | Self::WideHat
            | Self::WideTilde
            | Self::SquareRoot
            | Self::PlusMinusPrefix
            | Self::Braces
            | Self::Absolute
            | Self::Norm
            | Self::AngleBrackets => None,
        }
    }
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub const fn arity(self) -> u8 {
        match self {
            Self::PrimeMark
            | Self::AsteriskMark
            | Self::ParallelMark
            | Self::EmptyIndex
            | Self::UprightActual
            | Self::UprightAnch
            | Self::UprightAuth
            | Self::UprightAuthor
            | Self::UprightBio
            | Self::UprightBld
            | Self::UprightCap
            | Self::UprightCertificate
            | Self::UprightCol
            | Self::UprightCrit
            | Self::UprightDeep
            | Self::UprightDef
            | Self::UprightDir
            | Self::UprightEff
            | Self::UprightEnemy
            | Self::UprightEnl
            | Self::UprightEv
            | Self::UprightExp
            | Self::UprightFab
            | Self::UprightFact
            | Self::UprightFund
            | Self::UprightHon
            | Self::UprightId
            | Self::UprightIm
            | Self::UprightInfo
            | Self::UprightInt
            | Self::UprightLoop
            | Self::UprightMaint
            | Self::UprightNar
            | Self::UprightNull
            | Self::UprightOp
            | Self::UprightPool
            | Self::UprightRate
            | Self::UprightRdr
            | Self::UprightRec
            | Self::UprightRelease
            | Self::UprightRep
            | Self::UprightRes
            | Self::UprightRight
            | Self::UprightRot
            | Self::UprightSelf
            | Self::UprightSev
            | Self::UprightSn
            | Self::UprightSpan
            | Self::UprightStock
            | Self::UprightTremor
            | Self::UprightVel
            | Self::UprightVer
            | Self::UprightWedge
            | Self::OperatorUpperIm
            | Self::OperatorRealPart
            | Self::OperatorVar
            | Self::OperatorCol
            | Self::OperatorColour
            | Self::OperatorLowerIm
            | Self::OperatorIntegrity
            | Self::OperatorReport
            | Self::OperatorSign
            | Self::OperatorStake
            | Self::OperatorSupp
            | Self::OperatorReach
            | Self::OperatorInfo
            | Self::OperatorVerdict
            | Self::OperatorDiag
            | Self::OperatorRank
            | Self::OperatorArgMax
            | Self::OperatorArgMin
            | Self::Alpha
            | Self::Beta
            | Self::Omega
            | Self::UprightVir
            | Self::UprightS
            | Self::Sigma
            | Self::Gamma
            | Self::UprightNet
            | Self::CapitalOmega
            | Self::CapitalXi
            | Self::Chi
            | Self::Eta
            | Self::Lambda
            | Self::Mu
            | Self::Phi
            | Self::Tau
            | Self::Theta
            | Self::VariantEpsilon
            | Self::Zeta
            | Self::Nabla
            | Self::NumberSign
            | Self::Nu
            | Self::VariantRho
            | Self::UprightK
            | Self::UprightLowerA
            | Self::PlusMark
            | Self::MinusMark
            | Self::PerpendicularMark
            | Self::CenteredDotMark
            | Self::ForAll
            | Self::Exists
            | Self::CapitalDelta
            | Self::CapitalPhi
            | Self::CapitalPi
            | Self::CapitalSigma
            | Self::Angle
            | Self::Asterisk
            | Self::Bullet
            | Self::Delta
            | Self::Dots
            | Self::Ell
            | Self::Infinity
            | Self::Kappa
            | Self::Partial
            | Self::Pi
            | Self::Psi
            | Self::Rho
            | Self::Star
            | Self::VariantPi
            | Self::MediumBlackSquare
            | Self::ArcTan
            | Self::Cos
            | Self::Kernel
            | Self::Maximum
            | Self::Minimum
            | Self::Limit
            | Self::Integral
            | Self::Sin
            | Self::Sum
            | Self::BigDirectSum => 0,
            Self::Bold
            | Self::SansSerif
            | Self::Blackboard
            | Self::Calligraphic
            | Self::Negate
            | Self::Parentheses
            | Self::Dimension
            | Self::Dot
            | Self::Bar
            | Self::Hat
            | Self::Overline
            | Self::WideHat
            | Self::WideTilde
            | Self::SquareRoot
            | Self::PlusMinusPrefix
            | Self::Braces
            | Self::Absolute
            | Self::Norm
            | Self::AngleBrackets => 1,

            Self::Restriction
            | Self::Condition
            | Self::Fraction
            | Self::Subscript
            | Self::Superscript
            | Self::Add
            | Self::Equal
            | Self::Multiply
            | Self::Juxtapose
            | Self::Times
            | Self::Subtract
            | Self::TightJoin
            | Self::Underbrace
            | Self::LessEqual
            | Self::Slash
            | Self::LongDoubleArrow
            | Self::LongImplies
            | Self::Implies
            | Self::Approximate
            | Self::Equivalent
            | Self::GreaterEqual
            | Self::Less
            | Self::Greater
            | Self::MuchGreater
            | Self::Iff
            | Self::Member
            | Self::LeftArrow
            | Self::DoubleArrow
            | Self::LessSimilar
            | Self::MuchLess
            | Self::LongMapsTo
            | Self::MapsTo
            | Self::NotEqual
            | Self::NotMember
            | Self::Parallel
            | Self::Perpendicular
            | Self::Proportional
            | Self::Similar
            | Self::StrictSubset
            | Self::StrictSuperset
            | Self::RightArrow
            | Self::Wedge
            | Self::PlusMinus
            | Self::Root
            | Self::Comma => 2,
        }
    }
    #[must_use]
    pub const fn font_role(self) -> Option<MathFont> {
        match self {
            Self::Bold => Some(MathFont::Bold),
            Self::SansSerif => Some(MathFont::SansSerif),
            Self::Calligraphic => Some(MathFont::Calligraphic),
            Self::Blackboard => Some(MathFont::Blackboard),
            _ => None,
        }
    }
    #[must_use]
    pub const fn operator_limits(self) -> Option<OperatorLimits> {
        match self {
            Self::OperatorArgMax | Self::OperatorArgMin => Some(OperatorLimits::Display),
            Self::OperatorUpperIm
            | Self::OperatorRealPart
            | Self::OperatorVar
            | Self::OperatorCol
            | Self::OperatorColour
            | Self::OperatorLowerIm
            | Self::OperatorIntegrity
            | Self::OperatorReport
            | Self::OperatorSign
            | Self::OperatorStake
            | Self::OperatorSupp
            | Self::OperatorReach
            | Self::OperatorInfo
            | Self::OperatorVerdict
            | Self::OperatorDiag
            | Self::OperatorRank => Some(OperatorLimits::Side),
            _ => None,
        }
    }
    #[must_use]
    #[allow(clippy::match_same_arms)]
    pub const fn word_spelling(self) -> Option<&'static str> {
        match self {
            Self::UprightActual => Some("actual"),
            Self::UprightAnch => Some("anch"),
            Self::UprightAuth => Some("auth"),
            Self::UprightAuthor => Some("author"),
            Self::UprightBio => Some("bio"),
            Self::UprightBld => Some("bld"),
            Self::UprightCap => Some("cap"),
            Self::UprightCertificate => Some("certificate"),
            Self::UprightCol => Some("col"),
            Self::UprightCrit => Some("crit"),
            Self::UprightDeep => Some("deep"),
            Self::UprightDef => Some("def"),
            Self::UprightDir => Some("dir"),
            Self::UprightEff => Some("eff"),
            Self::UprightEnemy => Some("enemy"),
            Self::UprightEnl => Some("enl"),
            Self::UprightEv => Some("ev"),
            Self::UprightExp => Some("exp"),
            Self::UprightFab => Some("fab"),
            Self::UprightFact => Some("fact"),
            Self::UprightFund => Some("fund"),
            Self::UprightHon => Some("hon"),
            Self::UprightId => Some("id"),
            Self::UprightIm => Some("im"),
            Self::UprightInfo => Some("info"),
            Self::UprightInt => Some("int"),
            Self::UprightLoop => Some("loop"),
            Self::UprightMaint => Some("maint"),
            Self::UprightNar => Some("nar"),
            Self::UprightNet => Some("net"),
            Self::UprightNull => Some("null"),
            Self::UprightOp => Some("op"),
            Self::UprightPool => Some("pool"),
            Self::UprightRate => Some("rate"),
            Self::UprightRdr => Some("rdr"),
            Self::UprightRec => Some("rec"),
            Self::UprightRelease => Some("release"),
            Self::UprightRep => Some("rep"),
            Self::UprightRes => Some("res"),
            Self::UprightRight => Some("right"),
            Self::UprightRot => Some("rot"),
            Self::UprightSelf => Some("self"),
            Self::UprightSev => Some("sev"),
            Self::UprightSn => Some("sn"),
            Self::UprightSpan => Some("span"),
            Self::UprightStock => Some("stock"),
            Self::UprightTremor => Some("tremor"),
            Self::UprightVel => Some("vel"),
            Self::UprightVer => Some("ver"),
            Self::UprightVir => Some("vir"),
            Self::UprightWedge => Some("wedge"),
            Self::OperatorUpperIm => Some("Im"),
            Self::OperatorRealPart => Some("Re"),
            Self::OperatorVar => Some("Var"),
            Self::OperatorCol => Some("col"),
            Self::OperatorColour => Some("colour"),
            Self::OperatorLowerIm => Some("im"),
            Self::OperatorIntegrity => Some("integrity"),
            Self::OperatorReport => Some("report"),
            Self::OperatorSign => Some("sign"),
            Self::OperatorStake => Some("stake"),
            Self::OperatorSupp => Some("supp"),
            Self::OperatorReach => Some("reach"),
            Self::OperatorInfo => Some("info"),
            Self::OperatorVerdict => Some("verdict"),
            Self::OperatorDiag => Some("diag"),
            Self::OperatorRank => Some("rank"),
            Self::OperatorArgMax => Some("arg\\,max"),
            Self::OperatorArgMin => Some("arg\\,min"),
            Self::UprightS => Some("S"),
            Self::UprightK => Some("K"),
            Self::UprightLowerA => Some("a"),
            _ => None,
        }
    }
}

/// Strings cannot extend the primitive vocabulary.
/// ```compile_fail,E0599
/// let id = ftoo_manifest::PrimitiveId::Raw;
/// ```
/// ```compile_fail,E0308
/// let id: ftoo_manifest::PrimitiveId = "alpha";
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PrimitiveId {
    UprightActual,
    UprightAnch,
    UprightAuth,
    UprightAuthor,
    UprightBio,
    UprightBld,
    UprightCap,
    UprightCertificate,
    UprightCol,
    UprightCrit,
    UprightDeep,
    UprightDef,
    UprightDir,
    UprightEff,
    UprightEnemy,
    UprightEnl,
    UprightEv,
    UprightExp,
    UprightFab,
    UprightFact,
    UprightFund,
    UprightHon,
    UprightId,
    UprightIm,
    UprightInfo,
    UprightInt,
    UprightLoop,
    UprightMaint,
    UprightNar,
    UprightNull,
    UprightOp,
    UprightPool,
    UprightRate,
    UprightRdr,
    UprightRec,
    UprightRelease,
    UprightRep,
    UprightRes,
    UprightRight,
    UprightRot,
    UprightSelf,
    UprightSev,
    UprightSn,
    UprightSpan,
    UprightStock,
    UprightTremor,
    UprightVel,
    UprightVer,
    UprightWedge,
    OperatorUpperIm,
    OperatorRealPart,
    OperatorVar,
    OperatorCol,
    OperatorColour,
    OperatorLowerIm,
    OperatorIntegrity,
    OperatorReport,
    OperatorSign,
    OperatorStake,
    OperatorSupp,
    OperatorReach,
    OperatorInfo,
    OperatorVerdict,
    OperatorDiag,
    OperatorRank,
    OperatorArgMax,
    OperatorArgMin,
    Bold,
    SansSerif,
    Blackboard,

    CapitalDelta,
    CapitalPhi,
    CapitalPi,
    CapitalSigma,
    Angle,
    Asterisk,
    Bullet,
    Delta,
    Dots,
    Ell,
    Infinity,
    Kappa,
    Partial,
    Pi,
    Psi,
    Rho,
    Star,
    VariantPi,
    MediumBlackSquare,
    ArcTan,
    Cos,
    Kernel,
    Maximum,
    Minimum,
    Limit,
    Integral,
    Sin,
    Sum,
    BigDirectSum,
    LongDoubleArrow,
    LongImplies,
    Implies,
    Approximate,
    Equivalent,
    GreaterEqual,
    Less,
    Greater,
    MuchGreater,
    Iff,
    Member,
    LeftArrow,
    DoubleArrow,
    LessSimilar,
    MuchLess,
    LongMapsTo,
    MapsTo,
    NotEqual,
    NotMember,
    Parallel,
    Perpendicular,
    Proportional,
    Similar,
    StrictSubset,
    StrictSuperset,
    RightArrow,
    Wedge,
    PlusMinus,
    Root,
    Comma,
    Bar,
    Hat,
    Overline,
    WideHat,
    WideTilde,
    SquareRoot,
    PlusMinusPrefix,
    Braces,
    Absolute,
    Norm,
    AngleBrackets,

    Alpha,
    Beta,
    Fraction,
    Subscript,
    Superscript,
    Add,
    Equal,
    Negate,
    Multiply,
    Juxtapose,
    Parentheses,
    Dimension,
    Omega,
    Calligraphic,
    UprightVir,
    UprightS,
    Dot,
    Sigma,
    Gamma,
    Times,
    Subtract,
    TightJoin,
    Underbrace,
    UprightNet,
    CapitalOmega,
    CapitalXi,
    Chi,
    Eta,
    Lambda,
    Mu,
    Phi,
    Tau,
    Theta,
    VariantEpsilon,
    Zeta,
    Nabla,
    LessEqual,
    NumberSign,
    Nu,
    VariantRho,
    UprightK,
    UprightLowerA,
    Slash,
    PlusMark,
    MinusMark,
    PerpendicularMark,
    CenteredDotMark,
    ForAll,
    Exists,
    PrimeMark,
    AsteriskMark,
    ParallelMark,
    Restriction,
    Condition,
    EmptyIndex,
}
impl PrimitiveId {
    pub const ALL: [Self; 195] = [
        Self::Alpha,
        Self::Beta,
        Self::Fraction,
        Self::Subscript,
        Self::Superscript,
        Self::Add,
        Self::Equal,
        Self::Negate,
        Self::Multiply,
        Self::Juxtapose,
        Self::Parentheses,
        Self::Dimension,
        Self::Omega,
        Self::Calligraphic,
        Self::UprightVir,
        Self::UprightS,
        Self::Dot,
        Self::Sigma,
        Self::Gamma,
        Self::Times,
        Self::Subtract,
        Self::TightJoin,
        Self::Underbrace,
        Self::UprightNet,
        Self::CapitalOmega,
        Self::CapitalXi,
        Self::Chi,
        Self::Eta,
        Self::Lambda,
        Self::Mu,
        Self::Phi,
        Self::Tau,
        Self::Theta,
        Self::VariantEpsilon,
        Self::Zeta,
        Self::Nabla,
        Self::LessEqual,
        Self::NumberSign,
        Self::Nu,
        Self::VariantRho,
        Self::UprightK,
        Self::UprightLowerA,
        Self::Slash,
        Self::PlusMark,
        Self::MinusMark,
        Self::PerpendicularMark,
        Self::CenteredDotMark,
        Self::ForAll,
        Self::Exists,
        Self::CapitalDelta,
        Self::CapitalPhi,
        Self::CapitalPi,
        Self::CapitalSigma,
        Self::Angle,
        Self::Asterisk,
        Self::Bullet,
        Self::Delta,
        Self::Dots,
        Self::Ell,
        Self::Infinity,
        Self::Kappa,
        Self::Partial,
        Self::Pi,
        Self::Psi,
        Self::Rho,
        Self::Star,
        Self::VariantPi,
        Self::MediumBlackSquare,
        Self::ArcTan,
        Self::Cos,
        Self::Kernel,
        Self::Maximum,
        Self::Minimum,
        Self::Limit,
        Self::Integral,
        Self::Sin,
        Self::Sum,
        Self::BigDirectSum,
        Self::LongDoubleArrow,
        Self::LongImplies,
        Self::Implies,
        Self::Approximate,
        Self::Equivalent,
        Self::GreaterEqual,
        Self::Less,
        Self::Greater,
        Self::MuchGreater,
        Self::Iff,
        Self::Member,
        Self::LeftArrow,
        Self::DoubleArrow,
        Self::LessSimilar,
        Self::MuchLess,
        Self::LongMapsTo,
        Self::MapsTo,
        Self::NotEqual,
        Self::NotMember,
        Self::Parallel,
        Self::Perpendicular,
        Self::Proportional,
        Self::Similar,
        Self::StrictSubset,
        Self::StrictSuperset,
        Self::RightArrow,
        Self::Wedge,
        Self::PlusMinus,
        Self::Root,
        Self::Comma,
        Self::Bar,
        Self::Hat,
        Self::Overline,
        Self::WideHat,
        Self::WideTilde,
        Self::SquareRoot,
        Self::PlusMinusPrefix,
        Self::Braces,
        Self::Absolute,
        Self::Norm,
        Self::AngleBrackets,
        Self::UprightActual,
        Self::UprightAnch,
        Self::UprightAuth,
        Self::UprightAuthor,
        Self::UprightBio,
        Self::UprightBld,
        Self::UprightCap,
        Self::UprightCertificate,
        Self::UprightCol,
        Self::UprightCrit,
        Self::UprightDeep,
        Self::UprightDef,
        Self::UprightDir,
        Self::UprightEff,
        Self::UprightEnemy,
        Self::UprightEnl,
        Self::UprightEv,
        Self::UprightExp,
        Self::UprightFab,
        Self::UprightFact,
        Self::UprightFund,
        Self::UprightHon,
        Self::UprightId,
        Self::UprightIm,
        Self::UprightInfo,
        Self::UprightInt,
        Self::UprightLoop,
        Self::UprightMaint,
        Self::UprightNar,
        Self::UprightNull,
        Self::UprightOp,
        Self::UprightPool,
        Self::UprightRate,
        Self::UprightRdr,
        Self::UprightRec,
        Self::UprightRelease,
        Self::UprightRep,
        Self::UprightRes,
        Self::UprightRight,
        Self::UprightRot,
        Self::UprightSelf,
        Self::UprightSev,
        Self::UprightSn,
        Self::UprightSpan,
        Self::UprightStock,
        Self::UprightTremor,
        Self::UprightVel,
        Self::UprightVer,
        Self::UprightWedge,
        Self::OperatorUpperIm,
        Self::OperatorRealPart,
        Self::OperatorVar,
        Self::OperatorCol,
        Self::OperatorColour,
        Self::OperatorLowerIm,
        Self::OperatorIntegrity,
        Self::OperatorReport,
        Self::OperatorSign,
        Self::OperatorStake,
        Self::OperatorSupp,
        Self::OperatorReach,
        Self::OperatorInfo,
        Self::OperatorVerdict,
        Self::OperatorDiag,
        Self::OperatorRank,
        Self::OperatorArgMax,
        Self::OperatorArgMin,
        Self::Bold,
        Self::SansSerif,
        Self::Blackboard,
        Self::PrimeMark,
        Self::AsteriskMark,
        Self::ParallelMark,
        Self::Restriction,
        Self::Condition,
        Self::EmptyIndex,
    ];
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub const fn token(self) -> &'static str {
        match self {
            Self::UprightActual => "upright-actual",
            Self::UprightAnch => "upright-anch",
            Self::UprightAuth => "upright-auth",
            Self::UprightAuthor => "upright-author",
            Self::UprightBio => "upright-bio",
            Self::UprightBld => "upright-bld",
            Self::UprightCap => "upright-cap",
            Self::UprightCertificate => "upright-certificate",
            Self::UprightCol => "upright-col",
            Self::UprightCrit => "upright-crit",
            Self::UprightDeep => "upright-deep",
            Self::UprightDef => "upright-def",
            Self::UprightDir => "upright-dir",
            Self::UprightEff => "upright-eff",
            Self::UprightEnemy => "upright-enemy",
            Self::UprightEnl => "upright-enl",
            Self::UprightEv => "upright-ev",
            Self::UprightExp => "upright-exp",
            Self::UprightFab => "upright-fab",
            Self::UprightFact => "upright-fact",
            Self::UprightFund => "upright-fund",
            Self::UprightHon => "upright-hon",
            Self::UprightId => "upright-id",
            Self::UprightIm => "upright-im",
            Self::UprightInfo => "upright-info",
            Self::UprightInt => "upright-int",
            Self::UprightLoop => "upright-loop",
            Self::UprightMaint => "upright-maint",
            Self::UprightNar => "upright-nar",
            Self::UprightNull => "upright-null",
            Self::UprightOp => "upright-op",
            Self::UprightPool => "upright-pool",
            Self::UprightRate => "upright-rate",
            Self::UprightRdr => "upright-rdr",
            Self::UprightRec => "upright-rec",
            Self::UprightRelease => "upright-release",
            Self::UprightRep => "upright-rep",
            Self::UprightRes => "upright-res",
            Self::UprightRight => "upright-right",
            Self::UprightRot => "upright-rot",
            Self::UprightSelf => "upright-self",
            Self::UprightSev => "upright-sev",
            Self::UprightSn => "upright-sn",
            Self::UprightSpan => "upright-span",
            Self::UprightStock => "upright-stock",
            Self::UprightTremor => "upright-tremor",
            Self::UprightVel => "upright-vel",
            Self::UprightVer => "upright-ver",
            Self::UprightWedge => "upright-wedge",
            Self::OperatorUpperIm => "operator-upper-im",
            Self::OperatorRealPart => "operator-real-part",
            Self::OperatorVar => "operator-var",
            Self::OperatorCol => "operator-col",
            Self::OperatorColour => "operator-colour",
            Self::OperatorLowerIm => "operator-lower-im",
            Self::OperatorIntegrity => "operator-integrity",
            Self::OperatorReport => "operator-report",
            Self::OperatorSign => "operator-sign",
            Self::OperatorStake => "operator-stake",
            Self::OperatorSupp => "operator-supp",
            Self::OperatorReach => "operator-reach",
            Self::OperatorInfo => "operator-info",
            Self::OperatorVerdict => "operator-verdict",
            Self::OperatorDiag => "operator-diag",
            Self::OperatorRank => "operator-rank",
            Self::OperatorArgMax => "operator-arg-max",
            Self::OperatorArgMin => "operator-arg-min",
            Self::Bold => "bold",
            Self::SansSerif => "sans-serif",
            Self::Blackboard => "blackboard",
            Self::CapitalDelta => "capital-delta",
            Self::CapitalPhi => "capital-phi",
            Self::CapitalPi => "capital-pi",
            Self::CapitalSigma => "capital-sigma",
            Self::Angle => "angle",
            Self::Asterisk => "asterisk",
            Self::Bullet => "bullet",
            Self::Delta => "delta",
            Self::Dots => "dots",
            Self::Ell => "ell",
            Self::Infinity => "infinity",
            Self::Kappa => "kappa",
            Self::Partial => "partial",
            Self::Pi => "pi",
            Self::Psi => "psi",
            Self::Rho => "rho",
            Self::Star => "star",
            Self::VariantPi => "variant-pi",
            Self::MediumBlackSquare => "medium-black-square",
            Self::ArcTan => "arc-tan",
            Self::Cos => "cos",
            Self::Kernel => "kernel",
            Self::Maximum => "maximum",
            Self::Minimum => "minimum",
            Self::Limit => "limit",
            Self::Integral => "integral",
            Self::Sin => "sin",
            Self::Sum => "sum",
            Self::BigDirectSum => "big-direct-sum",
            Self::LongDoubleArrow => "long-double-arrow",
            Self::LongImplies => "long-implies",
            Self::Implies => "implies",
            Self::Approximate => "approximate",
            Self::Equivalent => "equivalent",
            Self::GreaterEqual => "greater-equal",
            Self::Less => "less",
            Self::Greater => "greater",
            Self::MuchGreater => "much-greater",
            Self::Iff => "iff",
            Self::Member => "member",
            Self::LeftArrow => "left-arrow",
            Self::DoubleArrow => "double-arrow",
            Self::LessSimilar => "less-similar",
            Self::MuchLess => "much-less",
            Self::LongMapsTo => "long-maps-to",
            Self::MapsTo => "maps-to",
            Self::NotEqual => "not-equal",
            Self::NotMember => "not-member",
            Self::Parallel => "parallel",
            Self::Perpendicular => "perpendicular",
            Self::Proportional => "proportional",
            Self::Similar => "similar",
            Self::StrictSubset => "strict-subset",
            Self::StrictSuperset => "strict-superset",
            Self::RightArrow => "right-arrow",
            Self::Wedge => "wedge",
            Self::PlusMinus => "plus-minus",
            Self::Root => "root",
            Self::Comma => "comma",
            Self::Bar => "bar",
            Self::Hat => "hat",
            Self::Overline => "overline",
            Self::WideHat => "wide-hat",
            Self::WideTilde => "wide-tilde",
            Self::SquareRoot => "square-root",
            Self::PlusMinusPrefix => "plus-minus-prefix",
            Self::Braces => "braces",
            Self::Absolute => "absolute",
            Self::Norm => "norm",
            Self::AngleBrackets => "angle-brackets",

            Self::Alpha => "alpha",
            Self::Beta => "beta",
            Self::Fraction => "fraction",
            Self::Subscript => "subscript",
            Self::Superscript => "superscript",
            Self::Add => "add",
            Self::Equal => "equal",
            Self::Negate => "negate",
            Self::Multiply => "multiply",
            Self::Juxtapose => "juxtapose",
            Self::Parentheses => "parentheses",
            Self::Dimension => "dimension",
            Self::Omega => "omega",
            Self::Calligraphic => "calligraphic",
            Self::UprightVir => "upright-vir",
            Self::UprightS => "upright-s",
            Self::Dot => "dot",
            Self::Sigma => "sigma",
            Self::Gamma => "gamma",
            Self::Times => "times",
            Self::Subtract => "subtract",
            Self::TightJoin => "tight-join",
            Self::Underbrace => "underbrace",
            Self::UprightNet => "upright-net",
            Self::CapitalOmega => "capital-omega",
            Self::CapitalXi => "capital-xi",
            Self::Chi => "chi",
            Self::Eta => "eta",
            Self::Lambda => "lambda",
            Self::Mu => "mu",
            Self::Phi => "phi",
            Self::Tau => "tau",
            Self::Theta => "theta",
            Self::VariantEpsilon => "variant-epsilon",
            Self::Zeta => "zeta",
            Self::Nabla => "nabla",
            Self::LessEqual => "less-equal",
            Self::NumberSign => "number-sign",
            Self::Nu => "nu",
            Self::VariantRho => "variant-rho",
            Self::UprightK => "upright-k",
            Self::UprightLowerA => "upright-lower-a",
            Self::Slash => "slash",
            Self::PlusMark => "plus-mark",
            Self::MinusMark => "minus-mark",
            Self::PerpendicularMark => "perpendicular-mark",
            Self::CenteredDotMark => "centered-dot-mark",
            Self::ForAll => "for-all",
            Self::Exists => "exists",
            Self::PrimeMark => "prime-mark",
            Self::AsteriskMark => "asterisk-mark",
            Self::ParallelMark => "parallel-mark",
            Self::Restriction => "restriction",
            Self::Condition => "condition",
            Self::EmptyIndex => "empty-index",
        }
    }
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub const fn operation(self) -> PrimitiveOperation {
        match self {
            Self::UprightActual => PrimitiveOperation::UprightActual,
            Self::UprightAnch => PrimitiveOperation::UprightAnch,
            Self::UprightAuth => PrimitiveOperation::UprightAuth,
            Self::UprightAuthor => PrimitiveOperation::UprightAuthor,
            Self::UprightBio => PrimitiveOperation::UprightBio,
            Self::UprightBld => PrimitiveOperation::UprightBld,
            Self::UprightCap => PrimitiveOperation::UprightCap,
            Self::UprightCertificate => PrimitiveOperation::UprightCertificate,
            Self::UprightCol => PrimitiveOperation::UprightCol,
            Self::UprightCrit => PrimitiveOperation::UprightCrit,
            Self::UprightDeep => PrimitiveOperation::UprightDeep,
            Self::UprightDef => PrimitiveOperation::UprightDef,
            Self::UprightDir => PrimitiveOperation::UprightDir,
            Self::UprightEff => PrimitiveOperation::UprightEff,
            Self::UprightEnemy => PrimitiveOperation::UprightEnemy,
            Self::UprightEnl => PrimitiveOperation::UprightEnl,
            Self::UprightEv => PrimitiveOperation::UprightEv,
            Self::UprightExp => PrimitiveOperation::UprightExp,
            Self::UprightFab => PrimitiveOperation::UprightFab,
            Self::UprightFact => PrimitiveOperation::UprightFact,
            Self::UprightFund => PrimitiveOperation::UprightFund,
            Self::UprightHon => PrimitiveOperation::UprightHon,
            Self::UprightId => PrimitiveOperation::UprightId,
            Self::UprightIm => PrimitiveOperation::UprightIm,
            Self::UprightInfo => PrimitiveOperation::UprightInfo,
            Self::UprightInt => PrimitiveOperation::UprightInt,
            Self::UprightLoop => PrimitiveOperation::UprightLoop,
            Self::UprightMaint => PrimitiveOperation::UprightMaint,
            Self::UprightNar => PrimitiveOperation::UprightNar,
            Self::UprightNull => PrimitiveOperation::UprightNull,
            Self::UprightOp => PrimitiveOperation::UprightOp,
            Self::UprightPool => PrimitiveOperation::UprightPool,
            Self::UprightRate => PrimitiveOperation::UprightRate,
            Self::UprightRdr => PrimitiveOperation::UprightRdr,
            Self::UprightRec => PrimitiveOperation::UprightRec,
            Self::UprightRelease => PrimitiveOperation::UprightRelease,
            Self::UprightRep => PrimitiveOperation::UprightRep,
            Self::UprightRes => PrimitiveOperation::UprightRes,
            Self::UprightRight => PrimitiveOperation::UprightRight,
            Self::UprightRot => PrimitiveOperation::UprightRot,
            Self::UprightSelf => PrimitiveOperation::UprightSelf,
            Self::UprightSev => PrimitiveOperation::UprightSev,
            Self::UprightSn => PrimitiveOperation::UprightSn,
            Self::UprightSpan => PrimitiveOperation::UprightSpan,
            Self::UprightStock => PrimitiveOperation::UprightStock,
            Self::UprightTremor => PrimitiveOperation::UprightTremor,
            Self::UprightVel => PrimitiveOperation::UprightVel,
            Self::UprightVer => PrimitiveOperation::UprightVer,
            Self::UprightWedge => PrimitiveOperation::UprightWedge,
            Self::OperatorUpperIm => PrimitiveOperation::OperatorUpperIm,
            Self::OperatorRealPart => PrimitiveOperation::OperatorRealPart,
            Self::OperatorVar => PrimitiveOperation::OperatorVar,
            Self::OperatorCol => PrimitiveOperation::OperatorCol,
            Self::OperatorColour => PrimitiveOperation::OperatorColour,
            Self::OperatorLowerIm => PrimitiveOperation::OperatorLowerIm,
            Self::OperatorIntegrity => PrimitiveOperation::OperatorIntegrity,
            Self::OperatorReport => PrimitiveOperation::OperatorReport,
            Self::OperatorSign => PrimitiveOperation::OperatorSign,
            Self::OperatorStake => PrimitiveOperation::OperatorStake,
            Self::OperatorSupp => PrimitiveOperation::OperatorSupp,
            Self::OperatorReach => PrimitiveOperation::OperatorReach,
            Self::OperatorInfo => PrimitiveOperation::OperatorInfo,
            Self::OperatorVerdict => PrimitiveOperation::OperatorVerdict,
            Self::OperatorDiag => PrimitiveOperation::OperatorDiag,
            Self::OperatorRank => PrimitiveOperation::OperatorRank,
            Self::OperatorArgMax => PrimitiveOperation::OperatorArgMax,
            Self::OperatorArgMin => PrimitiveOperation::OperatorArgMin,
            Self::Bold => PrimitiveOperation::Bold,
            Self::SansSerif => PrimitiveOperation::SansSerif,
            Self::Blackboard => PrimitiveOperation::Blackboard,
            Self::CapitalDelta => PrimitiveOperation::CapitalDelta,
            Self::CapitalPhi => PrimitiveOperation::CapitalPhi,
            Self::CapitalPi => PrimitiveOperation::CapitalPi,
            Self::CapitalSigma => PrimitiveOperation::CapitalSigma,
            Self::Angle => PrimitiveOperation::Angle,
            Self::Asterisk => PrimitiveOperation::Asterisk,
            Self::Bullet => PrimitiveOperation::Bullet,
            Self::Delta => PrimitiveOperation::Delta,
            Self::Dots => PrimitiveOperation::Dots,
            Self::Ell => PrimitiveOperation::Ell,
            Self::Infinity => PrimitiveOperation::Infinity,
            Self::Kappa => PrimitiveOperation::Kappa,
            Self::Partial => PrimitiveOperation::Partial,
            Self::Pi => PrimitiveOperation::Pi,
            Self::Psi => PrimitiveOperation::Psi,
            Self::Rho => PrimitiveOperation::Rho,
            Self::Star => PrimitiveOperation::Star,
            Self::VariantPi => PrimitiveOperation::VariantPi,
            Self::MediumBlackSquare => PrimitiveOperation::MediumBlackSquare,
            Self::ArcTan => PrimitiveOperation::ArcTan,
            Self::Cos => PrimitiveOperation::Cos,
            Self::Kernel => PrimitiveOperation::Kernel,
            Self::Maximum => PrimitiveOperation::Maximum,
            Self::Minimum => PrimitiveOperation::Minimum,
            Self::Limit => PrimitiveOperation::Limit,
            Self::Integral => PrimitiveOperation::Integral,
            Self::Sin => PrimitiveOperation::Sin,
            Self::Sum => PrimitiveOperation::Sum,
            Self::BigDirectSum => PrimitiveOperation::BigDirectSum,
            Self::LongDoubleArrow => PrimitiveOperation::LongDoubleArrow,
            Self::LongImplies => PrimitiveOperation::LongImplies,
            Self::Implies => PrimitiveOperation::Implies,
            Self::Approximate => PrimitiveOperation::Approximate,
            Self::Equivalent => PrimitiveOperation::Equivalent,
            Self::GreaterEqual => PrimitiveOperation::GreaterEqual,
            Self::Less => PrimitiveOperation::Less,
            Self::Greater => PrimitiveOperation::Greater,
            Self::MuchGreater => PrimitiveOperation::MuchGreater,
            Self::Iff => PrimitiveOperation::Iff,
            Self::Member => PrimitiveOperation::Member,
            Self::LeftArrow => PrimitiveOperation::LeftArrow,
            Self::DoubleArrow => PrimitiveOperation::DoubleArrow,
            Self::LessSimilar => PrimitiveOperation::LessSimilar,
            Self::MuchLess => PrimitiveOperation::MuchLess,
            Self::LongMapsTo => PrimitiveOperation::LongMapsTo,
            Self::MapsTo => PrimitiveOperation::MapsTo,
            Self::NotEqual => PrimitiveOperation::NotEqual,
            Self::NotMember => PrimitiveOperation::NotMember,
            Self::Parallel => PrimitiveOperation::Parallel,
            Self::Perpendicular => PrimitiveOperation::Perpendicular,
            Self::Proportional => PrimitiveOperation::Proportional,
            Self::Similar => PrimitiveOperation::Similar,
            Self::StrictSubset => PrimitiveOperation::StrictSubset,
            Self::StrictSuperset => PrimitiveOperation::StrictSuperset,
            Self::RightArrow => PrimitiveOperation::RightArrow,
            Self::Wedge => PrimitiveOperation::Wedge,
            Self::PlusMinus => PrimitiveOperation::PlusMinus,
            Self::Root => PrimitiveOperation::Root,
            Self::Comma => PrimitiveOperation::Comma,
            Self::Bar => PrimitiveOperation::Bar,
            Self::Hat => PrimitiveOperation::Hat,
            Self::Overline => PrimitiveOperation::Overline,
            Self::WideHat => PrimitiveOperation::WideHat,
            Self::WideTilde => PrimitiveOperation::WideTilde,
            Self::SquareRoot => PrimitiveOperation::SquareRoot,
            Self::PlusMinusPrefix => PrimitiveOperation::PlusMinusPrefix,
            Self::Braces => PrimitiveOperation::Braces,
            Self::Absolute => PrimitiveOperation::Absolute,
            Self::Norm => PrimitiveOperation::Norm,
            Self::AngleBrackets => PrimitiveOperation::AngleBrackets,

            Self::Alpha => PrimitiveOperation::Alpha,
            Self::Beta => PrimitiveOperation::Beta,
            Self::Fraction => PrimitiveOperation::Fraction,
            Self::Subscript => PrimitiveOperation::Subscript,
            Self::Superscript => PrimitiveOperation::Superscript,
            Self::Add => PrimitiveOperation::Add,
            Self::Equal => PrimitiveOperation::Equal,
            Self::Negate => PrimitiveOperation::Negate,
            Self::Multiply => PrimitiveOperation::Multiply,
            Self::Juxtapose => PrimitiveOperation::Juxtapose,
            Self::Parentheses => PrimitiveOperation::Parentheses,
            Self::Dimension => PrimitiveOperation::Dimension,
            Self::Omega => PrimitiveOperation::Omega,
            Self::Calligraphic => PrimitiveOperation::Calligraphic,
            Self::UprightVir => PrimitiveOperation::UprightVir,
            Self::UprightS => PrimitiveOperation::UprightS,
            Self::Dot => PrimitiveOperation::Dot,
            Self::Sigma => PrimitiveOperation::Sigma,
            Self::Gamma => PrimitiveOperation::Gamma,
            Self::Times => PrimitiveOperation::Times,
            Self::Subtract => PrimitiveOperation::Subtract,
            Self::TightJoin => PrimitiveOperation::TightJoin,
            Self::Underbrace => PrimitiveOperation::Underbrace,
            Self::UprightNet => PrimitiveOperation::UprightNet,
            Self::CapitalOmega => PrimitiveOperation::CapitalOmega,
            Self::CapitalXi => PrimitiveOperation::CapitalXi,
            Self::Chi => PrimitiveOperation::Chi,
            Self::Eta => PrimitiveOperation::Eta,
            Self::Lambda => PrimitiveOperation::Lambda,
            Self::Mu => PrimitiveOperation::Mu,
            Self::Phi => PrimitiveOperation::Phi,
            Self::Tau => PrimitiveOperation::Tau,
            Self::Theta => PrimitiveOperation::Theta,
            Self::VariantEpsilon => PrimitiveOperation::VariantEpsilon,
            Self::Zeta => PrimitiveOperation::Zeta,
            Self::Nabla => PrimitiveOperation::Nabla,
            Self::LessEqual => PrimitiveOperation::LessEqual,
            Self::NumberSign => PrimitiveOperation::NumberSign,
            Self::Nu => PrimitiveOperation::Nu,
            Self::VariantRho => PrimitiveOperation::VariantRho,
            Self::UprightK => PrimitiveOperation::UprightK,
            Self::UprightLowerA => PrimitiveOperation::UprightLowerA,
            Self::Slash => PrimitiveOperation::Slash,
            Self::PlusMark => PrimitiveOperation::PlusMark,
            Self::MinusMark => PrimitiveOperation::MinusMark,
            Self::PerpendicularMark => PrimitiveOperation::PerpendicularMark,
            Self::CenteredDotMark => PrimitiveOperation::CenteredDotMark,
            Self::ForAll => PrimitiveOperation::ForAll,
            Self::Exists => PrimitiveOperation::Exists,
            Self::PrimeMark => PrimitiveOperation::PrimeMark,
            Self::AsteriskMark => PrimitiveOperation::AsteriskMark,
            Self::ParallelMark => PrimitiveOperation::ParallelMark,
            Self::Restriction => PrimitiveOperation::Restriction,
            Self::Condition => PrimitiveOperation::Condition,
            Self::EmptyIndex => PrimitiveOperation::EmptyIndex,
        }
    }
}

/// Descriptors are immutable reads from the checked catalogue.
/// ```compile_fail,E0616
/// fn change(p: &mut ftoo_manifest::PrimitiveSpec) { p.signature.arity = 3; }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrimitiveSpec {
    pub(super) id: PrimitiveId,
    pub(super) token: &'static str,
    pub(super) signature: Signature,
    pub(super) operation: PrimitiveOperation,
}
impl PrimitiveSpec {
    #[must_use]
    pub const fn id(&self) -> PrimitiveId {
        self.id
    }
    #[must_use]
    pub const fn token(&self) -> &'static str {
        self.token
    }
    #[must_use]
    pub const fn signature(&self) -> Signature {
        self.signature
    }
    #[must_use]
    pub const fn operation(&self) -> PrimitiveOperation {
        self.operation
    }
}

pub(super) fn catalogue() -> Vec<PrimitiveSpec> {
    PrimitiveId::ALL
        .into_iter()
        .map(|id| PrimitiveSpec {
            id,
            token: id.token(),
            signature: Signature {
                arity: id.operation().arity(),
            },
            operation: id.operation(),
        })
        .collect()
}

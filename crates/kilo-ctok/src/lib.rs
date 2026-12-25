//! Common C token types based on ISO C17 (ISO/IEC 9899:2018).

#![no_std]

use core::num::NonZeroU32;

use bumpalo::{
    Bump,
    collections::{String, Vec},
};

macro_rules! spelled {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident { $($variant:ident = $text:literal),+ $(,)? }
    ) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $(#[$meta])*
        $vis enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
        }
    };
}

#[derive(Clone, Debug, PartialEq)]
pub enum Token<'a> {
    Ident(Ident<'a>),
    Keyword(Keyword),
    Literal(Literal<'a>),
    Punct(Punct),
    Comment(Comment<'a>),
    Directive(Directive<'a>),
}

/// A legal, non-keyword ASCII identifier.
///
/// It's worth noting that reserved names aren't checked.
/// See: https://en.cppreference.com/c/language/identifier
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ident<'a>(String<'a>);

impl<'a> Ident<'a> {
    pub fn new(s: &str, bump: &'a Bump) -> Option<Self> {
        let mut bytes = s.bytes();
        let head = bytes.next()?;

        let legal = (head.is_ascii_alphabetic() || head == b'_')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && !Keyword::ALL.iter().any(|k| k.as_str() == s);

        if legal {
            Some(Self::new_unchecked(s, bump))
        } else {
            None
        }
    }

    pub fn new_unchecked(s: &str, bump: &'a Bump) -> Self {
        // as of now, this wont necessarily lead to any UB or memory violations
        // so we'll keep it a safe function
        Self(String::from_str_in(s, bump))
    }

    #[inline]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

spelled! {
    pub enum Keyword {
        Auto = "auto",
        Break = "break",
        Case = "case",
        Char = "char",
        Const = "const",
        Continue = "continue",
        Default = "default",
        Do = "do",
        Double = "double",
        Else = "else",
        Enum = "enum",
        Extern = "extern",
        Float = "float",
        For = "for",
        Goto = "goto",
        If = "if",
        Inline = "inline",
        Int = "int",
        Long = "long",
        Register = "register",
        Restrict = "restrict",
        Return = "return",
        Short = "short",
        Signed = "signed",
        Sizeof = "sizeof",
        Static = "static",
        Struct = "struct",
        Switch = "switch",
        Typedef = "typedef",
        Union = "union",
        Unsigned = "unsigned",
        Void = "void",
        Volatile = "volatile",
        While = "while",
        Alignas = "_Alignas",
        Alignof = "_Alignof",
        Atomic = "_Atomic",
        Bool = "_Bool",
        Complex = "_Complex",
        Generic = "_Generic",
        Imaginary = "_Imaginary",
        Noreturn = "_Noreturn",
        StaticAssert = "_Static_assert",
        ThreadLocal = "_Thread_local",
    }
}

spelled! {
    /// Punctuators classified by shapes.
    ///
    /// For instance, a star/asterisk (`*`) could mean a dereference,
    /// a pointer type, or multiplication. It depends on the context.
    pub enum Punct {
        LBracket = "[", RBracket = "]", LParen = "(", RParen = ")",
        LBrace = "{", RBrace = "}", Dot = ".", Arrow = "->",
        PlusPlus = "++", MinusMinus = "--", Amp = "&", Star = "*",
        Plus = "+", Minus = "-", Tilde = "~", Bang = "!",
        Slash = "/", Percent = "%", Shl = "<<", Shr = ">>",
        Lt = "<", Gt = ">", Le = "<=", Ge = ">=",
        EqEq = "==", Ne = "!=", Caret = "^", Pipe = "|",
        AmpAmp = "&&", PipePipe = "||", Question = "?", Colon = ":",
        Semi = ";", Ellipsis = "...", Eq = "=", StarEq = "*=",
        SlashEq = "/=", PercentEq = "%=", PlusEq = "+=", MinusEq = "-=",
        ShlEq = "<<=", ShrEq = ">>=", AmpEq = "&=", CaretEq = "^=",
        PipeEq = "|=", Comma = ",",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal<'a> {
    Int(IntLit),
    Float(FloatLit),
    Char(CharLit),
    Str(StrLit<'a>),
}

/// An integer literal.
///
/// Negative numbers like `-1` are `Punct::Minus` followed by an integer literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntLit {
    pub value: u64,
    pub base: IntBase,
    pub suffix: IntSuffix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntBase {
    Decimal,
    Octal,
    Hex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntSuffix {
    None,
    U,
    L,
    UL,
    LL,
    ULL,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FloatValue {
    Float(f32),      // `f` suffix
    Double(f64),     // no suffix
    LongDouble(f64), // `L` suffix
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloatBase {
    Decimal,
    Hex,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatLit {
    value: FloatValue,
    base: FloatBase,
}

impl FloatLit {
    /// Creates a new float literal, with `NaN`, pos/neg infinitiy and
    /// anything with the sign bit set (incl. -0.0) rejected.
    pub fn new(value: FloatValue, base: FloatBase) -> Option<Self> {
        let v = match value {
            FloatValue::Float(x) => f64::from(x),
            FloatValue::Double(x) | FloatValue::LongDouble(x) => x,
        };
        (v.is_finite() && v.is_sign_positive()).then_some(Self { value, base })
    }

    #[inline]
    pub const fn value(self) -> FloatValue {
        self.value
    }

    #[inline]
    pub const fn base(self) -> FloatBase {
        self.base
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharLit {
    Plain(u8),  // 'x'
    Wide(u32),  // L'x'
    Utf16(u16), // u'x'
    Utf32(u32), // U'x'
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StrLit<'a> {
    Plain(Vec<'a, u8>),  // "..."
    Utf8(Vec<'a, u8>),   // u8"..."
    Wide(Vec<'a, u32>),  // L"..."
    Utf16(Vec<'a, u16>), // u"..."
    Utf32(Vec<'a, u32>), // U"..."
}

/// Text between the delimiters.
///
/// A `Line` comment must be followed by a newline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Comment<'a> {
    Line(LineText<'a>),   // //text
    Block(BlockText<'a>), // /*text*/
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineText<'a>(String<'a>);

impl<'a> LineText<'a> {
    pub fn new(s: &str, bump: &'a Bump) -> Option<Self> {
        let end = s.trim_end();
        let ok = !s.contains(['\n', '\r'])
            && !end.ends_with('\\')
            && !end.ends_with("??/");
        ok.then(|| Self(String::from_str_in(s, bump)))
    }

    #[inline]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockText<'a>(String<'a>);

impl<'a> BlockText<'a> {
    /// Creates a new block text, with `*/` or malformed slashes, rejected.
    pub fn new(s: &str, bump: &'a Bump) -> Option<Self> {
        let spliced =
            s.replace('\r', "").replace("??/", "\\").replace("\\\n", "");
        (!spliced.contains("*/")).then(|| Self(String::from_str_in(s, bump)))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Directive<'a> {
    pub kind: DirectiveKind<'a>,
    pub trailing: Option<Comment<'a>>, // `#endif // GUARD`
}

#[derive(Clone, Debug, PartialEq)]
pub enum DirectiveKind<'a> {
    Include(Header<'a>),
    Define(Define<'a>),
    Undef(Ident<'a>),
    If(Vec<'a, PpToken<'a>>),
    Ifdef(Ident<'a>),
    Ifndef(Ident<'a>),
    Elif(Vec<'a, PpToken<'a>>),
    Else,
    Endif,
    Line {
        line: NonZeroU32,
        file: Option<Vec<'a, u8>>,
    },
    Error(Vec<'a, PpToken<'a>>),
    Pragma(Vec<'a, PpToken<'a>>),
}

/// A token inside a directive. It cannot hold a comment or another directive.
#[derive(Clone, Debug, PartialEq)]
pub enum PpToken<'a> {
    Ident(Ident<'a>),
    Keyword(Keyword),
    Literal(Literal<'a>),
    Punct(Punct),
    Stringize, // #
    Paste,     // ##
}

#[derive(Clone, Debug, PartialEq)]
pub struct Define<'a> {
    pub name: Ident<'a>,
    pub params: Option<MacroParams<'a>>,
    pub body: Vec<'a, PpToken<'a>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MacroParams<'a> {
    pub names: Vec<'a, Ident<'a>>,
    pub variadic: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Header<'a> {
    System(HeaderName<'a>), // <name>
    Local(HeaderName<'a>),  // "name"
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderName<'a>(String<'a>);

impl<'a> HeaderName<'a> {
    pub fn new(s: &str, bump: &'a Bump) -> Option<Self> {
        let ok = !s.is_empty()
            && !s.contains(['\n', '\r', '<', '>', '"', '\'', '\\'])
            && !s.contains("//")
            && !s.contains("/*");
        ok.then(|| Self(String::from_str_in(s, bump)))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub fn needs_space(prev: &str, next: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let first = next.chars().next().unwrap_or(' ');
    let last = prev.chars().last().unwrap_or(' ');

    if word(last) && word(first) {
        return true;
    }

    let mut p = prev.chars();
    let number = match p.next() {
        Some('.') => p.next().is_some_and(|c| c.is_ascii_digit()),
        Some(c) => c.is_ascii_digit(),
        None => false,
    };
    if number
        && (word(first)
            || first == '.'
            || (matches!(last, 'e' | 'E' | 'p' | 'P')
                && matches!(first, '+' | '-')))
    {
        return true; // `0xe + 1` must not become `0xe+1`
    }

    if matches!(prev, "L" | "u" | "U" | "u8") && matches!(first, '"' | '\'') {
        return true;
    }

    if prev == "." && (first.is_ascii_digit() || first == '.') {
        return true;
    }

    const EXTRA: [&str; 8] = ["//", "/*", "<:", ":>", "<%", "%>", "%:", "##"];
    Punct::ALL
        .iter()
        .map(|p| p.as_str())
        .chain(EXTRA)
        .filter_map(|p| p.strip_prefix(prev))
        .any(|rest| !rest.is_empty() && next.starts_with(rest))
}

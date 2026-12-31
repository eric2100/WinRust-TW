//! Compatibility for TW strings that do not yet have an upstream catalog entry.
/// `t!("русский", "english", ar: "العربية", ja: "日本語", pt: "português", ..)`: a text in the current language. The named arms are
/// optional, in any order; a language without its arm shows the English text.
#[macro_export]
macro_rules! t {
    ($ru:expr, $en:expr $(, $k:ident : $v:expr)* $(,)?) => {{
        let l = $crate::lang!();
        #[allow(clippy::never_loop)]
        'text: loop {
            $( if l == $crate::__lang!($k) { break 'text $v; } )*
            break 'text if l == $crate::Lang::Ru { $ru } else { $en };
        }
    }};
}

/// `tf!("русский {}", "english {}", ar: "العربية {}", ja: "日本語 {}", .., args...)`: format! in the current language (all templates are
/// checked at compile time). A language without its arm uses the English one.
#[macro_export]
macro_rules! tf {
    // collect the named arms one by one (a repetition cannot be followed by the format arguments)
    (@arms $ru:literal $en:literal [$($acc:tt)*] , $k:ident : $v:literal $($rest:tt)*) => {
        $crate::tf!(@arms $ru $en [$($acc)* ($k $v)] $($rest)*)
    };
    (@arms $ru:literal $en:literal $arms:tt $($args:tt)*) => {
        $crate::tf!(@pick $ru $en $arms [$($args)*])
    };
    // the arguments travel as one tree, so that each arm can repeat them
    (@pick $ru:literal $en:literal [$(($k:ident $v:literal))*] $args:tt) => {{
        let l = $crate::lang!();
        #[allow(clippy::never_loop)]
        'text: loop {
            $( if l == $crate::__lang!($k) { break 'text $crate::tf!(@fmt $v $args); } )*
            break 'text if l == $crate::Lang::Ru { $crate::tf!(@fmt $ru $args) } else { $crate::tf!(@fmt $en $args) };
        }
    }};
    (@fmt $f:literal [$(, $a:expr)* $(,)?]) => {
        format!($f $(, $a)*)
    };
    ($ru:literal, $en:literal $($rest:tt)*) => {
        $crate::tf!(@arms $ru $en [] $($rest)*)
    };
}

/// The language a `t!`/`tf!` arm is named after.
#[doc(hidden)]
#[macro_export]
macro_rules! __lang {
    (ja) => { $crate::Lang::Ja };
    (pt) => { $crate::Lang::Pt };
    (zh) => { $crate::Lang::Zh };
    (cs) => { $crate::Lang::Cs };
    (tw) => { $crate::Lang::ZhTw };
    (ko) => { $crate::Lang::Ko };
    (tr) => { $crate::Lang::Tr };
    (fr) => { $crate::Lang::Fr };
    (de) => { $crate::Lang::De };
    (es) => { $crate::Lang::Es };
    (uk) => { $crate::Lang::Uk };
    (ar) => { $crate::Lang::Ar };
    (pl) => { $crate::Lang::Pl };
}

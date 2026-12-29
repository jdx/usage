//! What a user reads when a command line does not parse.
//!
//! Held to clap's shape on purpose. mise's users read clap's errors today, and the help output on
//! either side of this is already byte-identical to usage-lib's — so the error text is the last
//! thing an adopter's users would notice changing, and the aim is that they do not.
//!
//! The skeleton, measured from clap 4 rather than remembered:
//!
//! ```text
//! error: unexpected argument '--fore' found
//!
//!   tip: a similar argument exists: '--force'
//!
//! Usage: mise use [OPTIONS] [TOOL@VERSION]…
//!
//! For more information, try '--help'.
//! ```
//!
//! Two deliberate departures. The usage line is *ours* — the same one `--help` prints, rendered
//! from the spec — because an error that disagrees with the help about how a command is spelled is
//! worse than one that disagrees with clap. And which errors carry a usage block follows clap:
//! the ones about the shape of the command line do, the ones about a single value do not.

use crate::spec::{CommandMeta, FlagMetaTable, Spec, ViewMeta};
use crate::text::push_all;
use crate::{Command, DoubleDash, Error, FlagRef};

/// A stable machine-readable category for one parse outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Code {
    UnknownFlag,
    MissingFlagValue,
    UnexpectedArg,
    ArgRequiresDoubleDash,
    SubcommandConflict,
    TooDeep,
    MissingRequired,
    DuplicateFlag,
    InvalidChoice,
    VarTooFew,
    VarTooMany,
    ConflictingFlags,
    InvalidValue,
    MissingGroup,
    MissingSubcommand,
    Help,
    MissingArgsHelp,
    HelpAll,
    Version,
    UnknownEnv,
}

impl Code {
    /// The stable snake-case spelling intended for JSON, logs, and editor protocols.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnknownFlag => "unknown_flag",
            Self::MissingFlagValue => "missing_flag_value",
            Self::UnexpectedArg => "unexpected_arg",
            Self::ArgRequiresDoubleDash => "arg_requires_double_dash",
            Self::SubcommandConflict => "subcommand_conflict",
            Self::TooDeep => "too_deep",
            Self::MissingRequired => "missing_required",
            Self::DuplicateFlag => "duplicate_flag",
            Self::InvalidChoice => "invalid_choice",
            Self::VarTooFew => "var_too_few",
            Self::VarTooMany => "var_too_many",
            Self::ConflictingFlags => "conflicting_flags",
            Self::InvalidValue => "invalid_value",
            Self::MissingGroup => "missing_group",
            Self::MissingSubcommand => "missing_subcommand",
            Self::Help => "help",
            Self::MissingArgsHelp => "missing_args_help",
            Self::HelpAll => "help_all",
            Self::Version => "version",
            Self::UnknownEnv => "unknown_env",
        }
    }
}

/// The bytes within one argv word responsible for a diagnostic.
///
/// `index` addresses the argv slice passed to [`report`]. `start` and `end` are byte offsets in
/// that [`std::ffi::OsStr`], so the location remains lossless for non-UTF-8 command lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgvSpan {
    pub index: usize,
    pub start: usize,
    pub end: usize,
}

/// A parse outcome ready for a JSON reporter, editor, or another diagnostic framework.
///
/// The parser's original [`Error`] remains allocation-free on ordinary grammar failures. This
/// cold-path value owns its human rendering and optional subject so an embedding does not need
/// to reverse-engineer enum variants or scrape terminal text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub code: Code,
    pub subject: Option<String>,
    pub location: Option<ArgvSpan>,
    pub rendered: String,
}

/// Whether to colour, and what with.
///
/// The codes are clap's, so that a terminal shows the same thing: bold red for `error:`, yellow
/// for the offending text, green for a suggestion and for what was expected, bold underline for
/// `Usage:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    coloured: bool,
}

impl Style {
    /// Plain text, for a pipe or a test.
    pub const PLAIN: Style = Style { coloured: false };
    /// Coloured, whatever the terminal is.
    pub const COLOURED: Style = Style { coloured: true };

    /// Colour when stderr is a terminal and the environment has not asked otherwise.
    ///
    /// `NO_COLOR` wins over everything, per the convention: a user who sets it has said once, for
    /// every program, that they do not want this. `CLICOLOR_FORCE` is the other direction, for a
    /// pipe that ends up somewhere that does render colour.
    pub fn auto() -> Style {
        // The one decision help makes for its own stderr output, rather than a second copy of
        // it: the two read the same environment and have to agree.
        Style {
            coloured: crate::help::Style::auto_stderr().is_coloured(),
        }
    }

    /// Append `text` in `ink`, followed by a reset when colouring.
    ///
    /// Written into the message rather than returned as a `String` to be formatted into it: a
    /// message is a list of these pieces, and every `format!` built from returned pieces compiles
    /// its own copy of the formatting.
    fn put(self, out: &mut String, ink: Ink, text: &str) {
        self.put_joined(out, ink, &[text]);
    }

    /// Append several texts as one coloured run, such as `--` and a flag's name.
    #[inline(never)]
    fn put_joined(self, out: &mut String, ink: Ink, texts: &[&str]) {
        let code = match ink {
            Ink::Plain => None,
            Ink::Error => Some("1m\u{1b}[31"),
            Ink::Warning => Some("1m\u{1b}[33"),
            Ink::Invalid => Some("33"),
            Ink::Valid => Some("32"),
            Ink::Heading => Some("1m\u{1b}[4"),
            Ink::Literal => Some("1"),
        };
        match code.filter(|_| self.coloured) {
            Some(code) => {
                push_all(out, &["\u{1b}[", code, "m"]);
                push_all(out, texts);
                push_all(out, &["\u{1b}[0m"]);
            }
            None => push_all(out, texts),
        }
    }

    /// Append a message written as a template: fixed text, with a `\u{1}` wherever one of
    /// `args` goes, each in its own ink.
    ///
    /// A message built as a list of pieces spends code at each call site putting the fixed ones
    /// on the stack. Here the fixed text is one string and the call passes only what varies.
    #[inline(never)]
    fn put_template(self, out: &mut String, template: &str, args: &[(Ink, &str)]) {
        let mut args = args.iter();
        let mut from = 0;
        // Bytes, because the hole is one: a multi-byte character never contains it.
        for (at, byte) in template.bytes().enumerate() {
            if byte == HOLE {
                self.put(out, Ink::Plain, template.get(from..at).unwrap_or_default());
                if let Some(&(ink, text)) = args.next() {
                    self.put(out, ink, text);
                }
                from = at + 1;
            }
        }
        self.put(out, Ink::Plain, template.get(from..).unwrap_or_default());
    }
}

/// What a piece of a message is, which decides its colour.
#[derive(Clone, Copy)]
enum Ink {
    /// Uncoloured prose.
    Plain,
    /// `error:`, and anything else that is the failure itself.
    Error,
    /// `warning:` — something that worked, and should not have been asked for.
    Warning,
    /// What the user typed that did not work.
    Invalid,
    /// What would have worked: a suggestion, a possible value, a missing argument.
    Valid,
    /// A heading, such as `Usage:`.
    Heading,
    /// Something to be typed as it is written.
    Literal,
}

/// A flag as the user named it, without a value they attached to it.
///
/// `--jobs=4` names `--jobs`; the parser splits on the `=` before looking the name up, so an
/// error about the whole token is about something nobody typed. Both halves of the message
/// depend on it: clap prints `'--fore'` for `--fore=1`, and it scores `fore` — with the value
/// left on, `fore=1` falls under the 0.7 bar and the tip disappears exactly where a mistyped
/// value-taking flag is most likely to be written.
///
/// Long flags only. A short cluster is refused whole, so `-xy` is not `-x` with something
/// attached, and `-j=4` is a value clap keeps.
fn flag_named(token: &str) -> &str {
    match token.strip_prefix("--") {
        // Bytes, because `=` is one: `str::find` expands to a searcher for a single character.
        Some(body) => match body.bytes().position(|b| b == b'=') {
            Some(i) => token.get(..i + 2).unwrap_or(token),
            None => token,
        },
        None => token,
    }
}

/// Every long spelling a word at this command could have named: its own flags', then any
/// ancestor's globals — negations included.
///
/// The same set the parser would have accepted, which is what makes a suggestion one that works.
/// The parser takes `--no-color` through `find_negation`, and the completions offer it, so a
/// suggestion that leaves it out is the odd one — a near miss of a name that works gets silence.
/// clap has no separate notion of a negation, so the two forms are two arguments there and it
/// suggests either; matching that is the point.
fn long_names_in_scope<'a>(chain: &[&'a CommandMeta<'a>]) -> Vec<&'a str> {
    // The command's own flags, and from each ancestor only what it declared global — the rule
    // the parser follows on the way down. The chain and not the tree: an earlier version
    // collected globals from every branch it walked through, so a global declared on one command
    // was suggested under an unrelated one — a tip naming a flag the parser would refuse, which
    // is worse than no tip.
    let mut names = Vec::new();
    for (i, meta) in chain.iter().enumerate() {
        let own = i + 1 == chain.len();
        for f in meta.flags() {
            let flag = f.flag();
            if !f.hide() && (own || flag.global()) {
                names.extend(flag.longs());
                if let Some(negation) = flag.negate() {
                    names.push(negation);
                }
            }
        }
    }
    names
}

/// How alike two words are, from 0 (nothing in common) to 1 (the same word).
///
/// Jaro, and deliberately not Jaro-Winkler. clap decides whether to suggest something with
/// `strsim::jaro`, and says why in its own source:
///
/// ```text
/// // GH #4660: using `jaro` because `jaro_winkler` implementation in `strsim-rs` is wrong
/// ```
///
/// Winkler's variant adds a bonus for a shared prefix, which sounds right for a mistyped flag and
/// would move the bar: some words clear 0.7 with it and not without, and the ranking changes too.
/// Since the point of this module is that an adopter's users see the same tips they saw under
/// clap, the algorithm has to be the same one. The bonus is three lines away if it is ever wanted
/// on both sides.
///
/// Written out rather than depended on, because this crate takes no dependencies.
fn jaro(a: &str, b: &str) -> f64 {
    // Each character with whether it has been matched yet, so that one lookup gets both.
    #[inline(never)]
    fn marked(text: &str) -> Vec<(char, bool)> {
        let mut out = Vec::new();
        for c in text.chars() {
            out.push((c, false));
        }
        out
    }
    let (mut a, mut b) = (marked(a), marked(b));
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }

    // Two characters count as matching if they are the same and no further apart than this.
    let window = (a.len().max(b.len()) / 2).saturating_sub(1);
    let mut matches = 0usize;

    for (i, mine) in a.iter_mut().enumerate() {
        let start = i.saturating_sub(window);
        let end = (i + window + 1).min(b.len());
        for j in start..end {
            if let Some(theirs) = b.get_mut(j)
                && !theirs.1
                && theirs.0 == mine.0
            {
                mine.1 = true;
                theirs.1 = true;
                matches += 1;
                break;
            }
        }
    }
    if matches == 0 {
        return 0.0;
    }

    // Matching characters that arrive in a different order are half a transposition each. Both
    // sides have the same number of them, so they pair off in order.
    let mut transpositions = 0usize;
    let mut theirs = b.iter().filter(|c| c.1);
    for mine in a.iter().filter(|c| c.1) {
        if theirs.next().is_some_and(|other| other.0 != mine.0) {
            transpositions += 1;
        }
    }

    let matches = matches as f64;
    (matches / a.len() as f64
        + matches / b.len() as f64
        + (matches - transpositions as f64 / 2.0) / matches)
        / 3.0
}

/// Everything close enough to `typed` to be worth saying, in the order clap says them.
///
/// The threshold is clap's — a score above 0.7 — so the two suggest in the same cases. Below it a
/// suggestion is noise: offering `--quiet` for `--zzz` is worse than offering nothing, because a
/// user reads it as the CLI having understood them.
///
/// All of them, not the best one: clap lists every candidate over the bar, and `mise config lss`
/// really is close to both `ls` and `list`. Sorted *ascending* by score, which is what clap does —
/// so the closest match comes last. That reads oddly, and it is preserved here because the point
/// of this module is that an adopter's users see no change; it is a difference worth undoing on
/// both sides rather than on one.
fn nearest<'a>(typed: &str, candidates: &[&'a str]) -> Vec<&'a str> {
    // Kept in order as they are found: a handful of items, so an insertion beats compiling a
    // sort for this element type. Each goes after the ones it ties with, which is what a stable
    // sort would do.
    let mut scored: Vec<(f64, &str)> = Vec::new();
    for candidate in candidates {
        let score = jaro(typed, candidate);
        if score > 0.7 {
            let mut at = scored.len();
            let mut repeat = false;
            // One lookup of the item before the slot, so one place for it to be out of range.
            while let Some(&(before, word)) = scored.get(at.wrapping_sub(1)) {
                if !before
                    .total_cmp(&score)
                    .then_with(|| word.cmp(candidate))
                    .is_gt()
                {
                    // The same word listed twice is one suggestion; equal words score alike, so
                    // the copies end up side by side.
                    repeat = word == *candidate;
                    break;
                }
                at -= 1;
            }
            if !repeat {
                scored.insert(at, (score, candidate));
            }
        }
    }
    let mut out = Vec::new();
    for (_, candidate) in scored {
        out.push(candidate);
    }
    out
}

/// A tip naming what was probably meant, or nothing when nothing was close.
///
/// `noun` is the singular — clap writes "a similar argument exists" for one and "some similar
/// arguments exist" for several, and the plural is the singular with an `s`. `prefix` goes in
/// front of each candidate, inside its colour: the dashes a flag is scored without.
fn tip(out: &mut String, style: Style, noun: &str, prefix: &str, near: &[&str]) {
    if near.is_empty() {
        return;
    }
    let one = near.len() == 1;
    style.put_template(
        out,
        if one {
            "\n  \u{1} a similar \u{1} exists: "
        } else {
            "\n  \u{1} some similar \u{1}s exist: "
        },
        &[(Ink::Valid, "tip:"), (Ink::Plain, noun)],
    );
    for (i, candidate) in near.iter().enumerate() {
        // Each separator closes the quote the previous candidate opened.
        push_all(out, &[if i == 0 { "'" } else { "', '" }]);
        style.put_joined(out, Ink::Valid, &[prefix, candidate]);
    }
    push_all(out, &["'\n"]);
}

/// Whether a bare `--` stands in argv ahead of `token`.
///
/// The parser knows this as `separator_seen`, but the error it hands back does not carry the
/// flag, and argv answers the same question without widening a public enum. A `--` that a
/// `DoubleDash::Preserve` argument kept as a value counts here when it should not; that only
/// ever withholds the tip below, which is the harmless direction to be wrong in.
fn separator_before(argv: &[&std::ffi::OsStr], token: &[u8]) -> bool {
    // `span_of_slice` matches on storage, which a token the parser cut out of argv shares and
    // one an embedding built for itself does not -- and `render` and `report` are public and
    // take both. Matching the word covers the second kind.
    //
    // Taking the first occurrence is what makes the answer "a separator stands ahead of *every*
    // occurrence of this word", since one ahead of the first is ahead of all of them. Where the
    // word appears on both sides of a `--` that reads as no separator given, and the tip is
    // offered: an embedding's error need not say which occurrence it means, and repeating advice
    // the user may already have taken is the smaller fault of the two available.
    let Some(limit) = span_of_slice(argv, token)
        .map(|span| span.index)
        .or_else(|| {
            argv.iter()
                .position(|word| word.as_encoded_bytes() == token)
        })
    else {
        // A token that appears nowhere in argv belongs to a command line this argv does not
        // describe, so nothing here places a separator ahead of it. Answering "yes" on the
        // strength of a `--` standing somewhere in an unrelated argv is the one reading that
        // is certainly wrong.
        return false;
    };
    argv.iter()
        .take(limit)
        .any(|word| word.as_encoded_bytes() == b"--")
}

/// What a command can still do with a word it refused as a flag.
///
/// Gathered at the call site, where argv and the resolved command are both in hand, and read by
/// [`unexpected_flag`] once it knows whether it has a spelling to suggest.
#[derive(Clone, Copy, Default)]
struct ValueCapture {
    /// The command takes positional values at all.
    takes_positionals: bool,
    /// One of those positionals collects the rest of the line — a `--`-only argument, or an
    /// `automatic` one that turns into the separator as soon as it takes a value. clap's
    /// `last`/`trailing_var_arg`.
    captures_trailing: bool,
    /// A bare `--` already stands ahead of the refused word, so the user knows about the
    /// separator and the word is a genuine mistake.
    separator_seen: bool,
}

fn value_capture(
    argv: &[&std::ffi::OsStr],
    token: &[u8],
    here: Option<&CommandMeta<'_>>,
) -> ValueCapture {
    let Some(meta) = here else {
        return ValueCapture::default();
    };
    let positionals = || {
        meta.cmd
            .args()
            .chain(meta.cmd.clause.into_iter().flat_map(|clause| clause.args()))
    };
    ValueCapture {
        takes_positionals: positionals().next().is_some(),
        captures_trailing: positionals().any(|arg| {
            matches!(
                arg.double_dash(),
                DoubleDash::Required | DoubleDash::Automatic
            )
        }),
        separator_seen: separator_before(argv, token),
    }
}

// Both parser errors use the same spelling suggestions and output layout.
#[inline(never)]
fn unexpected_flag(
    out: &mut String,
    style: Style,
    typed: &str,
    chain: &[&CommandMeta<'_>],
    capture: ValueCapture,
) {
    use Ink::{Invalid, Valid};
    error_with(
        out,
        style,
        "unexpected argument '\u{1}' found",
        &[(Invalid, typed)],
    );
    // Scored without the dashes, and only then written back with them. Every flag
    // starts `--`, and the prefix bonus in Jaro-Winkler counts that agreement — so
    // `--fore` came out similar to `--quiet`, which it is not. clap compares the bare
    // names for the same reason.
    let bare = typed.trim_start_matches('-');
    let near = nearest(bare, &long_names_in_scope(chain));
    tip(out, style, "argument", "--", &near);
    // clap's rule, transcribed rather than invented, down to the exception. Its comment:
    // "`did_you_mean` is a lot more likely and should cause us to skip the `--` suggestion
    // with the one exception being that the CLI is trying to capture arguments". So a
    // misspelling wins on an ordinary command — `--fore` against `--force` is a typo, not a
    // value somebody wanted forwarded — but a command that exists to collect a trailing
    // command line says both, because there the flag really may have been meant for what runs
    // next. `mise exec -- pnpm --version` is that shape.
    let as_value = capture.takes_positionals
        && !capture.separator_seen
        && (near.is_empty() || capture.captures_trailing);
    // `tip` opens with the blank line separating the tips from the error above; when there was
    // no spelling to suggest, this supplies it instead.
    if as_value {
        style.put_template(
            out,
            if near.is_empty() {
                "\n  \u{1} to pass '\u{1}' as a value, use '"
            } else {
                "  \u{1} to pass '\u{1}' as a value, use '"
            },
            &[(Valid, "tip:"), (Invalid, typed)],
        );
        style.put_joined(out, Valid, &["-- ", typed]);
        push_all(out, &["'\n"]);
    }
}

/// A name as a usage line writes it: `<TOOL>`, `[TOOL]…`, `--jobs`.
///
/// The error carries the spec's name for a thing; a user reads the form the help shows. Both come
/// from `help` rather than being decided again here — an error and the page above it describing
/// one argument differently is the confusing kind of inconsistency, and rewriting the rule is how
/// that happens. A flag is spelled with its dashes, which is the whole of what `--jobs` versus
/// `jobs` is about.
fn shown<'a>(meta: Option<&'a CommandMeta<'a>>, name: &str) -> String {
    let Some(meta) = meta else {
        return owned(name);
    };
    if let Some(arg) = meta.args().find(|a| a.arg().name() == name) {
        return crate::help::arg_usage(arg);
    }
    // A flag can be named by an error too — a missing required one, or a value that is not among
    // its choices — and the spec's name for it has no dashes.
    if let Some(flag) = meta
        .flags()
        .find(|f| f.flag().name() == name || f.value_name() == Some(name))
    {
        return crate::help::flag_spelling(flag);
    }
    owned(name)
}

/// A group member is stored as a selector (`--file` or `-f`), not a field name.
fn group_member_shown(meta: Option<&CommandMeta<'_>>, selector: &str) -> String {
    let Some(meta) = meta else {
        return owned(selector);
    };
    // Compared in place rather than by spelling each candidate out, which allocated per flag.
    let long = selector.strip_prefix("--");
    // A short is a byte, and it matches the one character after the dash that is that byte
    // read as a `char`.
    let mut after_dash = selector.strip_prefix('-').unwrap_or_default().chars();
    let short = match (after_dash.next(), after_dash.next()) {
        (Some(only), None) => u8::try_from(only).ok(),
        _ => None,
    };
    let found = meta.flags().find(|flag| {
        let f = flag.flag();
        long.is_some_and(|long| f.longs().contains(long) || f.negate() == Some(long))
            || short.is_some_and(|short| crate::has_byte(f.shorts(), short))
    });
    let Some(flag) = found else {
        return owned(selector);
    };
    let mut shown = crate::help::flag_spelling(flag);
    if flag.flag().takes_value() {
        push_all(
            &mut shown,
            &[
                " <",
                flag.value_name().unwrap_or(flag.flag().name()),
                if flag.flag().variadic() { ">…" } else { ">" },
            ],
        );
    }
    shown
}

/// The word that was bound to a named argument, recovered from argv.
///
/// The parse itself does not carry it: an error that owned the offending text would allocate on
/// the one path this crate promises not to, so [`Error::InvalidChoice`] names the argument and
/// stops. Recovering it here is what that promise assumes — the diagnostics are a layer that may
/// do the work, and by the time one is being written the parse has already failed.
fn value_bound_to<const FEATURES: u32>(
    root: &Command<'_>,
    argv: &[&std::ffi::OsStr],
    name: &str,
    refused: &[&str],
    view: Option<&ViewMeta<'_>>,
) -> Option<String> {
    let mut parser = crate::Parser::<FEATURES>::with_features(root, argv);
    if let Some(view) = view {
        parser = parser.with_view(view);
    }
    let mut last = None;
    while let Some(event) = parser.next_event() {
        let value = match event {
            Ok(crate::Event::Arg { arg, value, .. }) if arg.name() == name => value,
            Ok(crate::Event::Flag {
                flag,
                value: Some(value),
                ..
            }) if flag.name() == name => value,
            Ok(_) => continue,
            Err(_) => break,
        };
        let value = String::from_utf8_lossy(value).into_owned();
        // The *offending* one, not the last. A repeatable flag or a variadic argument may be
        // given several values, and the check refuses the first that is not allowed — reporting
        // whichever came last would name a value that is perfectly good and leave the wrong one
        // unmentioned.
        if !refused.is_empty() && !crate::has_str(refused, &value) {
            return Some(value);
        }
        last = Some(value);
    }
    last
}

/// The commands the words went through, root first, ending at the one an error is about.
///
/// Walked rather than carried on the error: only some variants know their command, and a caller
/// that has just been handed an error has the argv it came from. The walk stops where the parse
/// stopped, which is the command whose usage line belongs in the message.
///
/// The whole path and not just its end, because the end does not identify itself. One
/// `Subcommands` type mounted under two parents is one `Command` in both — the same address —
/// so a search of the metadata tree for that address finds whichever mount comes first. That is
/// how `ex beta shared --betaglobl` came back describing `ex alpha shared`, suggesting alpha's
/// globals and not beta's. The route is the only thing that tells the two apart, so the route is
/// what gets carried.
fn path_taken<'t, const FEATURES: u32>(
    root: &'t Command<'t>,
    argv: &[&std::ffi::OsStr],
    view: Option<&'t ViewMeta<'t>>,
) -> Vec<&'t Command<'t>> {
    let mut path = vec![root];
    let mut parser = crate::Parser::<FEATURES>::with_features(root, argv);
    if let Some(view) = view {
        parser = parser.with_view(view);
    }
    while let Some(event) = parser.next_event() {
        match event {
            Ok(crate::Event::Command(cmd)) => path.push(cmd),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    path
}

/// The metadata for each command along a path, and the path as a user would type it.
///
/// Each step is matched among *that command's* children, which is what makes it unambiguous:
/// two mounts of one `Subcommands` type share an address, but a parent's own child list is its
/// own. Returns nothing if the path leaves this spec, which cannot happen for a path this module
/// produced and is not worth a panic if it ever does.
fn resolve<'a>(
    spec: &'a Spec<'a>,
    path: &[&Command<'_>],
) -> Option<(Vec<&'a str>, Vec<&'a CommandMeta<'a>>)> {
    let mut names = vec![spec.bin.unwrap_or(spec.name)];
    let mut chain = vec![spec.root];
    for cmd in path.iter().skip(1) {
        let here = chain.last()?;
        let next = here
            .subcommands
            .iter()
            .find(|sub| core::ptr::eq(sub.cmd, *cmd))?;
        names.push(next.cmd.name);
        chain.push(next);
    }
    Some((names, chain))
}

fn span_of_slice(argv: &[&std::ffi::OsStr], slice: &[u8]) -> Option<ArgvSpan> {
    let start = slice.as_ptr() as usize;
    let end = start.checked_add(slice.len())?;
    argv.iter().enumerate().find_map(|(index, word)| {
        let bytes = word.as_encoded_bytes();
        let word_start = bytes.as_ptr() as usize;
        let word_end = word_start.checked_add(bytes.len())?;
        (start >= word_start && end <= word_end).then(|| ArgvSpan {
            index,
            start: start - word_start,
            end: end - word_start,
        })
    })
}

fn value_span(
    root: &Command<'_>,
    argv: &[&std::ffi::OsStr],
    name: &str,
    wanted: impl Fn(&str) -> bool,
    view: Option<&ViewMeta<'_>>,
) -> Option<ArgvSpan> {
    let mut parser = crate::Parser::new(root, argv);
    if let Some(view) = view {
        parser = parser.with_view(view);
    }
    while let Some(event) = parser.next_event() {
        let value = match event {
            Ok(crate::Event::Arg { arg, value, .. }) if arg.name() == name => value,
            Ok(crate::Event::Flag {
                flag,
                value: Some(value),
                ..
            }) if flag.name() == name => value,
            Ok(_) => continue,
            Err(_) => break,
        };
        if wanted(&String::from_utf8_lossy(value)) {
            return span_of_slice(argv, value);
        }
    }
    None
}

fn flag_span(
    root: &Command<'_>,
    argv: &[&std::ffi::OsStr],
    flag: FlagRef<'_>,
    view: Option<&ViewMeta<'_>>,
) -> Option<ArgvSpan> {
    let mut parser = crate::Parser::new(root, argv);
    if let Some(view) = view {
        parser = parser.with_view(view);
    }
    while let Some(event) = parser.next_event() {
        let Err(Error::MissingFlagValue { flag: missing }) = event else {
            continue;
        };
        if !missing.ptr_eq(flag) {
            return None;
        }
        let index = parser.pos.checked_sub(1)?;
        let bytes = argv.get(index)?.as_encoded_bytes();
        if let Some(long) = bytes.strip_prefix(b"--") {
            let name = long.split(|byte| *byte == b'=').next().unwrap_or(long);
            return flag.longs().find_map(|candidate| {
                (name == candidate.as_bytes()).then_some(ArgvSpan {
                    index,
                    start: 0,
                    end: candidate.len() + 2,
                })
            });
        }
        let shorts = bytes.strip_prefix(b"-")?;
        return shorts.iter().enumerate().find_map(|(offset, short)| {
            crate::has_byte(flag.shorts(), *short).then_some(ArgvSpan {
                index,
                start: offset + 1,
                end: offset + 2,
            })
        });
    }
    None
}

fn code(error: &Error<'_, '_>) -> Code {
    match error {
        Error::UnknownFlag { .. } => Code::UnknownFlag,
        Error::MissingFlagValue { .. } => Code::MissingFlagValue,
        Error::UnexpectedArg { .. } => Code::UnexpectedArg,
        Error::ArgRequiresDoubleDash { .. } => Code::ArgRequiresDoubleDash,
        Error::SubcommandConflict { .. } => Code::SubcommandConflict,
        Error::TooDeep => Code::TooDeep,
        Error::MissingRequired { .. } => Code::MissingRequired,
        Error::DuplicateFlag { .. } => Code::DuplicateFlag,
        Error::InvalidChoice { .. } => Code::InvalidChoice,
        Error::VarTooFew { .. } => Code::VarTooFew,
        Error::VarTooMany { .. } => Code::VarTooMany,
        Error::ConflictingFlags { .. } => Code::ConflictingFlags,
        Error::InvalidValue(_) => Code::InvalidValue,
        Error::MissingGroup { .. } => Code::MissingGroup,
        Error::MissingSubcommand => Code::MissingSubcommand,
        Error::Help { .. } => Code::Help,
        Error::MissingArgsHelp { .. } => Code::MissingArgsHelp,
        Error::HelpAll { .. } => Code::HelpAll,
        Error::Version { .. } => Code::Version,
        Error::UnknownEnv(_) => Code::UnknownEnv,
    }
}

fn subject(error: &Error<'_, '_>) -> Option<String> {
    match error {
        Error::UnknownFlag { token } | Error::UnexpectedArg { token } => {
            Some(String::from_utf8_lossy(token).into_owned())
        }
        Error::MissingFlagValue { flag } => Some(flag.name().to_string()),
        Error::ArgRequiresDoubleDash { arg } => Some(arg.name().to_string()),
        Error::SubcommandConflict { subcommand } => Some(subcommand.name.to_string()),
        Error::MissingRequired { name }
        | Error::DuplicateFlag { name }
        | Error::InvalidChoice { name, .. }
        | Error::VarTooFew { name, .. }
        | Error::VarTooMany { name, .. }
        | Error::ConflictingFlags { name, .. } => Some((*name).to_string()),
        Error::InvalidValue(invalid) => Some(invalid.name.to_string()),
        Error::MissingGroup { group, .. } => Some((*group).to_string()),
        Error::UnknownEnv(unknown) => Some(unknown.names.join(", ")),
        Error::TooDeep
        | Error::MissingSubcommand
        | Error::Help { .. }
        | Error::MissingArgsHelp { .. }
        | Error::HelpAll { .. }
        | Error::Version { .. } => None,
    }
}

fn location(
    spec: &Spec<'_>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    view: Option<&ViewMeta<'_>>,
) -> Option<ArgvSpan> {
    match error {
        Error::UnknownFlag { token } | Error::UnexpectedArg { token } => span_of_slice(argv, token),
        Error::MissingFlagValue { flag } => flag_span(spec.root.cmd, argv, *flag, view),
        Error::InvalidChoice { name, choices } => value_span(
            spec.root.cmd,
            argv,
            name,
            |value| !choices.contains(&value),
            view,
        ),
        Error::InvalidValue(invalid) => value_span(
            spec.root.cmd,
            argv,
            invalid.name,
            |value| value == invalid.value,
            view,
        ),
        _ => None,
    }
}

/// Describe a parse outcome as stable fields plus the ordinary plain-text rendering.
///
/// Locations are present when one argv word (or bytes within it) caused the failure. They are
/// absent for omissions and command-wide relationship failures, which have no honest single
/// token to underline.
pub fn report(spec: &Spec<'_>, argv: &[&std::ffi::OsStr], error: &Error<'_, '_>) -> Report {
    Report {
        code: code(error),
        subject: subject(error),
        location: location(spec, argv, error, None),
        rendered: render(spec, argv, error, Style::PLAIN),
    }
}

fn view_argv<'a>(
    argv: &'a [&'a std::ffi::OsStr],
    view: &'a ViewMeta<'_>,
) -> (Vec<&'a std::ffi::OsStr>, usize) {
    let words = argv.get(1..).unwrap_or_default();
    let root_depth = view.root.split_ascii_whitespace().count();
    let mut rewritten = Vec::with_capacity(words.len() + root_depth);
    rewritten.extend(view.root.split_ascii_whitespace().map(std::ffi::OsStr::new));
    rewritten.extend_from_slice(words);
    (rewritten, root_depth)
}

/// Describe a parse outcome through a spec-declared executable view.
///
/// `argv` is the original full argv, including the view executable as argv0. Locations address
/// that original slice; synthetic words from the view's canonical root are never exposed.
pub fn report_view<'a>(
    spec: &'a Spec<'a>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    view: &'a ViewMeta<'a>,
) -> Report {
    let (rewritten, root_depth) = view_argv(argv, view);
    let location = location(spec, &rewritten, error, Some(view)).and_then(|span| {
        (span.index >= root_depth).then_some(ArgvSpan {
            index: span.index - root_depth + 1,
            start: span.start,
            end: span.end,
        })
    });
    Report {
        code: code(error),
        subject: subject(error),
        location,
        rendered: render_projected::<{ crate::PARSER_FEATURES_ALL }>(
            spec,
            &rewritten,
            error,
            Style::PLAIN,
            view,
        ),
    }
}

/// Render `error` the way a user should read it.
///
/// `argv` is what was being parsed, which is how the message finds the command to show a usage
/// line for. [`Error::Help`] and [`Error::Version`] render as nothing: neither is a failure, and a
/// caller that has not
/// handled it before reaching here has a bug this cannot paper over.
pub fn render(
    spec: &Spec<'_>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    style: Style,
) -> String {
    render_with_features::<{ crate::PARSER_FEATURES_ALL }>(spec, argv, error, style)
}

#[doc(hidden)]
pub fn render_with_features<const FEATURES: u32>(
    spec: &Spec<'_>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    style: Style,
) -> String {
    render_plain::<FEATURES>(spec, argv, error, style)
}

/// Render the deprecations a command line used, the way a user should read them.
///
/// One line each, in the order they were collected, with the same colour vocabulary as a failure:
/// what the user typed in yellow, what to use instead in green. The wording itself comes from
/// [`crate::warn`], so the plain and coloured halves cannot drift apart.
pub fn render_warnings(warnings: &[crate::warn::Warning<'_>], style: Style) -> String {
    let mut out = String::new();
    for warning in warnings {
        style.put_template(
            &mut out,
            "\u{1} \u{1} is deprecated",
            &[
                (Ink::Warning, "warning:"),
                (Ink::Invalid, &crate::warn::subject(warning)),
            ],
        );
        if let Some(at) = warning.remove_at {
            style.put_template(&mut out, ", removed at \u{1}", &[(Ink::Literal, at)]);
        }
        // A replacement is something to type, so it is coloured like anything else that would
        // have worked; an author's own message is prose, and colouring a sentence green would
        // claim more about it than is known.
        match crate::warn::tail(warning) {
            Some(crate::warn::Tail::Message(message)) => push_all(&mut out, &[": ", message]),
            Some(crate::warn::Tail::Replacement(replacement)) => {
                style.put_template(&mut out, ": use \u{1}", &[(Ink::Valid, replacement)])
            }
            None => {}
        }
        push_all(&mut out, &["\n"]);
    }
    out
}

/// Render a parse failure through a spec-declared executable view.
pub fn render_view<'a>(
    spec: &'a Spec<'a>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    style: Style,
    view: &'a ViewMeta<'a>,
) -> String {
    render_view_with_features::<{ crate::PARSER_FEATURES_ALL }>(spec, argv, error, style, view)
}

#[doc(hidden)]
pub fn render_view_with_features<'a, const FEATURES: u32>(
    spec: &'a Spec<'a>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    style: Style,
    view: &'a ViewMeta<'a>,
) -> String {
    let (rewritten, _) = view_argv(argv, view);
    render_projected::<FEATURES>(spec, &rewritten, error, style, view)
}

/// The route a view-less render takes: resolve the command the words reached, then describe it.
fn render_plain<const FEATURES: u32>(
    spec: &Spec<'_>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    style: Style,
) -> String {
    let taken = path_taken::<FEATURES>(spec.root.cmd, argv, None);
    // The root starts the path, so this is never the fallback.
    let cmd = taken.last().copied().unwrap_or(spec.root.cmd);
    let resolved = resolve(spec, &taken);
    let resolved = resolved
        .as_ref()
        .map(|(names, chain)| (&names[..], &chain[..]));
    let invalid_choice = match error {
        Error::InvalidChoice { name, choices } => {
            value_bound_to::<FEATURES>(spec.root.cmd, argv, name, choices, None)
        }
        _ => None,
    };
    describe(spec, argv, error, style, cmd, resolved, invalid_choice)
}

/// The same through a view, which first projects the promoted command into the root it is shown
/// as.
///
/// Kept apart from [`render_plain`] so that a CLI declaring no views, whose generated code only
/// ever reaches that one, carries none of the projection.
fn render_projected<'a, const FEATURES: u32>(
    spec: &'a Spec<'a>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    style: Style,
    view: &'a ViewMeta<'a>,
) -> String {
    let canonical_spec = spec;
    let taken = path_taken::<FEATURES>(spec.root.cmd, argv, Some(view));
    // The root starts the path, so this is never the fallback.
    let cmd = taken.last().copied().unwrap_or(spec.root.cmd);
    let mut resolved = resolve(spec, &taken);
    let mut projected_spec = None;
    let depth = view.root.split_ascii_whitespace().count();
    let promoted = resolved
        .as_ref()
        .and_then(|(_, chain)| chain.get(depth).copied());
    let carried = promoted.map(|promoted| crate::help::view_root_fields(spec, promoted, view));
    let carried_flag_table = carried.as_ref().map(|(c, _)| c.flag_table());
    let carried_meta_table = carried
        .as_ref()
        .zip(carried_flag_table.as_ref())
        .map(|((c, _), ft)| c.meta_table(ft));
    let mut projected_meta_tables: Vec<&FlagMetaTable<'_>> = Vec::new();
    if let Some(promoted) = promoted {
        if let Some(cmt) = carried_meta_table.as_ref().filter(|t| !t.metas.is_empty()) {
            projected_meta_tables.push(cmt);
        }
        projected_meta_tables.extend_from_slice(promoted.flag_meta_tables);
    }
    let projected_groups = carried.as_ref().map(|(_, g)| g.as_slice()).unwrap_or(&[]);
    let projected_root = promoted.map(|promoted| CommandMeta {
        flag_meta_tables: &projected_meta_tables,
        groups: projected_groups,
        ..*promoted
    });
    if let (Some(promoted), Some(root), Some((names, chain))) =
        (promoted, projected_root.as_ref(), resolved.as_mut())
    {
        chain[0] = root;
        chain.drain(1..=depth.min(chain.len().saturating_sub(1)));
        names.drain(1..=depth.min(names.len().saturating_sub(1)));
        names[0] = view.bin;
        projected_spec = Some(Spec {
            name: view.name,
            bin: Some(view.bin),
            about: promoted.about,
            long_about: promoted.long_about,
            usage: None,
            default_subcommand: None,
            default_subcommand_help: false,
            multicall: false,
            root,
            ..*spec
        });
    }
    let spec = projected_spec.as_ref().unwrap_or(spec);
    let resolved = resolved
        .as_ref()
        .map(|(names, chain)| (&names[..], &chain[..]));
    let invalid_choice = match error {
        Error::InvalidChoice { name, choices } => {
            value_bound_to::<FEATURES>(canonical_spec.root.cmd, argv, name, choices, Some(view))
        }
        _ => None,
    };
    describe(spec, argv, error, style, cmd, resolved, invalid_choice)
}

/// An `error: …` line written as a template, as [`Style::put_template`] reads one.
///
/// Every failure that names something the user typed is shaped like this.
#[inline(never)]
fn error_with(out: &mut String, style: Style, template: &str, args: &[(Ink, &str)]) {
    style.put_template(out, "\u{1} ", &[(Ink::Error, "error:")]);
    style.put_template(out, template, args);
    push_all(out, &["\n"]);
}

/// A name as an owned string, from one copy of the allocation and copy rather than one at each of
/// the places an error spells a name.
#[inline(never)]
fn owned(text: &str) -> String {
    text.to_string()
}

/// A count as text, from one copy of the conversion rather than one expanded at each use.
#[inline(never)]
fn number(n: usize) -> String {
    n.to_string()
}

/// Where an argument goes in a [`Style::put_template`] template.
const HOLE: u8 = 1;

/// An indented line under the error, such as a missing argument's name.
#[inline(never)]
fn listed_line(out: &mut String, style: Style, text: &str) {
    style.put_template(out, "  \u{1}\n", &[(Ink::Valid, text)]);
}

/// The message for an error at the command `resolved` ends on.
///
/// `spec` and `resolved` are what the user is shown — projected, for a view — while
/// `canonical_root` and `view` are what a fresh parse of `argv` needs to recover a value.
#[allow(clippy::too_many_arguments)]
fn describe(
    spec: &Spec<'_>,
    argv: &[&std::ffi::OsStr],
    error: &Error<'_, '_>,
    style: Style,
    cmd: &Command<'_>,
    resolved: Option<(&[&str], &[&CommandMeta<'_>])>,
    invalid_choice: Option<String>,
) -> String {
    use Ink::{Invalid, Literal, Plain};

    let chain: &[&CommandMeta<'_>] = resolved.map(|(_, c)| c).unwrap_or(&[]);
    let here = chain.last().copied();
    // The command as a user would type it, for the two places that need it.
    let path = || {
        resolved
            .map(|(names, _)| names.join(" "))
            .unwrap_or_else(|| owned(spec.bin.unwrap_or(spec.name)))
    };

    // The argument or flag most errors are about, spelled the way the help spells it. Worked out
    // once here rather than in each arm, which is one call and one `String` to drop.
    let named = match error {
        Error::MissingRequired { name }
        | Error::DuplicateFlag { name }
        | Error::InvalidChoice { name, .. }
        | Error::ConflictingFlags { name, .. }
        | Error::VarTooFew { name, .. }
        | Error::VarTooMany { name, .. } => shown(here, name),
        Error::InvalidValue(invalid) => shown(here, invalid.name),
        Error::ArgRequiresDoubleDash { arg } => shown(here, arg.name()),
        _ => String::new(),
    };

    let mut out = String::new();
    // The errors about the shape of the command line carry a usage block, as clap's do; the ones
    // about a single value clear this, on the grounds that the shape was right.
    let mut with_usage = true;

    match error {
        Error::UnknownFlag { token } | Error::UnexpectedArg { token } => {
            let word = String::from_utf8_lossy(token);
            // For an unexpected argument, what the word *looks like* decides, before anything
            // about the command does. A dash-prefixed token is a flag the user got wrong —
            // telling them `--forc` is an unrecognized subcommand is answering a question they
            // did not ask, and it happens on exactly the commands where the mistake is easiest
            // to make: the ones with subcommands, where a bare word would have been one.
            if matches!(error, Error::UnknownFlag { .. }) || (word.starts_with('-') && word != "-")
            {
                // A value attached with `=` is not part of the name, and an unexpected
                // argument reaches here by the same spelling mistake as a refused flag.
                let typed = flag_named(&word);
                let capture = value_capture(argv, token, here);
                unexpected_flag(&mut out, style, typed, chain, capture);
            } else if cmd.subcommands.is_empty() {
                error_with(
                    &mut out,
                    style,
                    "unexpected argument '\u{1}' found",
                    &[(Invalid, &word)],
                );
            } else {
                error_with(
                    &mut out,
                    style,
                    "unrecognized subcommand '\u{1}'",
                    &[(Invalid, &word)],
                );
                // Every name a subcommand answers to, hidden ones included: a user who typed a
                // near miss of an old alias should be told the name it still works under.
                let mut names: Vec<&str> = Vec::new();
                for sub in cmd.subcommands {
                    names.push(sub.name);
                    names.extend_from_slice(sub.aliases);
                }
                tip(&mut out, style, "subcommand", "", &nearest(&word, &names));
            }
        }
        Error::SubcommandConflict { subcommand } => {
            error_with(
                &mut out,
                style,
                "the subcommand '\u{1}' cannot be used with arguments on its parent command",
                &[(Invalid, subcommand.name)],
            );
        }
        Error::MissingRequired { .. } => {
            error_with(
                &mut out,
                style,
                "the following required arguments were not provided:",
                &[],
            );
            listed_line(&mut out, style, &named);
        }
        Error::DuplicateFlag { .. } => {
            error_with(
                &mut out,
                style,
                "the argument '\u{1}' cannot be used multiple times",
                &[(Invalid, &named)],
            );
        }
        Error::MissingSubcommand => {
            // A bare command that can do nothing on its own is a request for orientation.
            // clap prints the command's help page here, including the available subcommands,
            // while keeping exit 2; an error plus only `<SUBCOMMAND>` tells the reader what is
            // missing and withholds the list they need to fix it.
            let help_style = crate::help::Style::coloured_if(style.coloured);
            // `spec`, `chain`, and this route have already been projected for a view. Feeding
            // the canonical host route through the view renderer a second time makes it look
            // for host-only ancestors under the promoted root and loses the useful full help
            // page.
            let presented_route: Vec<&Command<'_>> = chain.iter().map(|meta| meta.cmd).collect();
            let help = crate::help::render_at_styled(spec, &presented_route, false, help_style);
            if let Some(help) = help {
                return help;
            }
            error_with(
                &mut out,
                style,
                "'\u{1}' requires a subcommand but one was not provided",
                &[(Invalid, &path())],
            );
        }
        Error::MissingFlagValue { flag } => {
            with_usage = false;
            let mut short = [0; 4];
            let (dashes, spelled): (&str, &str) = if let Some(long) = flag.longs().first() {
                ("--", long)
            } else if let Some(first) = flag.shorts().first() {
                ("-", (*first as char).encode_utf8(&mut short))
            } else {
                ("", flag.name())
            };
            let value = chain
                .iter()
                .rev()
                .find_map(|meta| meta.flags().find(|m| m.flag().ptr_eq(*flag)))
                .or_else(|| {
                    // For an executable view, carried root globals live in a copied table on
                    // `spec.root` rather than the canonical static `FlagTable`, so match on
                    // `spec.root` using full flag identity (not `key` alone, which can repeat
                    // across separate commands).
                    spec.root.flags().find(|m| {
                        m.flag().key() == flag.key()
                            && m.flag().name() == flag.name()
                            && m.flag().longs() == flag.longs()
                            && m.flag().shorts() == flag.shorts()
                    })
                })
                .and_then(|m| m.value_name())
                .unwrap_or(flag.name());
            let (template, joint) = if flag.require_equals() {
                (
                    "equal sign is needed when assigning values to '\u{1}'",
                    "=<",
                )
            } else {
                (
                    "a value is required for '\u{1}' but none was supplied",
                    " <",
                )
            };
            let mut wanted = String::new();
            push_all(&mut wanted, &[dashes, spelled, joint, value, ">"]);
            error_with(&mut out, style, template, &[(Invalid, &wanted)]);
        }
        Error::InvalidChoice { choices, .. } => {
            with_usage = false;
            match invalid_choice.as_deref() {
                Some(value) => error_with(
                    &mut out,
                    style,
                    "invalid value '\u{1}' for '\u{1}'",
                    &[(Invalid, value), (Literal, &named)],
                ),
                // Nothing in argv bound to it, which means the value came from somewhere else —
                // an environment variable, or a default the spec declared.
                None => error_with(
                    &mut out,
                    style,
                    "invalid value for '\u{1}'",
                    &[(Literal, &named)],
                ),
            }
            push_all(&mut out, &["  [possible values: "]);
            for (i, choice) in choices.iter().enumerate() {
                push_all(&mut out, &[if i == 0 { "" } else { ", " }]);
                style.put(&mut out, Ink::Valid, choice);
            }
            push_all(&mut out, &["]\n"]);
            if let Some(typed) = invalid_choice {
                tip(&mut out, style, "value", "", &nearest(&typed, choices));
            }
        }
        Error::InvalidValue(invalid) => {
            with_usage = false;
            error_with(
                &mut out,
                style,
                "invalid value '\u{1}' for '\u{1}': \u{1}",
                &[
                    (Invalid, &invalid.value),
                    (Literal, &named),
                    (Plain, &invalid.reason),
                ],
            );
        }
        Error::MissingGroup { group, members } => {
            // clap's own shape for a required group, which is the required-arguments
            // message with the members listed under it. The group's name goes on the
            // first line rather than into the list, since it is not something to type.
            error_with(
                &mut out,
                style,
                "one of the following required arguments was not provided (\u{1}):",
                &[(Plain, group)],
            );
            for member in *members {
                listed_line(&mut out, style, &group_member_shown(here, member));
            }
        }
        Error::ConflictingFlags { other, .. } => {
            // Spelled by `help`, like every other name in this module — and like clap, which
            // writes `the argument '--force' cannot be used with '--jobs <JOBS>'`.
            error_with(
                &mut out,
                style,
                "the argument '\u{1}' cannot be used with '\u{1}'",
                &[(Invalid, &named), (Invalid, &shown(here, other))],
            );
        }
        Error::VarTooFew {
            min: count, got, ..
        }
        | Error::VarTooMany {
            max: count, got, ..
        } => {
            with_usage = false;
            let bound = if matches!(error, Error::VarTooFew { .. }) {
                "\u{1} values required for '\u{1}' but \u{1} were provided"
            } else {
                "\u{1} values allowed for '\u{1}' but \u{1} were provided"
            };
            error_with(
                &mut out,
                style,
                bound,
                &[
                    (Plain, &number(*count)),
                    (Literal, &named),
                    (Plain, &number(*got)),
                ],
            );
        }
        Error::ArgRequiresDoubleDash { .. } => {
            error_with(
                &mut out,
                style,
                "'\u{1}' can only be given after '\u{1}'",
                &[(Literal, &named), (Literal, "--")],
            );
        }
        Error::TooDeep => {
            with_usage = false;
            error_with(
                &mut out,
                style,
                "this command line nests deeper than the parser goes",
                &[],
            );
        }
        // Nothing on the command line is wrong, so there is no usage block to show: the
        // mistake is in the environment, and the list is what someone fixing a deployment
        // needs to see.
        Error::UnknownEnv(unknown) => {
            with_usage = false;
            let template = if unknown.names.len() == 1 {
                "unknown environment variable under '\u{1}':"
            } else {
                "unknown environment variables under '\u{1}':"
            };
            error_with(&mut out, style, template, &[(Literal, unknown.prefix)]);
            for name in &unknown.names {
                listed_line(&mut out, style, name);
            }
        }
        // Neither is a failure, and a caller that has not handled them before reaching here
        // has a bug this cannot paper over.
        Error::Help { .. }
        | Error::MissingArgsHelp { .. }
        | Error::HelpAll { .. }
        | Error::Version { .. } => {
            return String::new();
        }
    }

    if with_usage {
        let usage = match (resolved, here) {
            (Some((names, _)), Some(meta)) => crate::help::usage_line(names, meta),
            _ => path(),
        };
        style.put_template(
            &mut out,
            "\n\u{1} \u{1}\n",
            &[(Ink::Heading, "Usage:"), (Literal, &usage)],
        );
    }
    style.put_template(
        &mut out,
        "\nFor more information, try '\u{1}'.\n",
        &[(Literal, "--help")],
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{ArgExtra, ArgMetaDef, ArgMetaTable, FlagMetaDef, FlagMetaTable};
    use crate::{ArgDef, ArgRef, ArgTable, FlagDef, FlagRef, FlagTable};

    static FORCE_TABLE: FlagTable<'static> = crate::flag_table![FlagDef {
        key: 1,
        name: "force",
        longs: &["force"],
        shorts: b"f",
        // A negation, because a flag's spellings are not only its `longs` and the parser takes
        // this one — so a suggestion that cannot offer it is offering less than the CLI accepts.
        negate: Some("no-force"),
        ..FlagDef::BOOL
    }];
    static FORCE: FlagRef<'static> = FlagRef::new(&FORCE_TABLE, 0);
    static FORCE_META: FlagMetaTable<'static> = crate::flag_meta_table!(
        &FORCE_TABLE,
        [FlagMetaDef {
            help: Some("Force it"),
            ..FlagMetaDef::EMPTY
        }]
    );

    static JOBS_TABLE: FlagTable<'static> = crate::flag_table![FlagDef {
        key: 2,
        name: "jobs",
        longs: &["jobs"],
        ..FlagDef::VALUE
    }];
    static JOBS: FlagRef<'static> = FlagRef::new(&JOBS_TABLE, 0);
    static JOBS_META: FlagMetaTable<'static> = crate::flag_meta_table!(
        &JOBS_TABLE,
        [FlagMetaDef {
            help: Some("How many"),
            value_name: Some("JOBS"),
            ..FlagMetaDef::EMPTY
        }]
    );

    static USE_ARGS: ArgTable<'static> = crate::arg_table![
        ArgDef {
            key: 3,
            name: "TOOL",
            ..ArgDef::REQUIRED
        },
        // Variadic and choice-bearing, so "which value was refused" has a wrong answer available.
        ArgDef {
            key: 7,
            name: "SHELLS",
            ..ArgDef::VAR
        },
    ];
    static SHELLS: ArgRef<'static> = ArgRef::new(&USE_ARGS, 1);
    static SHELLS_EXTRA: ArgExtra<'static> = ArgExtra {
        choices: &["bash", "zsh"],
        ..ArgExtra::EMPTY
    };
    static USE_ARG_METAS: ArgMetaTable<'static> = crate::arg_meta_table!(
        &USE_ARGS,
        [
            ArgMetaDef {
                help: Some("Which tool"),
                required: true,
                ..ArgMetaDef::EMPTY
            },
            ArgMetaDef {
                help: Some("Which shells"),
                required: false,
                extra: Some(&SHELLS_EXTRA),
                ..ArgMetaDef::EMPTY
            },
        ]
    );

    static USE: Command = Command {
        name: "use",
        flag_tables: &[&FORCE_TABLE, &JOBS_TABLE],
        arg_tables: &[&USE_ARGS],
        ..Command::EMPTY
    };

    /// A second command close to the same typo, so the plural wording is reachable.
    static LOCAL_TABLE: FlagTable<'static> = crate::flag_table![FlagDef {
        key: 5,
        name: "local",
        longs: &["local"],
        global: true,
        ..FlagDef::BOOL
    }];
    static LOCAL_META: FlagMetaTable<'static> = crate::flag_meta_table!(
        &LOCAL_TABLE,
        [FlagMetaDef {
            help: Some("Only this checkout"),
            ..FlagMetaDef::EMPTY
        }]
    );
    static USER: Command = Command {
        name: "user",
        flag_tables: &[&LOCAL_TABLE],
        ..Command::EMPTY
    };

    /// `--`-only, the shape of `mise exec -- <command>`. A command whose job is to collect a
    /// command line is the one case where a flag it does not know may still have been meant as
    /// a value, which is what makes the separator tip worth printing next to a spelling.
    static CMDLINE_TABLE: ArgTable<'static> = crate::arg_table![ArgDef {
        key: 8,
        name: "COMMAND",
        double_dash: DoubleDash::Required,
        ..ArgDef::VAR
    }];
    static CMDLINE: ArgRef<'static> = ArgRef::new(&CMDLINE_TABLE, 0);
    static CMDLINE_META: ArgMetaTable<'static> = crate::arg_meta_table!(
        &CMDLINE_TABLE,
        [ArgMetaDef {
            help: Some("What to run"),
            required: true,
            ..ArgMetaDef::EMPTY
        }]
    );
    static EXEC: Command = Command {
        name: "exec",
        flag_tables: &[&FORCE_TABLE],
        arg_tables: &[&CMDLINE_TABLE],
        ..Command::EMPTY
    };

    static ROOT_FLAGS: FlagTable<'static> = crate::flag_table![
        FlagDef {
            key: 4,
            name: "quiet",
            longs: &["quiet"],
            global: true,
            ..FlagDef::BOOL
        },
        // Declared on the root and *not* global, so it belongs to the root alone.
        FlagDef {
            key: 6,
            name: "setup",
            longs: &["setup"],
            ..FlagDef::BOOL
        },
    ];
    static ROOT_FLAG_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
        &ROOT_FLAGS,
        [
            FlagMetaDef {
                help: Some("Say less"),
                ..FlagMetaDef::EMPTY
            },
            FlagMetaDef {
                help: Some("Set things up"),
                ..FlagMetaDef::EMPTY
            },
        ]
    );
    static ROOT: Command = Command {
        name: "ex",
        flag_tables: &[&ROOT_FLAGS],
        // `user` first, so the walk to `use` passes through it: a sibling that is visited on the
        // way is exactly what leaked into scope before.
        subcommands: &[&USER, &USE, &EXEC],
        ..Command::EMPTY
    };
    static USE_META: CommandMeta = CommandMeta {
        cmd: &USE,
        about: Some("Use a tool"),
        flag_meta_tables: &[&FORCE_META, &JOBS_META],
        arg_meta_tables: &[&USE_ARG_METAS],
        ..CommandMeta::EMPTY
    };
    static USER_META: CommandMeta = CommandMeta {
        cmd: &USER,
        about: Some("Manage users"),
        flag_meta_tables: &[&LOCAL_META],
        ..CommandMeta::EMPTY
    };
    static EXEC_META: CommandMeta = CommandMeta {
        cmd: &EXEC,
        about: Some("Run a command"),
        flag_meta_tables: &[&FORCE_META],
        arg_meta_tables: &[&CMDLINE_META],
        ..CommandMeta::EMPTY
    };
    static ROOT_META: CommandMeta = CommandMeta {
        cmd: &ROOT,
        flag_meta_tables: &[&ROOT_FLAG_METAS],
        subcommands: &[&USER_META, &USE_META, &EXEC_META],
        ..CommandMeta::EMPTY
    };
    static SPEC: Spec = Spec {
        name: "ex",
        bin: Some("ex"),
        root: &ROOT_META,
        ..Spec::EMPTY
    };

    fn rendered(words: &[&str], error: Error<'static, 'static>) -> String {
        let owned: Vec<std::ffi::OsString> = words.iter().map(std::ffi::OsString::from).collect();
        let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|o| o.as_os_str()).collect();
        render(&SPEC, &argv, &error, Style::PLAIN)
    }

    #[test]
    fn a_structured_report_locates_the_exact_unknown_word() {
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("--fore"),
        ];
        let argv = owned
            .iter()
            .map(|word| word.as_os_str())
            .collect::<Vec<_>>();
        let error = Error::UnknownFlag {
            token: argv[1].as_encoded_bytes(),
        };
        let report = report(&SPEC, &argv, &error);
        assert_eq!(report.code, Code::UnknownFlag);
        assert_eq!(report.code.as_str(), "unknown_flag");
        assert_eq!(report.subject.as_deref(), Some("--fore"));
        assert_eq!(
            report.location,
            Some(ArgvSpan {
                index: 1,
                start: 0,
                end: 6,
            })
        );
        assert!(report.rendered.starts_with("error: unexpected argument"));
    }

    #[test]
    fn a_structured_report_locates_an_attached_invalid_value() {
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("--jobs=wat"),
            std::ffi::OsString::from("tool"),
        ];
        let argv = owned
            .iter()
            .map(|word| word.as_os_str())
            .collect::<Vec<_>>();
        let error = Error::InvalidValue(Box::new(crate::InvalidValue {
            name: "jobs",
            value: "wat".to_string(),
            reason: "invalid digit found in string".to_string(),
        }));
        let report = report(&SPEC, &argv, &error);
        assert_eq!(report.code, Code::InvalidValue);
        assert_eq!(
            report.location,
            Some(ArgvSpan {
                index: 1,
                start: 7,
                end: 10,
            })
        );
    }

    #[test]
    fn a_structured_report_finds_the_refused_value_in_a_variadic() {
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("tool"),
            std::ffi::OsString::from("bash"),
            std::ffi::OsString::from("fish"),
        ];
        let argv = owned
            .iter()
            .map(|word| word.as_os_str())
            .collect::<Vec<_>>();
        let error = Error::InvalidChoice {
            name: "SHELLS",
            choices: &["bash", "zsh"],
        };
        assert_eq!(
            report(&SPEC, &argv, &error).location,
            Some(ArgvSpan {
                index: 3,
                start: 0,
                end: 4,
            })
        );
    }

    #[test]
    fn a_missing_flag_value_points_at_the_flag() {
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("--jobs"),
        ];
        let argv = owned
            .iter()
            .map(|word| word.as_os_str())
            .collect::<Vec<_>>();
        let error = Error::MissingFlagValue { flag: JOBS };
        assert_eq!(
            report(&SPEC, &argv, &error).location,
            Some(ArgvSpan {
                index: 1,
                start: 0,
                end: 6,
            })
        );
    }

    #[test]
    fn a_repeated_missing_flag_points_at_the_occurrence_the_parser_refused() {
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("--jobs"),
            std::ffi::OsString::from("4"),
            std::ffi::OsString::from("--jobs"),
        ];
        let argv = owned
            .iter()
            .map(|word| word.as_os_str())
            .collect::<Vec<_>>();
        let error = Error::MissingFlagValue { flag: JOBS };
        assert_eq!(
            report(&SPEC, &argv, &error).location,
            Some(ArgvSpan {
                index: 3,
                start: 0,
                end: 6,
            })
        );
    }

    #[test]
    fn view_reports_map_invalid_values_back_to_the_original_argv() {
        static VIEW: ViewMeta = ViewMeta {
            id: "runner",
            name: "runner",
            bin: "runner",
            root: "use",
            all_globals: false,
            globals: &[],
        };

        let invalid_owned = [
            std::ffi::OsString::from("runner"),
            std::ffi::OsString::from("--jobs=wat"),
        ];
        let invalid_argv = invalid_owned
            .iter()
            .map(|word| word.as_os_str())
            .collect::<Vec<_>>();
        let invalid = Error::InvalidValue(Box::new(crate::InvalidValue {
            name: "jobs",
            value: "wat".to_string(),
            reason: "invalid digit found in string".to_string(),
        }));
        assert_eq!(
            report_view(&SPEC, &invalid_argv, &invalid, &VIEW).location,
            Some(ArgvSpan {
                index: 1,
                start: 7,
                end: 10,
            })
        );

        let choice_owned = [
            std::ffi::OsString::from("runner"),
            std::ffi::OsString::from("tool"),
            std::ffi::OsString::from("fish"),
        ];
        let choice_argv = choice_owned
            .iter()
            .map(|word| word.as_os_str())
            .collect::<Vec<_>>();
        let choice = Error::InvalidChoice {
            name: "SHELLS",
            choices: &["bash", "zsh"],
        };
        assert_eq!(
            report_view(&SPEC, &choice_argv, &choice, &VIEW).location,
            Some(ArgvSpan {
                index: 2,
                start: 0,
                end: 4,
            })
        );
    }

    #[test]
    fn the_usage_line_is_the_one_the_help_prints() {
        // Not clap's, which spells a usage line its own way. An error that disagrees with the
        // help about how a command is written is worse than one that disagrees with clap.
        let message = rendered(&["use"], Error::UnknownFlag { token: b"--fore" });
        let line = message
            .lines()
            .find_map(|l| l.strip_prefix("Usage: "))
            .expect("a usage line");
        assert_eq!(line, crate::help::usage_line(&["ex", "use"], &USE_META));
    }

    #[test]
    fn a_missing_group_lists_value_taking_members_completely() {
        static FILE_TABLE: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "file",
            longs: &["file"],
            takes_value: true,
            ..FlagDef::BOOL
        }];
        static FILE_META: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FILE_TABLE,
            [FlagMetaDef {
                value_name: Some("PATH"),
                ..FlagMetaDef::EMPTY
            }]
        );
        static ROOT: Command = Command {
            name: "grouped",
            flag_tables: &[&FILE_TABLE],
            ..Command::EMPTY
        };
        static META: CommandMeta = CommandMeta {
            cmd: &ROOT,
            flag_meta_tables: &[&FILE_META],
            ..CommandMeta::EMPTY
        };
        static SPEC: Spec = Spec {
            name: "grouped",
            bin: Some("grouped"),
            root: &META,
            ..Spec::EMPTY
        };
        let message = render(
            &SPEC,
            &[],
            &Error::MissingGroup {
                group: "input",
                members: &["--file"],
            },
            Style::PLAIN,
        );
        assert!(message.contains("  --file <PATH>"), "{message}");
    }

    #[test]
    fn a_missing_subcommand_prints_the_choices() {
        let message = rendered(&[], Error::MissingSubcommand);
        assert!(message.contains("Commands:"), "{message}");
        assert!(message.contains("use"), "{message}");
        assert!(message.contains("user"), "{message}");
        assert!(!message.contains("requires a subcommand"), "{message}");

        let coloured = render(&SPEC, &[], &Error::MissingSubcommand, Style::COLOURED);
        assert!(
            coloured.contains("\u{1b}[1;33mCommands:\u{1b}[0m"),
            "{coloured}"
        );
    }

    #[test]
    fn a_view_missing_subcommand_prints_the_promoted_choices() {
        static CHILD: Command = Command {
            name: "child",
            ..Command::EMPTY
        };
        static RUN: Command = Command {
            name: "run",
            subcommands: &[&CHILD],
            ..Command::EMPTY
        };
        static HOST: Command = Command {
            name: "host",
            subcommands: &[&RUN],
            ..Command::EMPTY
        };
        static CHILD_META: CommandMeta = CommandMeta {
            cmd: &CHILD,
            about: Some("Do the child thing"),
            ..CommandMeta::EMPTY
        };
        static RUN_META: CommandMeta = CommandMeta {
            cmd: &RUN,
            subcommands: &[&CHILD_META],
            ..CommandMeta::EMPTY
        };
        static HOST_META: CommandMeta = CommandMeta {
            cmd: &HOST,
            subcommands: &[&RUN_META],
            ..CommandMeta::EMPTY
        };
        static VIEW: ViewMeta = ViewMeta {
            id: "runner",
            name: "runner",
            bin: "runner",
            root: "run",
            all_globals: false,
            globals: &[],
        };
        static VIEW_SPEC: Spec = Spec {
            name: "host",
            bin: Some("host"),
            root: &HOST_META,
            views: &[VIEW],
            ..Spec::EMPTY
        };

        let message = render_view(
            &VIEW_SPEC,
            &[std::ffi::OsStr::new("runner")],
            &Error::MissingSubcommand,
            Style::PLAIN,
            &VIEW,
        );
        assert!(message.contains("Usage: runner"), "{message}");
        assert!(message.contains("Commands:"), "{message}");
        assert!(message.contains("child"), "{message}");
        assert!(!message.contains("requires a subcommand"), "{message}");
    }

    #[test]
    fn a_missing_value_names_what_it_wanted() {
        // No usage block: the shape of the command line was right, one value was missing — which
        // is the distinction clap draws too.
        assert_eq!(
            rendered(&["use"], Error::MissingFlagValue { flag: JOBS }),
            "error: a value is required for '--jobs <JOBS>' but none was supplied\n\
             \n\
             For more information, try '--help'.\n"
        );
    }

    #[test]
    fn a_word_where_a_subcommand_was_expected_says_so() {
        // The root has subcommands, so an unexpected word there is an unrecognized subcommand;
        // inside `use`, which has none, the same error is an unexpected argument.
        let at_root = rendered(&[], Error::UnexpectedArg { token: b"nonesuch" });
        assert!(
            at_root.starts_with("error: unrecognized subcommand 'nonesuch'"),
            "{at_root}"
        );
        let in_use = rendered(&["use"], Error::UnexpectedArg { token: b"extra" });
        assert!(
            in_use.starts_with("error: unexpected argument 'extra' found"),
            "{in_use}"
        );
    }

    #[test]
    fn a_required_argument_is_listed_the_way_clap_lists_it() {
        assert_eq!(
            rendered(&["use"], Error::MissingRequired { name: "<TOOL>" }),
            "error: the following required arguments were not provided:\n  \
             <TOOL>\n\
             \n\
             Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…\n\
             \n\
             For more information, try '--help'.\n"
        );
    }

    #[test]
    fn colour_is_the_same_codes_clap_uses() {
        // Measured from clap 4 rather than remembered: bold red for `error:`, yellow for what was
        // typed, bold underline for `Usage:`, bold for what to type.
        let owned = [std::ffi::OsString::from("use")];
        let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|o| o.as_os_str()).collect();
        let message = render(
            &SPEC,
            &argv,
            &Error::UnknownFlag { token: b"--fore" },
            Style::COLOURED,
        );
        assert!(
            message.starts_with("\u{1b}[1m\u{1b}[31merror:\u{1b}[0m"),
            "{message:?}"
        );
        assert!(message.contains("\u{1b}[33m--fore\u{1b}[0m"), "{message:?}");
        assert!(
            message.contains("\u{1b}[1m\u{1b}[4mUsage:\u{1b}[0m"),
            "{message:?}"
        );
        // And nothing at all when plain, which is what a pipe or a test gets.
        assert!(!rendered(&["use"], Error::UnknownFlag { token: b"--fore" }).contains('\u{1b}'));
    }

    #[test]
    fn a_help_request_renders_nothing() {
        // It is not a failure, and a caller that reaches here with one has skipped handling it —
        // which a message would hide rather than help.
        assert_eq!(
            rendered(
                &["use"],
                Error::Help {
                    cmd: &USE,
                    long: true
                }
            ),
            ""
        );
    }
    #[test]
    fn a_name_is_spelled_the_way_the_help_spells_it() {
        // One rule, taken from `help` rather than decided again here: an error and the page above
        // it describing the same argument differently is the confusing kind of inconsistency.
        let message = rendered(&["use"], Error::MissingRequired { name: "TOOL" });
        assert!(message.contains("  <TOOL>"), "{message}");

        // A variadic keeps its ellipsis, exactly as the usage line writes it.
        let message = rendered(
            &["use"],
            Error::VarTooFew {
                name: "SHELLS",
                min: 2,
                got: 1,
            },
        );
        assert!(message.contains("'[SHELLS]…'"), "{message}");

        // And a *flag* is spelled with its dashes: the spec calls it `jobs`, a user reads
        // `--jobs`.
        let message = rendered(&["use"], Error::MissingRequired { name: "jobs" });
        assert!(message.contains("  --jobs"), "{message}");

        let message = rendered(&["use"], Error::DuplicateFlag { name: "jobs" });
        assert!(
            message.contains("the argument '--jobs' cannot be used multiple times"),
            "{message}"
        );

        // Every variant, not most of them. These two printed the spec's name while the ones
        // directly above and below them did not, so one argument could appear two ways in two
        // messages from the same command — and clap writes the dashes here too:
        //
        //     error: the argument '--force' cannot be used with '--jobs <JOBS>'
        let message = rendered(
            &["use"],
            Error::ConflictingFlags {
                name: "force",
                other: "jobs",
            },
        );
        assert!(
            message.contains("the argument '--force' cannot be used with '--jobs'"),
            "{message}"
        );

        let message = rendered(&["use"], Error::ArgRequiresDoubleDash { arg: SHELLS });
        assert!(
            message.contains("'[SHELLS]…' can only be given"),
            "{message}"
        );
    }

    #[test]
    fn the_value_named_is_the_one_that_was_refused() {
        // A variadic given several values: the check refuses the first that is not allowed, so
        // naming whichever came last would name a value that is perfectly good and leave the
        // wrong one unmentioned.
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("node"),
            std::ffi::OsString::from("fsh"),
            std::ffi::OsString::from("zsh"),
        ];
        let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|o| o.as_os_str()).collect();
        let message = render(
            &SPEC,
            &argv,
            &Error::InvalidChoice {
                name: "SHELLS",
                choices: &["bash", "zsh"],
            },
            Style::PLAIN,
        );
        // The first line names the value, so assert on that line alone: the tip below it lists
        // every choice, `zsh` among them, and a whole-message search cannot tell the two apart.
        assert!(
            message.starts_with("error: invalid value 'fsh' for '[SHELLS]…'"),
            "named a value that was fine: {message}"
        );
    }

    #[test]
    fn a_view_recovers_the_choice_value_from_the_canonical_parse() {
        static VIEW: ViewMeta = ViewMeta {
            id: "runner",
            name: "runner",
            bin: "runner",
            root: "use",
            all_globals: false,
            globals: &[],
        };
        static VIEW_SPEC: Spec = Spec {
            views: &[VIEW],
            ..SPEC
        };
        let argv = [std::ffi::OsStr::new("runner"), std::ffi::OsStr::new("nod")];
        let message = render_view(
            &VIEW_SPEC,
            &argv,
            &Error::InvalidChoice {
                name: "TOOL",
                choices: &["node", "python"],
            },
            Style::PLAIN,
            &VIEW,
        );
        assert!(
            message.contains("invalid value 'nod' for '<TOOL>'"),
            "{message}"
        );
        assert!(
            message.contains("tip: a similar value exists: 'node'"),
            "{message}"
        );
    }

    #[test]
    fn a_near_miss_is_suggested_the_way_clap_suggests_one() {
        let message = rendered(&["use"], Error::UnknownFlag { token: b"--fore" });
        assert_eq!(
            message,
            "error: unexpected argument '--fore' found\n\
             \n\
             \x20 tip: a similar argument exists: '--force'\n\
             \n\
             Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…\n\
             \n\
             For more information, try '--help'.\n"
        );
    }

    #[test]
    fn a_value_attached_to_a_flag_is_not_part_of_its_name() {
        // `--fore=1`. The parser splits on the `=` before looking the name up, so the flag the
        // user named is `--fore` and an error about `--fore=1` is about something nobody typed.
        //
        // Both halves matter, and clap 4 was run to check both rather than remembered:
        //
        //     error: unexpected argument '--fore' found
        //       tip: a similar argument exists: '--force'
        //
        // The tip is the half that would have gone quietly: `fore=1` against `force` falls under
        // the 0.7 bar, so leaving the value on loses the suggestion exactly where a mistyped
        // value-taking flag is most likely to be written.
        assert_eq!(
            rendered(&["use"], Error::UnknownFlag { token: b"--fore=1" }),
            "error: unexpected argument '--fore' found\n\
             \n\
             \x20 tip: a similar argument exists: '--force'\n\
             \n\
             Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…\n\
             \n\
             For more information, try '--help'.\n"
        );

        // A short cluster is refused whole — `-xy` is not `-x` with a `y` attached — and clap
        // keeps the `=` in a short flag's value, so the rule is for long flags only.
        let message = rendered(&["use"], Error::UnknownFlag { token: b"-j=4" });
        assert!(
            message.starts_with("error: unexpected argument '-j=4' found"),
            "{message}"
        );
    }

    #[test]
    fn a_negation_is_suggested_like_any_other_spelling() {
        // `--no-force` is a name the parser accepts, through `find_negation`, and one the
        // completions already offer. Scoring only `longs` left it out, so a near miss of a name
        // that works got silence — and clap, which has no separate notion of a negation and
        // sees two arguments, suggests it. Measured:
        //
        //     error: unexpected argument '--no-colr' found
        //       tip: a similar argument exists: '--no-color'
        let message = rendered(
            &["use"],
            Error::UnknownFlag {
                token: b"--no-forc",
            },
        );
        assert!(
            message.contains("tip: a similar argument exists: '--no-force'"),
            "{message}"
        );

        // And the plain form is still found, which is the half that already worked.
        let message = rendered(&["use"], Error::UnknownFlag { token: b"--fore" });
        assert!(
            message.contains("tip: a similar argument exists: '--force'"),
            "{message}"
        );
    }

    #[test]
    fn nothing_is_suggested_when_nothing_is_close() {
        // Offering `--force` for `--zzz` is worse than offering nothing: a user reads a tip as
        // the CLI having understood them. clap's threshold, so clap's silence about spelling.
        // What is left is the separator tip, for the same reason: with no flag close to it, a
        // word this command refused is as likely to have been a value as a mistake. clap 4 was
        // run to check, not remembered.
        assert_eq!(
            rendered(&["use"], Error::UnknownFlag { token: b"--zzz" }),
            "error: unexpected argument '--zzz' found\n\
             \n\
             \x20 tip: to pass '--zzz' as a value, use '-- --zzz'\n\
             \n\
             Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…\n\
             \n\
             For more information, try '--help'.\n"
        );
    }

    /// <https://github.com/jdx/mise/discussions/13196> is what this is for: a shell that eats the
    /// separator leaves `mise exec pnpm --version`, and the message a user got named `--verbose`
    /// and nothing else. The flag they typed was never meant for mise.
    #[test]
    fn a_command_that_collects_a_command_line_offers_the_separator_too() {
        // `exec` takes its values only after `--`, so both readings are live at once: a near
        // miss on one of its own flags, and a flag meant for whatever it runs. clap prints both
        // here and only the spelling on an ordinary command; this is that rule, either way.
        assert_eq!(
            rendered(&["exec"], Error::UnknownFlag { token: b"--fore" }),
            "error: unexpected argument '--fore' found\n\
             \n\
             \x20 tip: a similar argument exists: '--force'\n\
             \x20 tip: to pass '--fore' as a value, use '-- --fore'\n\
             \n\
             Usage: ex exec [-f --force] <-- COMMAND>…\n\
             \n\
             For more information, try '--help'.\n"
        );

        // An ordinary command keeps the spelling alone. Without this the pair above says only
        // that a tip appeared, not that it appeared where clap puts it.
        let ordinary = rendered(&["use"], Error::UnknownFlag { token: b"--fore" });
        assert!(
            ordinary.contains("tip: a similar argument exists: '--force'"),
            "{ordinary}"
        );
        assert!(!ordinary.contains("to pass"), "{ordinary}");
    }

    /// A user who has already typed one separator knows about them; a second refusal past it is
    /// a real mistake, and repeating the advice they just took reads as the CLI not listening.
    #[test]
    fn the_separator_is_not_suggested_once_it_has_been_given() {
        let owned = [
            std::ffi::OsString::from("exec"),
            std::ffi::OsString::from("--"),
            std::ffi::OsString::from("--zzz"),
        ];
        let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|word| word.as_os_str()).collect();
        let message = render(
            &SPEC,
            &argv,
            &Error::UnknownFlag {
                token: argv[2].as_encoded_bytes(),
            },
            Style::PLAIN,
        );
        assert!(!message.contains("to pass"), "{message}");
    }

    /// `render` and `report` are public and accept an error an embedding built itself, whose
    /// token shares no storage with argv. Locating it by storage alone then found nothing, the
    /// scan fell back to the whole of argv, and a `--` standing *after* the refused flag was
    /// read as standing before it — withholding the tip on the strength of a separator the user
    /// had not reached yet.
    #[test]
    fn a_separator_later_on_the_line_does_not_count_as_already_given() {
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("--zzz"),
            std::ffi::OsString::from("--"),
            std::ffi::OsString::from("tail"),
        ];
        let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|word| word.as_os_str()).collect();
        // A standalone literal, the way an embedding constructing its own error would have it,
        // rather than the slice of argv the parser hands back.
        let message = render(
            &SPEC,
            &argv,
            &Error::UnknownFlag { token: b"--zzz" },
            Style::PLAIN,
        );
        assert!(
            message.contains("to pass '--zzz' as a value, use '-- --zzz'"),
            "{message}"
        );

        // And the other direction through the same path: a separator that really does stand
        // ahead of the refused word still counts, so matching the word is what makes both
        // answers right rather than one of them merely defaulting.
        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("--"),
            std::ffi::OsString::from("--zzz"),
        ];
        let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|word| word.as_os_str()).collect();
        let message = render(
            &SPEC,
            &argv,
            &Error::UnknownFlag { token: b"--zzz" },
            Style::PLAIN,
        );
        assert!(!message.contains("to pass"), "{message}");
    }

    /// An embedding's error carries the word, not which occurrence of it. Answering for the
    /// first is what makes the question "does a separator stand ahead of every one of them",
    /// which has a defensible answer where "which one did they mean" does not.
    #[test]
    fn a_repeated_word_is_answered_for_every_occurrence_of_it() {
        let render_literal = |words: &[&str]| {
            let owned: Vec<std::ffi::OsString> =
                words.iter().map(std::ffi::OsString::from).collect();
            let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|word| word.as_os_str()).collect();
            render(
                &SPEC,
                &argv,
                &Error::UnknownFlag { token: b"--zzz" },
                Style::PLAIN,
            )
        };

        // Split across the separator: the first occurrence has none ahead of it, so the tip
        // stands. The user may have meant the later one and already know, which costs them a
        // line they can ignore -- against withholding the answer from someone who does not.
        let split = render_literal(&["use", "--zzz", "--", "--zzz"]);
        assert!(split.contains("to pass '--zzz' as a value"), "{split}");

        // All of them past the separator: now it really is ahead of every candidate, whichever
        // one the error meant, and the tip would be telling the user what they already did.
        let after = render_literal(&["use", "--", "--zzz", "--zzz"]);
        assert!(!after.contains("to pass"), "{after}");
    }

    /// Nowhere to put a value means no value to suggest. `user` takes no positionals at all.
    #[test]
    fn the_separator_is_not_suggested_where_nothing_takes_a_value() {
        let message = rendered(&["user"], Error::UnknownFlag { token: b"--zzz" });
        assert!(!message.contains("to pass"), "{message}");
    }

    #[test]
    fn the_scores_are_the_ones_clap_would_compute() {
        // Spot values for the algorithm itself, so a rewrite cannot quietly change which words
        // count as similar. `fore` against `force` is the ordinary case: five of six characters,
        // in order.
        assert!(
            (jaro("fore", "force") - 0.933).abs() < 0.001,
            "{}",
            jaro("fore", "force")
        );
        assert_eq!(jaro("same", "same"), 1.0);
        assert_eq!(jaro("", ""), 1.0);
        assert_eq!(jaro("abc", ""), 0.0);
        // No characters in common at all.
        assert_eq!(jaro("abc", "xyz"), 0.0);

        // And *no* prefix bonus, which is the whole difference from Jaro-Winkler: Jaro counts
        // matching characters and their order, not where the agreement falls, so dropping a
        // word's last letter and dropping its first score alike. Under Winkler the first would
        // win, and a different set of words would clear the bar than clap's.
        assert_eq!(jaro("forc", "force"), jaro("orce", "force"));
    }

    #[test]
    fn a_subcommand_and_a_value_get_the_same_treatment() {
        // Two are close, so the plural — and in clap's order, which is ascending by score, so
        // the *closest* comes last. That reads oddly and is what clap does.
        let message = rendered(&[], Error::UnexpectedArg { token: b"usse" });
        assert!(
            message.contains("tip: some similar subcommands exist: 'user', 'use'"),
            "{message}"
        );

        // The singular is covered by the flag and value cases in this module, which name one
        // each — here both commands begin `us`, so anything close to one is close to both.

        let owned = [
            std::ffi::OsString::from("use"),
            std::ffi::OsString::from("nod"),
        ];
        let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|o| o.as_os_str()).collect();
        let message = render(
            &SPEC,
            &argv,
            &Error::InvalidChoice {
                name: "TOOL",
                choices: &["node", "python"],
            },
            Style::PLAIN,
        );
        assert!(
            message.contains("invalid value 'nod' for '<TOOL>'"),
            "{message}"
        );
        assert!(
            message.contains("tip: a similar value exists: 'node'"),
            "{message}"
        );
    }

    #[test]
    fn a_global_flag_is_suggested_inside_a_subcommand() {
        // What the parser would have accepted there is what should be suggested there — the same
        // rule the completions follow, for the same reason.
        let message = rendered(&["use"], Error::UnknownFlag { token: b"--quie" });
        assert!(
            message.contains("tip: a similar argument exists: '--quiet'"),
            "{message}"
        );
    }
    #[test]
    fn a_dash_prefixed_word_is_a_flag_even_where_subcommands_exist() {
        // The root has subcommands, so a bare word there is a subcommand — but `--forc` is not a
        // subcommand anybody could have meant, and saying "unrecognized subcommand" answers a
        // question the user did not ask. It happens on exactly the commands where the mistake is
        // easiest to make.
        let message = rendered(&[], Error::UnexpectedArg { token: b"--quie" });
        assert!(
            message.starts_with("error: unexpected argument '--quie' found"),
            "{message}"
        );
        assert!(
            message.contains("tip: a similar argument exists: '--quiet'"),
            "{message}"
        );
        assert!(!message.contains("subcommand"), "{message}");

        // A bare word is still a subcommand, which is the other half of the same rule.
        let message = rendered(&[], Error::UnexpectedArg { token: b"usse" });
        assert!(
            message.starts_with("error: unrecognized subcommand 'usse'"),
            "{message}"
        );

        // A lone `-` is a word, not a flag: it is what several tools spell "standard input".
        let message = rendered(&[], Error::UnexpectedArg { token: b"-" });
        assert!(
            message.starts_with("error: unrecognized subcommand '-'"),
            "{message}"
        );
    }
    #[test]
    fn a_siblings_global_is_not_offered_here() {
        // `user` declares a global; it is a sibling of `use`, never an ancestor, so the parser
        // would refuse `--local` inside `use`. A tip naming a flag that does not work is worse
        // than no tip — and the first version of this walked the whole tree, collecting globals
        // from every branch it passed through.
        let message = rendered(&["use"], Error::UnknownFlag { token: b"--locl" });
        assert!(!message.contains("a similar argument exists"), "{message}");

        // Inside `user` itself it is offered, which is what makes the absence above a rule
        // rather than an oversight.
        let message = rendered(&["user"], Error::UnknownFlag { token: b"--locl" });
        assert!(
            message.contains("tip: a similar argument exists: '--local'"),
            "{message}"
        );

        // And the root's global still reaches a subcommand, which is the case globals exist for.
        let message = rendered(&["use"], Error::UnknownFlag { token: b"--quie" });
        assert!(
            message.contains("tip: a similar argument exists: '--quiet'"),
            "{message}"
        );

        // An ancestor's *non*-global flag does not: the root declares `--setup` for itself, and
        // the parser would refuse it inside `use` exactly as it refuses a sibling's.
        let message = rendered(&["use"], Error::UnknownFlag { token: b"--setu" });
        assert!(!message.contains("a similar argument exists"), "{message}");
        let message = rendered(&[], Error::UnknownFlag { token: b"--setu" });
        assert!(
            message.contains("tip: a similar argument exists: '--setup'"),
            "{message}"
        );
    }

    /// Every message shape, plain and coloured, pinned byte for byte.
    ///
    /// The other tests here look for the part of a message they are about; this one holds the
    /// whole of each, so a change to how the text is assembled cannot move a space, a newline, or
    /// an escape code without failing. Escapes are shown as `^[` to keep the expectation readable.
    fn every_shape(style: Style) -> String {
        static EQUALS_TABLE: FlagTable<'static> = crate::flag_table![FlagDef {
            key: 9,
            name: "mode",
            longs: &["mode"],
            require_equals: true,
            ..FlagDef::VALUE
        }];
        let equals = FlagRef::new(&EQUALS_TABLE, 0);
        let cases: Vec<(&[&str], Error<'static, 'static>)> = vec![
            (&["use"], Error::UnknownFlag { token: b"--fore" }),
            (&["use"], Error::UnknownFlag { token: b"--zzz" }),
            (&["exec"], Error::UnknownFlag { token: b"--fore" }),
            (&["user"], Error::UnknownFlag { token: b"--zzz" }),
            (&[], Error::UnexpectedArg { token: b"usse" }),
            (&[], Error::UnexpectedArg { token: b"usr" }),
            (&[], Error::UnexpectedArg { token: b"zzz" }),
            (&[], Error::UnexpectedArg { token: b"--quie" }),
            (&["use"], Error::UnexpectedArg { token: b"extra" }),
            (&["use"], Error::SubcommandConflict { subcommand: &USE }),
            (&["use"], Error::MissingRequired { name: "TOOL" }),
            (&["use"], Error::DuplicateFlag { name: "jobs" }),
            (&["use"], Error::MissingFlagValue { flag: JOBS }),
            (&["use"], Error::MissingFlagValue { flag: FORCE }),
            (&["use"], Error::MissingFlagValue { flag: equals }),
            (
                &["use", "tool", "bash", "zssh"],
                Error::InvalidChoice {
                    name: "SHELLS",
                    choices: &["bash", "zsh"],
                },
            ),
            (
                &["use"],
                Error::InvalidChoice {
                    name: "SHELLS",
                    choices: &["bash", "zsh"],
                },
            ),
            (
                &["use", "--jobs", "wat"],
                Error::InvalidValue(Box::new(crate::InvalidValue {
                    name: "jobs",
                    value: "wat".to_string(),
                    reason: "invalid digit found in string".to_string(),
                })),
            ),
            (
                &["use"],
                Error::MissingGroup {
                    group: "input",
                    members: &["--jobs", "-f", "--no-force", "--elsewhere"],
                },
            ),
            (
                &["use"],
                Error::ConflictingFlags {
                    name: "force",
                    other: "jobs",
                },
            ),
            (
                &["use"],
                Error::VarTooFew {
                    name: "SHELLS",
                    min: 2,
                    got: 1,
                },
            ),
            (
                &["use"],
                Error::VarTooMany {
                    name: "SHELLS",
                    max: 1,
                    got: 3,
                },
            ),
            (&["exec"], Error::ArgRequiresDoubleDash { arg: CMDLINE }),
            (&["use"], Error::TooDeep),
        ];
        let mut all = String::new();
        for (words, error) in cases {
            let owned: Vec<std::ffi::OsString> =
                words.iter().map(std::ffi::OsString::from).collect();
            let argv: Vec<&std::ffi::OsStr> = owned.iter().map(|o| o.as_os_str()).collect();
            all.push_str(&render(&SPEC, &argv, &error, style));
            all.push_str("----\n");
        }
        // The same shapes through a view, where the usage line and the names are the promoted
        // command's rather than the host's.
        static VIEW: ViewMeta = ViewMeta {
            id: "runner",
            name: "runner",
            bin: "runner",
            root: "use",
            all_globals: true,
            globals: &[],
        };
        static VIEW_SPEC: Spec = Spec {
            views: &[VIEW],
            ..SPEC
        };
        let view_cases: Vec<(&[&str], Error<'static, 'static>)> = vec![
            (
                &["runner", "--fore"],
                Error::UnknownFlag { token: b"--fore" },
            ),
            (
                &["runner", "--quie"],
                Error::UnknownFlag { token: b"--quie" },
            ),
            (&["runner"], Error::MissingRequired { name: "TOOL" }),
            (
                &["runner", "tool", "zssh"],
                Error::InvalidChoice {
                    name: "SHELLS",
                    choices: &["bash", "zsh"],
                },
            ),
        ];
        for (words, error) in view_cases {
            let argv: Vec<&std::ffi::OsStr> = words.iter().map(std::ffi::OsStr::new).collect();
            all.push_str(&render_view(&VIEW_SPEC, &argv, &error, style, &VIEW));
            all.push_str("----\n");
        }
        all.replace('\u{1b}', "^[")
    }

    #[test]
    fn a_warning_is_coloured_like_a_failure() {
        use crate::warn::Warning;
        let warnings = [
            Warning::flag("--old", None, None, Some("2.0.0")),
            Warning::flag("--old", Some("use --new"), None, None),
            Warning::env("OLD_TOKEN", Some("APP_TOKEN")),
        ];
        assert_eq!(
            render_warnings(&warnings, Style::PLAIN),
            "warning: --old is deprecated, removed at 2.0.0\n\
             warning: --old is deprecated: use --new\n\
             warning: OLD_TOKEN is deprecated: use APP_TOKEN\n",
        );
        assert_eq!(
            render_warnings(&warnings, Style::COLOURED).replace('\u{1b}', "^["),
            "^[[1m^[[33mwarning:^[[0m ^[[33m--old^[[0m is deprecated, removed at ^[[1m2.0.0^[[0m\n\
             ^[[1m^[[33mwarning:^[[0m ^[[33m--old^[[0m is deprecated: use --new\n\
             ^[[1m^[[33mwarning:^[[0m ^[[33mOLD_TOKEN^[[0m is deprecated: use ^[[32mAPP_TOKEN^[[0m\n",
        );
    }

    #[test]
    fn every_message_is_unchanged_plain() {
        let got = every_shape(Style::PLAIN);
        assert_eq!(got, EVERY_SHAPE_PLAIN, "\n{got}");
    }

    #[test]
    fn every_message_is_unchanged_coloured() {
        let got = every_shape(Style::COLOURED);
        assert_eq!(got, EVERY_SHAPE_COLOURED, "\n{got}");
    }

    const EVERY_SHAPE_PLAIN: &str = r#"error: unexpected argument '--fore' found

  tip: a similar argument exists: '--force'

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: unexpected argument '--zzz' found

  tip: to pass '--zzz' as a value, use '-- --zzz'

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: unexpected argument '--fore' found

  tip: a similar argument exists: '--force'
  tip: to pass '--fore' as a value, use '-- --fore'

Usage: ex exec [-f --force] <-- COMMAND>…

For more information, try '--help'.
----
error: unexpected argument '--zzz' found

Usage: ex user [--local]

For more information, try '--help'.
----
error: unrecognized subcommand 'usse'

  tip: some similar subcommands exist: 'user', 'use'

Usage: ex [--quiet] [--setup] [SUBCOMMAND]

For more information, try '--help'.
----
error: unrecognized subcommand 'usr'

  tip: some similar subcommands exist: 'use', 'user'

Usage: ex [--quiet] [--setup] [SUBCOMMAND]

For more information, try '--help'.
----
error: unrecognized subcommand 'zzz'

Usage: ex [--quiet] [--setup] [SUBCOMMAND]

For more information, try '--help'.
----
error: unexpected argument '--quie' found

  tip: a similar argument exists: '--quiet'

Usage: ex [--quiet] [--setup] [SUBCOMMAND]

For more information, try '--help'.
----
error: unexpected argument 'extra' found

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: the subcommand 'use' cannot be used with arguments on its parent command

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: the following required arguments were not provided:
  <TOOL>

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: the argument '--jobs' cannot be used multiple times

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: a value is required for '--jobs <JOBS>' but none was supplied

For more information, try '--help'.
----
error: a value is required for '--force <force>' but none was supplied

For more information, try '--help'.
----
error: equal sign is needed when assigning values to '--mode=<mode>'

For more information, try '--help'.
----
error: invalid value 'zssh' for '[SHELLS]…'
  [possible values: bash, zsh]

  tip: a similar value exists: 'zsh'

For more information, try '--help'.
----
error: invalid value for '[SHELLS]…'
  [possible values: bash, zsh]

For more information, try '--help'.
----
error: invalid value 'wat' for '--jobs': invalid digit found in string

For more information, try '--help'.
----
error: one of the following required arguments was not provided (input):
  --jobs <JOBS>
  --force
  --force
  --elsewhere

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: the argument '--force' cannot be used with '--jobs'

Usage: ex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: 2 values required for '[SHELLS]…' but 1 were provided

For more information, try '--help'.
----
error: 1 values allowed for '[SHELLS]…' but 3 were provided

For more information, try '--help'.
----
error: '<-- COMMAND>…' can only be given after '--'

Usage: ex exec [-f --force] <-- COMMAND>…

For more information, try '--help'.
----
error: this command line nests deeper than the parser goes

For more information, try '--help'.
----
error: unexpected argument '--fore' found

  tip: a similar argument exists: '--force'

Usage: runner [FLAGS] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: unexpected argument '--quie' found

  tip: a similar argument exists: '--quiet'

Usage: runner [FLAGS] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: the following required arguments were not provided:
  <TOOL>

Usage: runner [FLAGS] <TOOL> [SHELLS]…

For more information, try '--help'.
----
error: invalid value 'zssh' for '[SHELLS]…'
  [possible values: bash, zsh]

  tip: a similar value exists: 'zsh'

For more information, try '--help'.
----
"#;

    const EVERY_SHAPE_COLOURED: &str = r#"^[[1m^[[31merror:^[[0m unexpected argument '^[[33m--fore^[[0m' found

  ^[[32mtip:^[[0m a similar argument exists: '^[[32m--force^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unexpected argument '^[[33m--zzz^[[0m' found

  ^[[32mtip:^[[0m to pass '^[[33m--zzz^[[0m' as a value, use '^[[32m-- --zzz^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unexpected argument '^[[33m--fore^[[0m' found

  ^[[32mtip:^[[0m a similar argument exists: '^[[32m--force^[[0m'
  ^[[32mtip:^[[0m to pass '^[[33m--fore^[[0m' as a value, use '^[[32m-- --fore^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex exec [-f --force] <-- COMMAND>…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unexpected argument '^[[33m--zzz^[[0m' found

^[[1m^[[4mUsage:^[[0m ^[[1mex user [--local]^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unrecognized subcommand '^[[33musse^[[0m'

  ^[[32mtip:^[[0m some similar subcommands exist: '^[[32muser^[[0m', '^[[32muse^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex [--quiet] [--setup] [SUBCOMMAND]^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unrecognized subcommand '^[[33musr^[[0m'

  ^[[32mtip:^[[0m some similar subcommands exist: '^[[32muse^[[0m', '^[[32muser^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex [--quiet] [--setup] [SUBCOMMAND]^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unrecognized subcommand '^[[33mzzz^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex [--quiet] [--setup] [SUBCOMMAND]^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unexpected argument '^[[33m--quie^[[0m' found

  ^[[32mtip:^[[0m a similar argument exists: '^[[32m--quiet^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex [--quiet] [--setup] [SUBCOMMAND]^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unexpected argument '^[[33mextra^[[0m' found

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m the subcommand '^[[33muse^[[0m' cannot be used with arguments on its parent command

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m the following required arguments were not provided:
  ^[[32m<TOOL>^[[0m

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m the argument '^[[33m--jobs^[[0m' cannot be used multiple times

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m a value is required for '^[[33m--jobs <JOBS>^[[0m' but none was supplied

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m a value is required for '^[[33m--force <force>^[[0m' but none was supplied

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m equal sign is needed when assigning values to '^[[33m--mode=<mode>^[[0m'

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m invalid value '^[[33mzssh^[[0m' for '^[[1m[SHELLS]…^[[0m'
  [possible values: ^[[32mbash^[[0m, ^[[32mzsh^[[0m]

  ^[[32mtip:^[[0m a similar value exists: '^[[32mzsh^[[0m'

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m invalid value for '^[[1m[SHELLS]…^[[0m'
  [possible values: ^[[32mbash^[[0m, ^[[32mzsh^[[0m]

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m invalid value '^[[33mwat^[[0m' for '^[[1m--jobs^[[0m': invalid digit found in string

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m one of the following required arguments was not provided (input):
  ^[[32m--jobs <JOBS>^[[0m
  ^[[32m--force^[[0m
  ^[[32m--force^[[0m
  ^[[32m--elsewhere^[[0m

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m the argument '^[[33m--force^[[0m' cannot be used with '^[[33m--jobs^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex use [-f --force] [--jobs <JOBS>] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m 2 values required for '^[[1m[SHELLS]…^[[0m' but 1 were provided

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m 1 values allowed for '^[[1m[SHELLS]…^[[0m' but 3 were provided

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m '^[[1m<-- COMMAND>…^[[0m' can only be given after '^[[1m--^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mex exec [-f --force] <-- COMMAND>…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m this command line nests deeper than the parser goes

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unexpected argument '^[[33m--fore^[[0m' found

  ^[[32mtip:^[[0m a similar argument exists: '^[[32m--force^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mrunner [FLAGS] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m unexpected argument '^[[33m--quie^[[0m' found

  ^[[32mtip:^[[0m a similar argument exists: '^[[32m--quiet^[[0m'

^[[1m^[[4mUsage:^[[0m ^[[1mrunner [FLAGS] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m the following required arguments were not provided:
  ^[[32m<TOOL>^[[0m

^[[1m^[[4mUsage:^[[0m ^[[1mrunner [FLAGS] <TOOL> [SHELLS]…^[[0m

For more information, try '^[[1m--help^[[0m'.
----
^[[1m^[[31merror:^[[0m invalid value '^[[33mzssh^[[0m' for '^[[1m[SHELLS]…^[[0m'
  [possible values: ^[[32mbash^[[0m, ^[[32mzsh^[[0m]

  ^[[32mtip:^[[0m a similar value exists: '^[[32mzsh^[[0m'

For more information, try '^[[1m--help^[[0m'.
----
"#;

    #[test]
    fn view_missing_flag_value_preserves_custom_value_name() {
        static ROOT_FLAGS: FlagTable<'static> = crate::flag_table![FlagDef {
            key: 42,
            name: "config",
            longs: &["config"],
            global: true,
            ..FlagDef::VALUE
        }];
        static ROOT_FLAG_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &ROOT_FLAGS,
            [FlagMetaDef {
                value_name: Some("PATH"),
                ..FlagMetaDef::EMPTY
            }]
        );
        static SUB_FLAGS: FlagTable<'static> = crate::flag_table![FlagDef {
            key: 42,
            name: "format",
            longs: &["format"],
            ..FlagDef::VALUE
        }];
        static SUB_FLAG_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &SUB_FLAGS,
            [FlagMetaDef {
                value_name: Some("FMT"),
                ..FlagMetaDef::EMPTY
            }]
        );
        static SUB: Command<'static> = Command {
            name: "sub",
            flag_tables: &[&SUB_FLAGS],
            ..Command::EMPTY
        };
        static TOOL: Command<'static> = Command {
            name: "tool",
            subcommands: &[&SUB],
            ..Command::EMPTY
        };
        static ROOT: Command<'static> = Command {
            name: "app",
            flag_tables: &[&ROOT_FLAGS],
            subcommands: &[&TOOL],
            ..Command::EMPTY
        };
        static SUB_META: CommandMeta<'static> = CommandMeta {
            cmd: &SUB,
            flag_meta_tables: &[&SUB_FLAG_METAS],
            ..CommandMeta::EMPTY
        };
        static TOOL_META: CommandMeta<'static> = CommandMeta {
            cmd: &TOOL,
            subcommands: &[&SUB_META],
            ..CommandMeta::EMPTY
        };
        static ROOT_META: CommandMeta<'static> = CommandMeta {
            cmd: &ROOT,
            flag_meta_tables: &[&ROOT_FLAG_METAS],
            subcommands: &[&TOOL_META],
            ..CommandMeta::EMPTY
        };
        static SPEC: Spec<'static> = Spec {
            root: &ROOT_META,
            ..Spec::EMPTY
        };
        let view = ViewMeta {
            id: "tool-view",
            name: "tool-view",
            bin: "tool-view",
            root: "tool",
            all_globals: false,
            globals: &["--config"],
        };
        let argv = ["tool", "--config"].map(std::ffi::OsStr::new);
        let err = Error::MissingFlagValue {
            flag: ROOT.flags().next().expect("root flag"),
        };
        let rendered = render_view(&SPEC, &argv, &err, Style::PLAIN, &view);
        assert!(
            rendered.contains("--config <PATH>"),
            "view error should preserve value_name <PATH>, got:\n{rendered}"
        );
        let sub_argv = ["tool", "sub", "--config"].map(std::ffi::OsStr::new);
        let sub_rendered = render_view(&SPEC, &sub_argv, &err, Style::PLAIN, &view);
        assert!(
            sub_rendered.contains("--config <PATH>"),
            "nested view subcommand must not steal value_name from reused key <FMT>, got:\n{sub_rendered}"
        );
    }
}

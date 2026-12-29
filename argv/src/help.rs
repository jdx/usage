//! The one-line summary of how a command is invoked.
//!
//! `Usage: mise use [OPTIONS] <TOOL@VERSION>…` — the line at the top of `--help`, and the
//! first thing a CLI framework has to be able to produce.
//!
//! Built from the same `&'static` metadata a parse ignores, so a binary that never asks for
//! help pays nothing for being able to. Nothing here is on the hot path.
//!
//! # Matching usage-lib
//!
//! usage-lib renders this from a spec, through a tera template over a runtime model. This
//! crate cannot: there is no `Spec` at run time, only the tables. So the rules are
//! reimplemented, and the test that matters compares the two outputs over every command in
//! mise's real spec — 211 of them — because an adopter's help text changing is a visible
//! regression even when it is a small one.
//!
//! Where the two disagree the difference is recorded, in the same spirit as the parser's
//! corpus: usage-lib is the reference, and a divergence is a decision rather than an accident.

use std::borrow::Cow;

use crate::Command;
use crate::DoubleDash;
use crate::order::sort_by as sort_rows;
use crate::spec::{
    AdmonitionKind, AdmonitionMeta, ArgMetaIter, ArgMetaRef, CommandMeta, Example, FM_REQUIRED,
    FlagMeta, FlagMetaIter, FlagMetaRef, FlagMetaTable, Spec, ViewMeta,
};
use crate::strtab::{StrList, StrTableBuilder};
use crate::text::char_count;

mod template;
pub use template::STYLES;

/// Semantic colours for a help page, named in the same vocabulary as `{$…}` tags.
///
/// Each field is a style specification (`"cyan+bold"`, `"heading"`, `"bright-cyan"`).
/// Role names expand once: mapping `metavar` to `"heading"` uses the built-in
/// heading colour, not a remapped heading. The renderer still writes SGR directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Headings such as `Usage:` and `Options:`. Default `"heading"` (yellow + bold).
    pub heading: &'static str,
    /// Flag and option literals. Default `"option"` (green + bold).
    pub option: &'static str,
    /// Metavariables such as `<FILE>`. Default `"metavar"` (magenta + bold).
    pub metavar: &'static str,
    /// Subcommand names. Default `"command"` (green + bold).
    pub command: &'static str,
}

impl Palette {
    /// The built-in mapping: each role paints as itself.
    pub const DEFAULT: Palette = Palette {
        heading: "heading",
        option: "option",
        metavar: "metavar",
        command: "command",
    };

    /// Remap headings.
    pub const fn heading(mut self, spec: &'static str) -> Self {
        self.heading = spec;
        self
    }

    /// Remap option literals.
    pub const fn option(mut self, spec: &'static str) -> Self {
        self.option = spec;
        self
    }

    /// Remap metavariables.
    pub const fn metavar(mut self, spec: &'static str) -> Self {
        self.metavar = spec;
        self
    }

    /// Remap subcommand names.
    pub const fn command(mut self, spec: &'static str) -> Self {
        self.command = spec;
        self
    }
}

/// The indent a page uses where it cannot align to its column.
const BLOCK_INDENT: usize = 4;
const MIN_INLINE_HELP_WIDTH: usize = 30;

/// How many flags or arguments are listed individually before collapsing to a placeholder.
///
/// usage-lib's number. Beyond it the line would be longer than it is useful, so it becomes
/// `[FLAGS]` or `[ARGS]…` and the sections below carry the detail.
const INLINE_LIMIT: usize = 2;

/// The sections a [`help_template`](crate::spec::Spec::help_template) may name.
///
/// A closed vocabulary on purpose. The alternative — handing a template the metadata tree and
/// letting it lay a page out — makes this renderer's internals public API and asks every
/// implementation of the spec to expose its help model. Implementations agree only on these
/// boundaries and the small colour-tag vocabulary, not on the metadata behind a section.
///
/// What each one holds:
///
/// | section        | content                                                              |
/// | -------------- | -------------------------------------------------------------------- |
/// | `about`        | `before_help`, the version banner, and the description               |
/// | `usage`        | the `Usage:` synopsis, however many lines it takes                   |
/// | `commands`     | the subcommand list, or the flattened bodies under `flatten_help`     |
/// | `args`         | every argument group, each under its heading                          |
/// | `flags`        | this command's flag groups, then the globals it inherits             |
/// | `grouped_args` | arguments with a declared help heading                               |
/// | `ungrouped_args` | arguments under the default `Arguments` heading                    |
/// | `grouped_flags` | flags with a declared help heading                                  |
/// | `ungrouped_flags` | flags under `Flags`, plus inherited global flags                   |
/// | `after_help`   | examples, `after_help`, and the root long page's package footer       |
pub const SECTIONS: [&str; 10] = [
    "about",
    "usage",
    "commands",
    "args",
    "flags",
    "grouped_args",
    "ungrouped_args",
    "grouped_flags",
    "ungrouped_flags",
    "after_help",
];

/// The first placeholder in a template that names no section, if there is one.
///
/// The check a spec is held to wherever one is written down: KDL refuses a template at parse
/// and the derive refuses one at compile time, so a page is never rendered from a template
/// whose sections cannot all be filled. `Err` reports an opening `{{` with no `}}` after it,
/// which is a typo rather than a section name.
///
/// ```
/// use usage_argv::help::unsupported_section;
///
/// assert_eq!(unsupported_section("{{about}}{{usage}}"), Ok(None));
/// assert_eq!(unsupported_section("{{ options }}"), Ok(Some("options")));
/// assert!(unsupported_section("{{usage").is_err());
/// ```
pub fn unsupported_section(template: &str) -> Result<Option<&str>, &'static str> {
    template::check(template)?;
    let mut rest = template;
    while let Some(at) = find_str(rest, "{{") {
        let after = tail(rest, at + 2);
        let Some(end) = find_str(after, "}}") else {
            return Err("a `{{` with no `}}` after it");
        };
        let name = head(after, end).trimmed();
        if !SECTIONS.contains(&name) {
            return Ok(Some(name));
        }
        rest = tail(after, end + 2);
    }
    Ok(None)
}

/// The pieces of a page, before anything decides what order they go in.
///
/// Built in one pass and assembled twice over: concatenated in the default order, which is the
/// page every CLI without a template gets and is what the fleet gate compares byte for byte, or
/// substituted into a template. `flattened` is not a section an author can name — it is the
/// other half of `commands`, and only one of the two is ever non-empty.
#[derive(Default)]
struct Sections {
    about: String,
    usage: String,
    commands: String,
    args: String,
    flags: String,
    grouped_args: String,
    ungrouped_args: String,
    grouped_flags: String,
    ungrouped_flags: String,
    flattened: String,
    after_help: String,
}

impl Sections {
    /// The default page: every section in the order the renderer wrote them.
    ///
    /// A plain concatenation, so this is the same string the renderer produced before sections
    /// were separable — the separating blank lines belong to the sections themselves.
    fn concatenated(&self) -> String {
        let mut out = String::new();
        for part in [
            &self.about,
            &self.usage,
            &self.commands,
            &self.args,
            &self.flags,
            &self.flattened,
            &self.after_help,
        ] {
            out.put_str(part);
        }
        out
    }

    fn named(&self, name: &str) -> Option<String> {
        let part = match name {
            "about" => &self.about,
            "usage" => &self.usage,
            // Whichever form this command's command list took. `flatten_help` replaces the
            // list with the subcommands' own bodies, so a template that places `{{commands}}`
            // places whichever one the command has.
            "commands" => {
                let mut out = self.commands.trimmed().to_string();
                let flattened = self.flattened.trimmed();
                if !flattened.is_empty() {
                    if !out.is_empty() {
                        out.put_str("\n\n");
                    }
                    out.put_str(flattened);
                }
                return Some(out);
            }
            "args" => &self.args,
            "flags" => &self.flags,
            "grouped_args" => &self.grouped_args,
            "ungrouped_args" => &self.ungrouped_args,
            "grouped_flags" => &self.grouped_flags,
            "ungrouped_flags" => &self.ungrouped_flags,
            "after_help" => &self.after_help,
            _ => return None,
        };
        Some(part.trimmed().to_string())
    }

    /// A page laid out by an author's template.
    ///
    /// Each section arrives trimmed, so the template owns the whitespace between them: a
    /// template is a layout, and a section carrying the blank line above it could not be moved
    /// without carrying that decision along. A placeholder naming no section is left as it was
    /// written — the vocabulary is checked where a spec is authored, so one reaching here is
    /// text an author meant literally.
    ///
    /// A section that came out empty leaves no gap behind, which is what lets one template
    /// serve a whole CLI: see `usage::help_template::collapse_blank_runs`, whose rule this is.
    fn substituted(&self, template: &str, style: Style) -> String {
        template::substitute(template, style, |name| self.named(name))
    }
}

/// The finished page: laid out by the spec's template where it has one, and trimmed.
///
/// usage-lib trims the whole document and puts back one newline, which is what keeps the blank
/// lines between sections from becoming trailing ones. That applies to a template's output too:
/// a page ends in exactly one newline however it was assembled.
fn assemble(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    sections: &Sections,
    style: Style,
) -> String {
    let page = match spec.help_template.filter(|template| !template.is_blank()) {
        Some(template) => sections.substituted(template, style),
        None => sections.concatenated(),
    };
    with_logo(spec, path, chain, style, finish_page(page, style))
}

/// Blank columns kept between the widest line of the page and the art beside it.
const LOGO_GUTTER: usize = 2;

/// The narrowest a page will make itself to keep a logo in its margin.
///
/// Below this the art is not worth what it costs: a page wrapped into fifty columns on a
/// terminal that has more of them looks like a rendering fault, and the banner is the better
/// use of a narrow window.
const LOGO_MIN_PAGE: usize = 50;

/// The columns a page keeps for itself when a logo takes the margin, and where the art starts.
///
/// A logo beside the page is a *reservation*, made before anything is laid out, not a decision
/// taken about a finished page: help wraps to whatever width it is given, so a page rendered
/// at the full width fills the full width and there is never any margin left to put art in.
/// Every implementation therefore narrows the page first and places the art second, and the
/// two halves have to agree about the same number — which is why this is one function.
///
/// `None` when the page keeps the whole width: the CLI declared no logo, this is not its root
/// page, there is no art after trimming, the width is unbounded, or narrowing it would leave
/// less than [`LOGO_MIN_PAGE`].
///
/// The empty case is not a formality. A logo that is nothing but blank lines has a width of
/// zero and would otherwise reserve the gutter alone — wrapping help two columns short of the
/// terminal to make room for a picture that is never drawn.
fn logo_margin(spec: &Spec<'_>, root: bool, width: usize) -> Option<(usize, usize)> {
    let logo = spec.logo.filter(|_| root)?;
    let art = logo_lines(logo);
    if art.is_empty() || width == usize::MAX {
        return None;
    }
    let art_width = art.iter().copied().map(shown_width).max().unwrap_or(0);
    let page = width.checked_sub(art_width + LOGO_GUTTER)?;
    (page >= LOGO_MIN_PAGE).then_some((page, width - art_width))
}

/// The width a page's own text is laid out in: the terminal, less any logo margin.
fn page_width(spec: &Spec<'_>, path: &[&str], meta: &CommandMeta<'_>) -> usize {
    let width = terminal_width(meta);
    match logo_margin(spec, path.len() <= 1, width) {
        Some((page, _)) => page,
        None => width,
    }
}

/// The finished page with the spec's logo on it, if it declared one and this is its page.
///
/// The program's own page only: a logo is what a program is, and reprinting it on forty
/// subcommand pages would make it furniture.
fn with_logo(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    style: Style,
    page: String,
) -> String {
    let Some(logo) = spec.logo.filter(|_| path.len() <= 1) else {
        return page;
    };
    let Some(meta) = chain.last() else {
        return page;
    };
    let width = terminal_width(meta);
    place_logo(
        &page,
        logo,
        spec.logo_style,
        width,
        logo_margin(spec, true, width).map(|(_, column)| column),
        style.coloured,
    )
}

/// A page with the spec's logo on it, when the page is the program's own and there is room.
///
/// Where the art lands is decided by the terminal's width rather than by the spec, in three
/// outcomes: beside the page with its right edge at the terminal's, when every line it would
/// share ends at least [`LOGO_GUTTER`] columns short of it; above the page as a banner, when
/// the page is too wide to share a line but the terminal is still wider than the art; and not
/// at all, when the terminal is narrower than the art, because a wrapped logo is not a logo.
///
/// Called last, on a page that is already styled and already trimmed: the art is held in its
/// column by indentation, and anything that trimmed the page afterwards would move it.
///
/// The twins of this are usage-lib's `docs::logo` and Go's `placeLogo`; `conformance/tests/
/// render.rs` is what says the three still agree.
pub fn place_logo(
    page: &str,
    logo: &str,
    style: Option<&str>,
    width: usize,
    reserved: Option<usize>,
    coloured: bool,
) -> String {
    let art = logo_lines(logo);
    if art.is_empty() {
        return page.to_string();
    }
    let art_width = art.iter().copied().map(shown_width).max().unwrap_or(0);
    // `reserved` is the column the page was laid out to leave clear, which is normally the
    // whole answer. It is still checked against what was actually rendered: a line nothing
    // can wrap — a synopsis, an example's command, a long URL — can overrun the margin it was
    // given, and art printed over it would be worse than the banner.
    let page_lines = lines_of(page);
    let column = reserved.filter(|column| {
        page_lines
            .iter()
            .take(art.len())
            .all(|line| shown_width(line) + LOGO_GUTTER <= *column)
    });
    let mut out = match column {
        Some(column) => {
            let mut out = String::with_capacity(page.len() + art.len() * column);
            let mut text = page_lines.iter().copied();
            // Art taller than the page keeps going below it rather than being cut off: a logo
            // with its bottom sliced away looks like a rendering fault.
            for index in 0..page_lines.len().max(art.len()) {
                if index > 0 {
                    out.put_char('\n');
                }
                let line = text.next().unwrap_or("");
                out.put_str(line);
                if let Some(art) = art.get(index).filter(|art| !art.is_empty()) {
                    for _ in 0..column.saturating_sub(shown_width(line)) {
                        out.put_char(' ');
                    }
                    out.put_str(&painted_logo(art, style, coloured));
                }
            }
            out
        }
        None if art_width <= width => {
            let mut banner = String::new();
            for art in &art {
                banner.put_str(&painted_logo(art, style, coloured));
                banner.put_char('\n');
            }
            banner.put_char('\n');
            banner.put_str(page);
            banner
        }
        None => return page.to_string(),
    };
    out.truncate(out.trimmed_end().len());
    out.put_char('\n');
    out
}

/// One escape pair per line rather than one around the whole logo: a sequence left open
/// across a newline is open across whatever the terminal puts on the next line, which beside
/// a page is the page.
fn painted_logo(line: &str, style: Option<&str>, coloured: bool) -> String {
    if !coloured {
        // The page had its own escapes taken out before it arrived here, and art carrying
        // escapes of its own has to lose them by the same rule: a plain page is plain all the
        // way across, or a redirected `--help` writes control bytes into a file.
        return strip_ansi_sequences(line.to_string());
    }
    match style {
        Some(style) if !line.is_blank() => template::semantic(style, line, Style::COLOURED),
        _ => line.to_string(),
    }
}

/// The art's lines, without the blank ones above and below it and without trailing spaces.
///
/// An author writes a logo as an indented block in KDL or a raw string in Rust, and both
/// commonly arrive with a leading newline and a trailing one. Neither is part of the picture.
fn logo_lines(logo: &str) -> Vec<&str> {
    let mut lines = lines_of(logo);
    for line in &mut lines {
        *line = line.trimmed_end();
    }
    while lines.first().is_some_and(|line| line.is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines
}

/// How many columns a line takes up, counting what is printed and not the escapes that colour
/// it. A page arrives at the logo already styled, so its widest line is only knowable this way.
///
/// Characters, as every other column on the page is counted here and in the other two
/// implementations — art built from double-width characters will not line up in any of them.
fn shown_width(line: &str) -> usize {
    let bytes = line.as_bytes();
    let mut at = 0;
    let mut columns = 0;
    while at < bytes.len() {
        if byte_at(bytes, at) == b'\x1b' && byte_at(bytes, at + 1) == b'[' {
            let mut end = at + 2;
            while end < bytes.len() && !(0x40..=0x7e).contains(&byte_at(bytes, end)) {
                end += 1;
            }
            at = (end + 1).min(bytes.len());
            continue;
        }
        // A continuation byte is the rest of a character already counted.
        if byte_at(bytes, at) & 0xc0 != 0x80 {
            columns += 1;
        }
        at += 1;
    }
    columns
}

fn finish_page(page: String, style: Style) -> String {
    let page = if style.coloured {
        page
    } else {
        strip_ansi_sequences(page)
    };
    let trimmed = page.trimmed();
    let mut done = String::with_capacity(trimmed.len() + 1);
    done.put_str(trimmed);
    done.put_char('\n');
    done
}

/// Remove complete ANSI control-sequence introducer escapes from authored help text.
///
/// Applications migrating from clap commonly carry `color_print::cstr!` output in fields such
/// as `after_long_help`. Those bytes were present before this renderer selected a style, so a
/// plain page has to remove them as well as declining to add its own styling.
fn strip_ansi_sequences(text: String) -> String {
    let bytes = text.as_bytes();
    let Some(mut at) = bytes.windows(2).position(|pair| pair == b"\x1b[") else {
        return text;
    };

    let mut plain = String::with_capacity(text.len());
    let mut copied = 0;
    while at + 1 < bytes.len() {
        if byte_at(bytes, at) != b'\x1b' || byte_at(bytes, at + 1) != b'[' {
            at += 1;
            continue;
        }

        let mut end = at + 2;
        while end < bytes.len() && (0x30..=0x3f).contains(&byte_at(bytes, end)) {
            end += 1;
        }
        while end < bytes.len() && (0x20..=0x2f).contains(&byte_at(bytes, end)) {
            end += 1;
        }
        if end == bytes.len() || !(0x40..=0x7e).contains(&byte_at(bytes, end)) {
            at += 2;
            continue;
        }

        plain.put_str(slice(&text, copied, at));
        copied = end + 1;
        at = copied;
    }
    plain.put_str(tail(&text, copied));
    plain
}

/// Whether help output is coloured, and which colours the four semantic roles use.
///
/// Plain rendering remains available for generated documents and snapshots;
/// process-facing help uses [`Style::auto`]. Remap roles with [`Style::palette`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    coloured: bool,
    palette: &'static Palette,
}

impl Style {
    /// Plain text, suitable for a pipe or a generated artifact.
    ///
    /// ANSI CSI escapes already present in authored help are removed as well.
    pub const PLAIN: Style = Style {
        coloured: false,
        palette: &Palette::DEFAULT,
    };
    /// ANSI-coloured text, regardless of the output destination.
    pub const COLOURED: Style = Style {
        coloured: true,
        palette: &Palette::DEFAULT,
    };

    /// [`Style::COLOURED`] or [`Style::PLAIN`], decided at run time without a branch that
    /// duplicates whatever is rendered with the result.
    pub(crate) const fn coloured_if(coloured: bool) -> Style {
        Style {
            coloured,
            palette: &Palette::DEFAULT,
        }
    }

    /// Remap the four semantic roles. Plain rendering ignores the palette.
    pub const fn palette(self, palette: &'static Palette) -> Self {
        Style { palette, ..self }
    }

    /// Colour when stdout is a terminal and the environment permits it.
    pub fn auto() -> Style {
        use std::io::IsTerminal as _;
        Self::auto_for(std::io::stdout().is_terminal())
    }

    /// Colour when stderr is a terminal and the environment permits it.
    pub fn auto_stderr() -> Style {
        use std::io::IsTerminal as _;
        Self::auto_for(std::io::stderr().is_terminal())
    }

    /// Whether this style colours, for the diagnostics, which share the environment's say.
    #[cfg(feature = "diagnostics")]
    pub(crate) const fn is_coloured(self) -> bool {
        self.coloured
    }

    fn auto_for(is_terminal: bool) -> Style {
        let forced = std::env::var_os("CLICOLOR_FORCE").is_some_and(|v| v != "0");
        let refused = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        if refused {
            Style::PLAIN
        } else if forced || is_terminal {
            Style::COLOURED
        } else {
            Style::PLAIN
        }
    }

    fn paint(self, out: &mut String, role: &str, text: &str) {
        template::semantic_into(out, role, text, self);
    }

    fn heading(self, text: &str) -> String {
        template::semantic("heading", text, self)
    }

    fn command(self, text: &str) -> String {
        template::semantic("command", text, self)
    }

    /// Render the small Markdown vocabulary accepted in help prose.
    ///
    /// Plain output deliberately keeps the source spelling: generated artifacts and pipes
    /// remain byte-for-byte compatible, while a terminal can turn the same familiar syntax
    /// into presentation. This is inline prose, not a Markdown document — lists, headings and
    /// links belong to the help page's existing structure.
    fn inline(self, text: &str) -> String {
        if !self.coloured {
            return text.to_string();
        }
        styled_inline(text, None)
    }
}

/// The inline spans help prose accepts, longest delimiter first: the delimiter, the SGR codes
/// that open and close it, whether it must start a word, and whether spans nest inside it.
///
/// A function rather than a static table: a table of strings is a load-time relocation per
/// pointer in a position-independent binary, and this is a handful of immediate addresses.
#[inline(never)]
fn span_kind(kind: usize) -> Option<(&'static str, &'static str, &'static str, bool, bool)> {
    Some(match kind {
        0 => ("***", "1;3", "22;23", false, true),
        1 => ("___", "1;3", "22;23", true, true),
        2 => ("**", "1", "22", false, true),
        3 => ("__", "1", "22", true, true),
        4 => ("~~", "9", "29", false, true),
        5 => ("*", "3", "23", false, true),
        6 => ("_", "3", "23", true, true),
        7 => ("`", "36", "39", false, false),
        _ => return None,
    })
}

/// Markdown-like emphasis in author-written help.
///
/// Kept deliberately small and dependency-free: help is cold-path code, but the renderer is a
/// foundational crate and pulling a document parser into every adopter for four inline spans
/// would be disproportionate. Delimiters must close on the same line; an unmatched delimiter
/// is ordinary text.
fn styled_inline(text: &str, parent: Option<&str>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut allow_run_remainder = false;
    while at < text.len() {
        let rest = tail(text, at);

        // Markdown escapes are useful in prose that genuinely means `*`, `_`, `~`, or `` ` ``.
        if let Some(escaped) = rest.strip_prefix('\\').and_then(|after| after.first_char())
            && matches!(escaped, '*' | '_' | '~' | '`' | '\\')
        {
            out.put_char(escaped);
            at += 1 + escaped.len_utf8();
            allow_run_remainder = false;
            continue;
        }

        let span = (0..8).find_map(|kind| {
            let (delimiter, open, close, word_boundary, recurse) = span_kind(kind)?;
            rest.strip_prefix(delimiter)?;
            let marker = delimiter.first_char().unwrap_or_default();
            let previous = head(text, at).last_char();
            // Do not reinterpret part of a delimiter run when the longer form was rejected.
            // In particular, neither underscore in `word__word__` may become an italic opener.
            if (previous == Some(marker) && !allow_run_remainder)
                || (delimiter.len() == 1 && tail(rest, delimiter.len()).starts_with(marker))
            {
                return None;
            }
            if word_boundary && previous.is_some_and(char::is_alphanumeric) {
                return None;
            }
            let content_start = at + delimiter.len();
            let (end, after) = closing_delimiter(text, content_start, delimiter, word_boundary, 0)?;
            Some((delimiter, open, close, recurse, content_start, end, after))
        });

        if let Some((delimiter, open, close, recurse, content_start, end, after)) = span {
            out.put_str("\u{1b}[");
            out.put_str(open);
            out.put_char('m');
            if recurse {
                out.put_str(&styled_inline(slice(text, content_start, end), Some(open)));
            } else {
                out.put_str(slice(text, content_start, end));
            }
            out.put_str("\u{1b}[");
            out.put_str(close);
            out.put_char('m');
            if let Some(parent) = parent {
                out.put_str("\u{1b}[");
                out.put_str(parent);
                out.put_char('m');
            }
            let marker = delimiter.first_char().unwrap_or_default();
            allow_run_remainder =
                tail(text, after).starts_with(marker) && head(text, after).ends_with(marker);
            at = after;
            continue;
        }

        let ch = rest.first_char().unwrap_or_default();
        out.put_char(ch);
        at += ch.len_utf8();
        allow_run_remainder = false;
    }
    out
}

/// Find a span's close while stepping over valid spans of another width.
///
/// Italic, bold, and combined spans may nest within one another. Combined closing runs such as
/// the final `***` in `*italic and **bold***` are shared: two markers close bold and the last
/// closes italic. `reserve` tells a nested search how many markers its parent still needs from
/// such a run.
fn closing_delimiter(
    text: &str,
    content_start: usize,
    delimiter: &str,
    word_boundary: bool,
    reserve: usize,
) -> Option<(usize, usize)> {
    let marker = delimiter.first_char()?;
    let marker_byte = byte_at(delimiter.as_bytes(), 0);
    let bytes = text.as_bytes();
    let width = delimiter.len();
    let mut search_at = content_start;

    while let Some(found) = find_char(tail(text, search_at), marker) {
        let run_start = search_at + found;
        // Counted in bytes: a marker and a backslash are each one.
        let mut run_len = 0;
        while byte_at(bytes, run_start + run_len) == marker_byte {
            run_len += 1;
        }
        let run_end = run_start + run_len;
        let mut backslashes = 0;
        while backslashes < run_start && byte_at(bytes, run_start - 1 - backslashes) == b'\\' {
            backslashes += 1;
        }
        let escaped = backslashes % 2 == 1;
        if escaped {
            // A backslash escapes one marker, not its whole run. The rest may still close the
            // span: `*italic \**` is an escaped literal star followed by the italic close.
            search_at = run_start + marker.len_utf8();
            continue;
        }

        let nested_width = match (run_len, marker) {
            (1..=3, '*' | '_') if run_len != width => run_len,
            _ => 0,
        };
        if nested_width != 0 {
            let nested = slice(text, run_start, run_start + nested_width);
            if let Some((_, after)) =
                closing_delimiter(text, run_start + nested_width, nested, marker == '_', width)
            {
                search_at = after;
                continue;
            }
        }

        if run_len >= width {
            let after = run_start + width;
            let left_in_run = run_end - after;
            let leaves_parent_close = left_in_run == 0 || left_in_run >= reserve;
            let boundary_ok = !word_boundary
                || !tail(text, after)
                    .chars()
                    .next()
                    .is_some_and(char::is_alphanumeric);
            if run_start > content_start
                && !slice(text, content_start, run_start).is_blank()
                && leaves_parent_close
                && boundary_ok
            {
                return Some((run_start, after));
            }
        }
        search_at = run_end;
    }
    None
}

fn styled_flag_usage(usage: &str, style: Style) -> String {
    let mut out = String::with_capacity(usage.len());
    let mut at = 0;
    while at < usage.len() {
        let rest = tail(usage, at);
        let previous = head(usage, at).last_char();

        if rest.starts_with('-')
            && previous.is_none_or(|c| is_space(c) || matches!(c, ',' | ':' | '[' | '<'))
        {
            let end = rest
                .char_indices()
                .skip(1)
                .find_map(|(i, c)| {
                    (is_space(c) || matches!(c, ',' | '=' | '[' | ']' | '<' | '>')).then_some(i)
                })
                .unwrap_or(rest.len());
            style.paint(&mut out, "option", head(rest, end));
            at += end;
            continue;
        }

        // Required flags use angle brackets too (`<--force>`), but only the wrapper is a
        // delimiter: the option inside keeps its semantic colour.
        if rest.starts_with("<-") {
            out.put_char('<');
            at += 1;
            continue;
        }

        if rest.starts_with('<')
            && let Some(end) = find_char(rest, '>')
        {
            let end = end + 1;
            style.paint(&mut out, "metavar", head(rest, end));
            at += end;
            continue;
        }

        if let Some(value) = rest.strip_prefix("[=")
            && let Some(end) = find_char(value, ']')
        {
            out.put_str("[=");
            style.paint(&mut out, "metavar", head(value, end));
            out.put_char(']');
            at += end + 3;
            continue;
        }

        if let Some(value) = rest.strip_prefix('=') {
            out.put_char('=');
            at += 1;
            if !value.starts_with('<') {
                let end = value
                    .find(|c: char| is_space(c) || matches!(c, ',' | ']' | '>'))
                    .unwrap_or(value.len());
                if end > 0 {
                    style.paint(&mut out, "metavar", head(value, end));
                    at += end;
                }
            }
            continue;
        }

        if previous == Some('[') && !rest.starts_with('-') {
            let end = find_char(rest, ']').unwrap_or(rest.len());
            if end > 0 {
                style.paint(&mut out, "metavar", head(rest, end));
                at += end;
                continue;
            }
        }

        if rest.starts_with(|c: char| c.is_ascii_uppercase())
            && previous.is_none_or(|c| is_space(c) || matches!(c, '=' | '[' | '<'))
        {
            let end = rest
                .find(|c: char| {
                    !(c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '@'))
                })
                .unwrap_or(rest.len());
            let boundary = tail(rest, end).first_char();
            if boundary
                .is_none_or(|c| is_space(c) || matches!(c, ',' | '=' | '[' | ']' | '<' | '>' | '.'))
            {
                style.paint(&mut out, "metavar", head(rest, end));
                at += end;
                continue;
            }
        }

        let ch = rest.first_char().unwrap_or_default();
        out.put_char(ch);
        at += ch.len_utf8();
    }
    out
}

/// Validate advanced-help metadata, including in generated static declarations.
#[doc(hidden)]
pub const fn __usage_advanced_help(enabled: bool) -> bool {
    assert!(
        !enabled || cfg!(feature = "help-advanced"),
        "flatten_help and HelpAll require the `help-advanced` feature"
    );
    enabled && cfg!(feature = "help-advanced")
}

fn flatten_help(meta: &CommandMeta<'_>) -> bool {
    __usage_advanced_help(meta.flatten_help())
}

/// Marks a line the section writers have already coloured as structure: a heading or a line
/// of the synopsis. [`painted_prose`] removes it, and leaves the rest of such a line alone.
///
/// A control character no help text contains, and only ever written on a coloured page, so a
/// plain page is never scanned for it.
const STRUCTURE: char = '\u{1}';

/// `String::push_str` that is not inlined: a page is written in hundreds of pushes, and each
/// inlined one carries its own capacity check and copy. A call is smaller, and a help page is
/// nowhere near fast enough for it to matter.
trait PutStr {
    fn put_str(&mut self, text: &str);
    fn put_char(&mut self, c: char);
}

impl PutStr for String {
    #[inline(never)]
    fn put_str(&mut self, text: &str) {
        self.push_str(text);
    }

    #[inline(never)]
    fn put_char(&mut self, c: char) {
        self.push(c);
    }
}

/// The `str` queries a page makes from a dozen places, each out of line: `trim` and
/// `chars().next()` expand into their own copy of the UTF-8 and white-space tables at every
/// call site.
trait Text {
    fn trimmed(&self) -> &str;
    fn trimmed_start(&self) -> &str;
    fn trimmed_end(&self) -> &str;
    fn is_blank(&self) -> bool;
    fn first_char(&self) -> Option<char>;
    fn last_char(&self) -> Option<char>;
}

impl Text for str {
    #[inline(never)]
    fn trimmed(&self) -> &str {
        self.trim()
    }

    #[inline(never)]
    fn trimmed_start(&self) -> &str {
        self.trim_start()
    }

    #[inline(never)]
    fn trimmed_end(&self) -> &str {
        self.trim_end()
    }

    #[inline(never)]
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }

    #[inline(never)]
    fn first_char(&self) -> Option<char> {
        self.chars().next()
    }

    #[inline(never)]
    fn last_char(&self) -> Option<char> {
        self.chars().next_back()
    }
}

/// Whether `c` is white space, in one place rather than a table lookup at each test.
#[inline(never)]
fn is_space(c: char) -> bool {
    c.is_whitespace()
}

/// Append `parts` in order. `write!` with format arguments pulls `core::fmt` into every call
/// site; this is the same bytes with a push per part.
#[inline(never)]
fn put(out: &mut String, parts: &[&str]) {
    for part in parts {
        out.put_str(part);
    }
}

/// `parts` with `separator` between them: `[&str]::join` without a copy of its machinery at
/// every call.
#[inline(never)]
fn joined(parts: &[&str], separator: &str) -> String {
    let mut out = String::new();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            out.put_str(separator);
        }
        out.put_str(part);
    }
    out
}

/// `parts`, joined into a new string: `format!` without the formatting machinery.
#[inline(never)]
fn cat(parts: &[&str]) -> String {
    let mut out = String::new();
    put(&mut out, parts);
    out
}

/// The byte offset of the first `c` in `text`. A character search expands to its own copy of
/// the byte scan wherever it is written, and a page does it from a dozen places.
#[inline(never)]
fn find_char(text: &str, c: char) -> Option<usize> {
    let mut buf = [0u8; 4];
    find_str(text, c.encode_utf8(&mut buf))
}

/// The byte offset of the first `needle` in `text`, for the same reason as [`find_char`].
///
/// A plain scan: the needles are a few bytes and the texts a page of help, so the substring
/// searcher in `core` buys nothing and costs a kilobyte.
#[inline(never)]
fn find_str(text: &str, needle: &str) -> Option<usize> {
    let needle = needle.as_bytes();
    let Some(&first) = needle.first() else {
        return Some(0);
    };
    let bytes = text.as_bytes();
    let mut from = 0;
    loop {
        // The next place the needle could start, then whether it does.
        let at = from + find_byte(bytes.get(from..)?, first)?;
        if bytes.get(at..).is_some_and(|rest| rest.starts_with(needle)) {
            return Some(at);
        }
        from = at + 1;
    }
}

/// The position of the first `wanted` in `bytes`, eight bytes to the test.
///
/// What `memchr` does, without the kilobyte of it: a word has a `wanted` in it exactly when
/// the word xor-ed with `wanted` repeated has a zero byte, which the usual subtract-and-mask
/// finds without looking at the bytes one at a time.
fn find_byte(bytes: &[u8], wanted: u8) -> Option<usize> {
    const LOW: u64 = 0x0101_0101_0101_0101;
    const HIGH: u64 = 0x8080_8080_8080_8080;
    let pattern = LOW * u64::from(wanted);
    let (words, rest) = bytes.as_chunks::<8>();
    let mut base = 0;
    for chunk in words {
        let word = u64::from_le_bytes(*chunk) ^ pattern;
        if word.wrapping_sub(LOW) & !word & HIGH != 0 {
            return chunk
                .iter()
                .position(|&byte| byte == wanted)
                .map(|at| base + at);
        }
        base += 8;
    }
    rest.iter()
        .position(|&byte| byte == wanted)
        .map(|at| base + at)
}

/// `text` up to the first `separator`, and what follows it: `None` when there is no separator.
/// Pieces are walked through this one scan rather than a `split` at each walk.
#[inline(never)]
fn split_first(text: &str, separator: char) -> (&str, Option<&str>) {
    let mut buf = [0u8; 4];
    let separator = separator.encode_utf8(&mut buf);
    match find_str(text, separator) {
        Some(at) => (head(text, at), Some(tail(text, at + separator.len()))),
        None => (text, None),
    }
}

/// The first line of `text`, and what follows its newline.
#[inline(always)]
fn split_line(text: &str) -> (&str, Option<&str>) {
    split_first(text, '\n')
}

/// The lines of `text`, as `str::lines` gives them, collected: its iterator expands into a copy
/// at each place a page is read by line, and these are short pages.
#[inline(never)]
fn lines_of(text: &str) -> Vec<&str> {
    text.lines().collect()
}

/// `path` without the binary at its front: what a command is called below the program.
fn without_binary<'a>(path: &'a [&'a str]) -> &'a [&'a str] {
    path.get(1..).unwrap_or_default()
}

/// The byte at `at`, and zero past the end: reading a page's bytes without a bounds check that
/// panics, at the places that have already tested the length.
fn byte_at(bytes: &[u8], at: usize) -> u8 {
    bytes.get(at).copied().unwrap_or(0)
}

/// `text` from byte `at` on. The slicing below is written through these three so a binary
/// carries one bounds-check failure per shape rather than one at each of dozens of sites.
#[inline(never)]
fn tail(text: &str, at: usize) -> &str {
    &text[at..]
}

/// `text` up to byte `at`.
#[inline(never)]
fn head(text: &str, at: usize) -> &str {
    &text[..at]
}

/// `text` from byte `from` up to byte `to`.
#[inline(never)]
fn slice(text: &str, from: usize, to: usize) -> &str {
    &text[from..to]
}

#[inline(never)]
fn put_pad(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.put_char(' ');
    }
}

/// One line of text at `indent`, newline included.
#[inline(never)]
fn line_at(out: &mut String, indent: usize, text: &str) {
    put_pad(out, indent);
    out.put_str(text);
    out.put_char('\n');
}

/// A name in brackets: `<NAME>`, `[-- NAME]`.
#[inline(never)]
fn put_bracketed(out: &mut String, open: char, prefix: &str, name: &str, close: char) {
    out.put_char(open);
    put(out, &[prefix, name]);
    out.put_char(close);
}

#[inline(never)]
fn long_form(name: &str) -> String {
    cat(&["--", name])
}

#[inline(never)]
fn short_form(short: u8) -> String {
    let mut out = String::from("-");
    out.put_char(short as char);
    out
}

/// A heading, as every section writes one: after a blank line, and coloured on a coloured
/// page.
#[inline(never)]
fn write_heading(out: &mut String, title: &str, style: Style) {
    out.put_char('\n');
    if style.coloured {
        out.put_char(STRUCTURE);
        let mut titled = String::from(title);
        titled.put_char(':');
        out.put_str(&style.heading(&titled));
    } else {
        out.put_str(title);
        out.put_char(':');
    }
    out.put_char('\n');
}

/// A row's usage as it is printed: coloured on a coloured page. The column is still measured
/// on the plain spelling, which is what the reader sees.
#[inline(never)]
fn painted_usage(usage: &str, style: Style) -> Cow<'_, str> {
    if style.coloured {
        Cow::Owned(styled_flag_usage(usage, style))
    } else {
        Cow::Borrowed(usage)
    }
}

/// The synopsis, coloured in place: `Usage:` as a heading, and every line's spellings.
fn paint_synopsis(usage: &mut String, style: Style) {
    if !style.coloured {
        return;
    }
    let mut out = String::with_capacity(usage.len() * 2);
    let mut rest = usage.as_str();
    while !rest.is_empty() {
        let (body, next) = split_line(rest);
        let newline = if next.is_some() { "\n" } else { "" };
        rest = next.unwrap_or("");
        out.put_char(STRUCTURE);
        match body.strip_prefix("Usage:") {
            Some(rest) => {
                out.put_str(&style.heading("Usage:"));
                out.put_str(&styled_flag_usage(rest, style));
            }
            None => out.put_str(&styled_flag_usage(body, style)),
        }
        out.put_str(newline);
    }
    *usage = out;
}

/// Author emphasis on a coloured page, over every line the writers did not mark as structure.
///
/// The structure itself — headings, the synopsis, the usage and command name at the start of
/// each row — is coloured where it is written, so nothing here has to recognise it. Text an
/// author wrote is prose however much it looks like a heading or a row.
fn painted_prose(page: String, style: Style) -> String {
    if !style.coloured {
        return page;
    }
    let mut out = String::with_capacity(page.len());
    let mut rest = page.as_str();
    while !rest.is_empty() {
        let (body, next) = split_line(rest);
        let newline = if next.is_some() { "\n" } else { "" };
        rest = next.unwrap_or("");
        if let Some(structure) = body.strip_prefix(STRUCTURE) {
            out.put_str(structure);
        } else if body.trimmed_start().starts_with("$ ") {
            // Examples are shell source, where paired backticks are command substitution rather
            // than prose markup. Every other line may contain author emphasis; option and
            // argument spellings are harmless because intraword underscores do not open spans
            // and unmatched shell globs remain literal.
            out.put_str(body);
        } else {
            out.put_str(&style.inline(body));
        }
        out.put_str(newline);
    }
    out
}

fn rendered_page(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    long: bool,
    style: Style,
    inherit_version_actions: bool,
    suppress_global: bool,
) -> String {
    let sections = page_sections(
        spec,
        path,
        chain,
        long,
        inherit_version_actions,
        suppress_global,
        style,
    );
    let page = match spec.help_template.filter(|template| !template.is_blank()) {
        Some(template) => template::substitute(template, style, |name| {
            sections.named(name).map(|part| painted_prose(part, style))
        }),
        None => painted_prose(sections.concatenated(), style),
    };
    with_logo(spec, path, chain, style, finish_page(page, style))
}

fn assembled_help(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    long: bool,
    style: Style,
    inherit_version_actions: bool,
    include_default_help: bool,
) -> String {
    let page = rendered_page(
        spec,
        path,
        chain,
        long,
        style,
        inherit_version_actions,
        false,
    );
    if include_default_help {
        with_default_command_help(
            spec,
            path,
            chain,
            long,
            style,
            inherit_version_actions,
            page,
        )
    } else {
        page
    }
}

/// The `Usage:` line's body, without the `Usage: ` prefix.
///
/// `path` is the command as invoked, starting with the binary: `["mise", "config", "ls"]`.
/// The metadata holds a tree and each node knows its own name, so the path a *particular*
/// invocation took has to come from the caller — which is the parser, or a `help` command
/// naming a command explicitly.
///
/// ```
/// use usage_argv::help::usage_line;
/// use usage_argv::spec::{ArgMetaDef, ArgMetaTable, CommandMeta, FlagMetaDef, FlagMetaTable};
/// use usage_argv::{ArgDef, ArgTable, Command, FlagDef, FlagTable, arg_meta_table, arg_table, flag_meta_table, flag_table};
///
/// static FLAGS: FlagTable<'static> = flag_table![FlagDef { name: "force", longs: &["force"], ..FlagDef::BOOL }];
/// static ARGS: ArgTable<'static> = arg_table![ArgDef { name: "TOOL", ..ArgDef::REQUIRED }];
/// static FLAG_METAS: FlagMetaTable<'static> = flag_meta_table!(&FLAGS, [FlagMetaDef::EMPTY]);
/// static ARG_METAS: ArgMetaTable<'static> = arg_meta_table!(&ARGS, [ArgMetaDef { required: true, ..ArgMetaDef::EMPTY }]);
/// static CMD: Command = Command {
///     name: "use",
///     flag_tables: &[&FLAGS],
///     arg_tables: &[&ARGS],
///     ..Command::EMPTY
/// };
/// static META: CommandMeta = CommandMeta {
///     cmd: &CMD,
///     flag_meta_tables: &[&FLAG_METAS],
///     arg_meta_tables: &[&ARG_METAS],
///     ..CommandMeta::EMPTY
/// };
///
/// assert_eq!(usage_line(&["mise", "use"], &META), "mise use [--force] <TOOL>");
/// ```
pub fn usage_line(path: &[&str], meta: &CommandMeta<'_>) -> String {
    usage_line_with_subcommands(path, meta, true)
}

fn positional_args<'a>(meta: &'a CommandMeta<'a>) -> ArgMetaIter<'a> {
    meta.clause()
        .map_or_else(|| meta.args(), |clause| clause.args())
}

fn is_clause_flag(meta: &CommandMeta<'_>, flag: FlagMetaRef<'_>) -> bool {
    meta.clause().is_some_and(|clause| {
        clause
            .flags()
            .any(|scoped| scoped.flag().ptr_eq(flag.flag()))
    })
}

fn usage_line_with_subcommands(
    path: &[&str],
    meta: &CommandMeta<'_>,
    include_subcommands: bool,
) -> String {
    let mut out = String::new();
    for (i, part) in path.iter().enumerate() {
        if i > 0 {
            out.put_char(' ');
        }
        out.put_str(part);
    }

    // Hidden entries are absent from the line as they are from the sections: help describes
    // what a user is invited to type.
    let listed = |f: &FlagMetaRef<'_>| !f.hide() && !f.builtin() && !is_clause_flag(meta, *f);
    let mut flags = 0;
    let mut required = false;
    for flag in meta.flags().filter(listed) {
        flags += 1;
        required |= flag_demanded(flag);
    }
    if flags > 0 {
        if flags <= INLINE_LIMIT {
            for flag in meta.flags().filter(listed) {
                // A required flag is angled, like a required argument: the brackets are what
                // say whether leaving it out is allowed.
                let (open, close) = if flag_demanded(flag) {
                    ('<', '>')
                } else {
                    ('[', ']')
                };
                out.put_char(' ');
                out.put_char(open);
                out.put_str(&flag_usage(flag));
                out.put_char(close);
            }
        } else if required {
            out.put_str(" <FLAGS>");
        } else {
            out.put_str(" [FLAGS]");
        }
    }

    let positional_args = positional_args(meta);
    let mut args = 0;
    let mut required = false;
    for arg in positional_args.filter(|a| !a.hide()) {
        args += 1;
        required |= demanded(arg);
    }
    if args > 0 {
        if let Some(clause) = meta.clause() {
            let mut inner = String::new();
            for (index, arg) in positional_args.filter(|a| !a.hide()).enumerate() {
                if index > 0 {
                    inner.put_char(' ');
                }
                inner.put_str(&arg_usage(arg));
            }
            match clause.separator {
                Some(separator) => {
                    put(
                        &mut out,
                        &[" [", &inner, " [", separator, " ", &inner, "]…]"],
                    );
                }
                None => {
                    // An implicit clause has one visible positional.
                    if let Some(arg) = positional_args.into_iter().find(|arg| !arg.hide()) {
                        let separator = if arg.arg().double_dash() == DoubleDash::Required {
                            "-- "
                        } else {
                            ""
                        };
                        put(&mut out, &[" [", separator, arg.arg().name(), "]…"]);
                    }
                }
            }
        } else if args <= INLINE_LIMIT {
            for arg in positional_args.filter(|a| !a.hide()) {
                out.put_char(' ');
                out.put_str(&arg_usage(arg));
            }
        } else if required {
            out.put_str(" <ARGS>…");
        } else {
            out.put_str(" [ARGS]…");
        }
    }

    if include_subcommands && !meta.cmd.subcommands.is_empty() {
        let name = meta.subcommand_value_name().unwrap_or("SUBCOMMAND");
        if meta.subcommand_required() {
            put(&mut out, &[" <", name, ">"]);
        } else {
            put(&mut out, &[" [", name, "]"]);
        }
    }
    out
}

/// Write the synopsis for a page, preferring the root's explicit alternatives.
///
/// An explicit synopsis belongs to the program rather than every command below it. Subcommand
/// pages still derive their own invocation from the route and command metadata.
fn usage_section(out: &mut String, spec: &Spec<'_>, path: &[&str], meta: &CommandMeta<'_>) {
    if path.len() <= 1
        && let Some(usage) = spec.usage.filter(|usage| !usage.is_blank())
    {
        put(out, &[usage.trimmed(), "\n"]);
        return;
    }
    // Only flattened help needs a synopsis for every visible child.
    if !flatten_help(meta) || !meta.subcommands.iter().any(|sub| !sub.hide()) {
        put(out, &["Usage: ", &usage_line(path, meta), "\n"]);
        return;
    }
    let mut visible: Vec<_> = meta.subcommands.iter().filter(|sub| !sub.hide()).collect();
    fn compare_names(a: &CommandMeta<'_>, b: &CommandMeta<'_>) -> core::cmp::Ordering {
        a.cmd.name.cmp(b.cmd.name)
    }
    sort_rows(&mut visible, &mut |a, b| compare_names(a, b));
    let mut lines = Vec::new();
    if !meta.subcommand_required() || meta.cmd.args_conflicts_with_subcommands() {
        lines.push(usage_line_with_subcommands(path, meta, false));
    }
    for sub in visible {
        let mut sub_path = path.to_vec();
        sub_path.push(sub.cmd.name);
        lines.push(usage_line(&sub_path, sub));
    }
    if let Some((first, rest)) = lines.split_first() {
        put(out, &["Usage: ", first, "\n"]);
        for line in rest {
            put(out, &["       ", line, "\n"]);
        }
    }
}

/// How one flag appears in the usage line: `-f --force`, plus its value if it takes one.
fn flag_usage(meta: FlagMetaRef<'_>) -> String {
    flag_usage_masked(meta, &Shown::all(meta))
}

/// The spellings of one flag that a page should offer.
///
/// Not "hide the long" and "hide the short": a flag may answer to several of each, and a
/// descendant claiming `--jobs` leaves an inherited `--workers` working. What is shown is the
/// first of each kind that nothing nearer has taken.
/// One spelling a flag answers to, compared without being written out: `--name` or `-n`.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Form<'a> {
    Long(&'a str),
    Short(u8),
}

/// Append every spelling `f` answers to. Out of line, so the chains that gather them are
/// compiled once rather than at each of the places a page does.
#[inline(never)]
pub(crate) fn push_forms<'a>(out: &mut Vec<Form<'a>>, f: FlagMetaRef<'a>) {
    let flag = f.flag();
    for long in flag.longs() {
        out.push(Form::Long(long));
    }
    for short in flag.shorts() {
        out.push(Form::Short(*short));
    }
}

/// Whether `form` is among `forms`, one comparison loop for every list a page asks.
#[inline(never)]
fn has_form(forms: &[Form<'_>], form: Form<'_>) -> bool {
    forms.contains(&form)
}

/// Whether `name` is one of `names`.
#[inline(never)]
fn has_name(names: &[&str], name: &str) -> bool {
    for candidate in names {
        if *candidate == name {
            return true;
        }
    }
    false
}

/// The first long of `longs` that `keep` accepts.
#[inline(never)]
fn first_long<'a>(mut longs: StrList<'a>, keep: &dyn Fn(&str) -> bool) -> Option<&'a str> {
    longs.find(|long| keep(long))
}

/// The first short of `shorts` that `keep` accepts.
#[inline(never)]
fn first_short(shorts: &[u8], keep: &dyn Fn(u8) -> bool) -> Option<u8> {
    shorts.iter().copied().find(|short| keep(*short))
}

struct Shown<'a> {
    long: Option<&'a str>,
    short: Option<u8>,
    /// Whether the negation is still this flag's to offer. `--no-color` is a spelling like any
    /// other and something nearer can claim it.
    negate: bool,
}

impl<'a> Shown<'a> {
    /// Everything the flag has, for a command's own flags — nothing above them to claim any.
    fn all(meta: FlagMetaRef<'a>) -> Self {
        let flag = meta.flag();
        Shown {
            long: first_long(flag.longs(), &|long| !has_name(meta.hidden_longs(), long)),
            short: first_short(flag.shorts(), &|short| {
                !meta.hidden_shorts().contains(&short)
            }),
            negate: flag.negate().is_some(),
        }
    }

    /// What is left of a flag once everything nearer has had its pick.
    ///
    /// `taken` is the longs and shorts already claimed; `taken_negations` the negations;
    /// `every_form` every long and short in scope at any distance, because the parser resolves
    /// a word against all of those before it looks at a negation at all.
    fn surviving(
        meta: FlagMetaRef<'a>,
        taken: &[Form<'_>],
        taken_negations: &[Form<'_>],
        every_form: &[Form<'_>],
    ) -> Self {
        let flag = meta.flag();
        Shown {
            long: first_long(flag.longs(), &|l| {
                !has_name(meta.hidden_longs(), l) && !has_form(taken, Form::Long(l))
            }),
            short: first_short(flag.shorts(), &|s| {
                !meta.hidden_shorts().contains(&s) && !has_form(taken, Form::Short(s))
            }),
            negate: flag.negate().is_some_and(|n| {
                let spelling = Form::Long(n);
                // A long anywhere in scope wins over this, this flag's own excepted.
                !has_form(taken_negations, spelling)
                    && (!has_form(every_form, spelling) || flag.longs().contains(n))
            }),
        }
    }

    fn nothing(&self) -> bool {
        self.long.is_none() && self.short.is_none() && !self.negate
    }
}

/// The same, with a spelling left out because something nearer claimed it.
///
/// A descendant may take one of an ancestor's two spellings — its own `-v` beside the root's
/// `-v, --verbose` — and the parser still accepts the other, so the page has to offer the other
/// and not the one that now means something else.
fn flag_usage_masked(meta: FlagMetaRef<'_>, show: &Shown) -> String {
    let flag = meta.flag();
    let mut out = String::new();

    // The declared name, when it is not the one the forms would imply. A flag called
    // `verbose` reachable only as `-v` has to say so, or help would name something the
    // spec does not.
    //
    // Judged on the forms this page is *showing*. mise's root has a global `-E --env`; a
    // descendant that claims `--env` leaves `-E` inherited, and `-E <ENV>` alone gives a
    // reader nothing to connect it to the `--env` they saw elsewhere. `env: -E <ENV>` does.
    let long = show.long;
    let short = show.short.as_ref();
    let implied = long.or_else(|| short.map(|_| ""));
    let implied_matches = match (implied, short) {
        (Some(long), _) if !long.is_empty() => long == flag.name(),
        (Some(_), Some(short)) => {
            let mut buf = [0u8; 4];
            (*short as char).encode_utf8(&mut buf) == flag.name()
        }
        // A flag whose only spelling is its negation — clap's `SetFalse`, tak's
        // `--no-credit` — is named after that spelling, so the prefix would repeat it:
        // `no-credit: --no-credit`.
        _ => show.negate && flag.negate() == Some(flag.name()),
    };
    if !implied_matches {
        put(&mut out, &[flag.name(), ":"]);
    }
    if let Some(short) = short {
        if !out.is_empty() {
            out.put_char(' ');
        }
        out.put_char('-');
        out.put_char(*short as char);
    }
    if let Some(long) = long {
        if !out.is_empty() {
            out.put_char(' ');
        }
        put(&mut out, &["--", long]);
    }

    if flag.takes_value() {
        // Angled where the value must be given, squared where it need not — the same brackets
        // an argument uses, and for the same reason. pitchfork's `--bump` is the fleet's case.
        let exact = exact_arity(meta.value_var_min(), meta.value_var_max());
        let names = meta.value_names();
        let single = names.len() <= 1;
        // One name, written once or `exact` times, or one entry per declared name.
        let count = if !single {
            names.len()
        } else {
            exact.filter(|n| *n > 1).unwrap_or(1)
        };
        let only = names
            .first()
            .copied()
            .or(meta.value_name())
            .unwrap_or(flag.name());
        for index in 0..count {
            append_flag_value(
                &mut out,
                names.get(index).copied().unwrap_or(only),
                meta.value_optional(),
                flag.require_equals(),
                index == 0,
            );
        }
        if flag.variadic() && meta.value_names().len() <= 1 && exact.is_none() {
            out.put_char('…');
        }
    }
    out
}

fn append_flag_value(
    out: &mut String,
    name: &str,
    optional: bool,
    require_equals: bool,
    first: bool,
) {
    if first && optional && require_equals {
        put(out, &["[=", name, "]"]);
    } else {
        let separator = if first && require_equals { "=" } else { " " };
        let (open, close) = if optional { ('[', ']') } else { ('<', '>') };
        out.put_str(separator);
        out.put_char(open);
        out.put_str(name);
        out.put_char(close);
    }
}

/// How one positional argument appears: `<TOOL>`, `[FILES]…`, `-- <ARGS>`.
/// Whether a flag must be given, which is not quite what `required` says.
///
/// Same rule as [`demanded`], for the same reason: usage-lib clears `required` on a flag that
/// declares a default before rendering, so reading the flag alone printed `<--out>` for a flag
/// the parser fills when it is left out.
fn flag_demanded(meta: FlagMetaRef<'_>) -> bool {
    meta.required() && meta.default().is_empty()
}

/// Whether an argument must be given, which is not quite what `required` says.
///
/// usage-lib clears `required` while *parsing* a spec that declares a default — a defaulted
/// argument is one the user may leave out — and then renders the usage line from `required`
/// alone. The derive keeps the two separate, so reading `required` on its own printed `<file>`
/// where usage-lib prints `[file]`, for an argument the parser is perfectly happy to omit.
///
/// Applied here rather than by clearing the flag in the metadata, because the metadata is what
/// the emitted spec is built from and `required` there means what the author wrote.
fn demanded(meta: ArgMetaRef<'_>) -> bool {
    meta.required() && meta.default().is_empty()
}

/// How a usage line writes an argument: `<TOOL>`, `[TOOL]`, `[TOOL]…`, `[-- COMMAND]…`.
///
/// Shared with the diagnostics, which name the same argument in an error and must not spell it
/// differently from the page above it.
pub(crate) fn arg_usage(meta: ArgMetaRef<'_>) -> String {
    let arg = meta.arg();
    let mut out = String::new();
    let (open, close) = if demanded(meta) {
        ('<', '>')
    } else {
        ('[', ']')
    };
    // An argument that only takes what follows a `--` shows the separator, because typing the
    // value without it does not reach this argument at all — and the brackets go *outside*
    // it, as usage-lib writes it: `[-- COMMAND]…`, one optional thing rather than a literal
    // `--` followed by an optional word.
    let exact = exact_arity(meta.var_min(), meta.var_max());
    let single = meta.value_names().len() <= 1;
    let count = if !single {
        meta.value_names().len()
    } else {
        exact.filter(|n| *n > 1).unwrap_or(1)
    };
    let separator = arg.double_dash() == DoubleDash::Required;
    if !single && separator {
        out.put_str("-- ");
    }
    for index in 0..count {
        if index > 0 {
            out.put_char(' ');
        }
        let (name, prefix) = if single {
            (arg.name(), if separator && count == 1 { "-- " } else { "" })
        } else {
            (
                meta.value_names().get(index).copied().unwrap_or_default(),
                "",
            )
        };
        put_bracketed(&mut out, open, prefix, name, close);
    }
    if arg.var() && meta.value_names().len() <= 1 && exact.is_none() {
        out.put_char('…');
    }
    out
}

fn exact_arity(min: Option<u32>, max: Option<u32>) -> Option<usize> {
    match (min, max) {
        (Some(min), Some(max)) if min == max => Some(min as usize),
        _ => None,
    }
}

/// Everything `-h` prints.
///
/// The short form: one line per entry, its help beside it. `--help` renders the same content
/// through a wider layout, which is the next thing to build — the two differ in presentation
/// and in which help text they prefer, not in what they cover.
///
/// `path` is the command as invoked, as for [`usage_line`].
pub fn short_help(spec: &Spec<'_>, path: &[&str], chain: &[&CommandMeta<'_>]) -> String {
    with_default_command_help(
        spec,
        path,
        chain,
        false,
        Style::PLAIN,
        false,
        short_help_with(spec, path, chain, false),
    )
}

fn short_help_with(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    inherit_version_actions: bool,
) -> String {
    assemble(
        spec,
        path,
        chain,
        &page_sections(
            spec,
            path,
            chain,
            false,
            inherit_version_actions,
            false,
            Style::PLAIN,
        ),
        Style::PLAIN,
    )
}

/// Whether an entry is left off this page: `-h` and `--help` each have their own opt-out.
fn hidden_on(long: bool, hide_short_help: bool, hide_long_help: bool) -> bool {
    if long {
        hide_long_help
    } else {
        hide_short_help
    }
}

/// Both pages, in one body: `-h` and `--help` lay out the same sections in the same order,
/// and differ only in which text they choose and how much of it they show. One function
/// rather than two near copies, so a binary carries the section logic once.
fn page_sections(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    long: bool,
    inherit_version_actions: bool,
    suppress_global: bool,
    style: Style,
) -> Sections {
    let Some(&meta) = chain.last() else {
        return Sections::default();
    };
    let (mut own, mut inherited) = own_and_global(chain, inherit_version_actions);
    own.retain(|flag| !hidden_on(long, flag.hide_short_help(), flag.hide_long_help()));
    if suppress_global {
        inherited.clear();
    } else {
        inherited
            .retain(|(flag, _)| !hidden_on(long, flag.hide_short_help(), flag.hide_long_help()));
    }
    let mut sections = Sections::default();
    // The narrow page wraps too. Its descriptions used to run off the end of the terminal,
    // which the wide page has never done — and `-h` is the form most people type.
    // Less the logo's margin, when the root page is reserving one; see `logo_margin`.
    let width = page_width(spec, path, meta);
    let out = &mut sections.about;

    // Text the command puts above everything else, and below it. The short form has only the
    // one pair; the long form prefers the long variants.
    let before = if long {
        meta.before_long_help().or(meta.before_help())
    } else {
        meta.before_help()
    };
    if let Some(before) = before {
        write_wrapped_indented(out, before, width, 0);
        out.put_char('\n');
    }

    // The banner and the program's own description belong to the program's page. A
    // subcommand's page describes the subcommand: `communique generate --help` said
    // "Editorialized release notes powered by AI" and never once said what `generate` does,
    // which is the question that was asked. clap prints the command's own description here.
    // usage-lib prints the name when the spec gives one and the binary otherwise, and only
    // when there is a version beside it.
    let root = path.len() <= 1;
    if root && let Some(version) = spec.version {
        let name = if spec.name.is_empty() {
            spec.bin.unwrap_or_default()
        } else {
            spec.name
        };
        put(out, &[name, " ", version, "\n"]);
    }
    let about = match (root, long) {
        (true, true) => spec.long_about.or(spec.about),
        (true, false) => spec.about,
        (false, true) => meta.long_about.or(meta.about),
        (false, false) => meta.about,
    };
    if let Some(about) = about {
        // Trimmed for the same reason the entries below are: the blank line after the
        // description is written here, so one already in the text doubles it.
        write_wrapped_indented(out, about.trimmed_end(), width, 0);
        out.put_char('\n');
    }
    command_deprecation(out, meta, 0, width);
    usage_section(&mut sections.usage, spec, path, meta);
    paint_synopsis(&mut sections.usage, style);

    // The path without the binary: it is the sort key the reference orders the list by, even
    // now that the row itself shows the child's own name.
    if !flatten_help(meta) {
        commands_section(
            &mut sections.commands,
            without_binary(path),
            meta,
            width,
            long,
            root_default_command_name(spec, path, meta),
            style,
        );
    }

    // One column width per section, over its visible entries — the same two the reference
    // computes, and separately, so a long flag does not push the arguments out. The short
    // page lines its columns up too: it did not, and nothing in `-h` lined up with anything.
    let positional_args = positional_args(meta);
    let mut shown_args: Vec<ArgMetaRef<'_>> = Vec::new();
    for arg in positional_args {
        if !arg.hide() && !hidden_on(long, arg.hide_short_help(), arg.hide_long_help()) {
            shown_args.push(arg);
        }
    }
    order_args(&mut shown_args, positional_args);
    // Each row's usage once: it sizes the column, is the row's text, and is what colouring
    // looks for at the start of a row.
    let mut args: Vec<(ArgMetaRef<'_>, String)> = Vec::new();
    let mut arg_longest = None;
    for arg in shown_args {
        let usage = arg_usage(arg);
        arg_longest = arg_longest.max(Some(char_count(&usage)));
        args.push((arg, usage));
    }
    let mut flag_longest = None;
    let mut own_rows: Vec<(FlagMetaRef<'_>, String)> = Vec::new();
    for flag in own {
        let usage = column_usage(flag);
        flag_longest = flag_longest.max(Some(char_count(&usage)));
        own_rows.push((flag, usage));
    }
    for (_, usage) in &inherited {
        flag_longest = flag_longest.max(Some(char_count(usage)));
    }
    let own = own_rows;
    let arg_col = arg_longest.map_or(0, |longest| usage_column_width(longest, width));
    // Section prose belongs to the long page, like an entry's admonitions.
    let prose_of = |title: &str| {
        if long {
            heading_help(meta, title)
        } else {
            None
        }
    };
    let layout = RowLayout {
        col: arg_col,
        width,
        next_line: meta.next_line_help(),
        long,
        aligned: true,
        style,
    };
    split_groups_section(
        SectionSink {
            page: &mut sections.args,
            ungrouped: &mut sections.ungrouped_args,
            grouped: &mut sections.grouped_args,
            style,
        },
        "Arguments",
        width,
        &args,
        |(a, _)| a.help_heading(),
        prose_of,
        |out, (a, usage)| write_row(out, &Row::arg(*a, usage), layout),
    );

    // One column over *both* lists, so the two sections read as one table with a rule through
    // it rather than two tables that happen to be adjacent.
    let flag_col = flag_longest.map_or(0, |longest| usage_column_width(longest, width));
    let layout = RowLayout {
        col: flag_col,
        ..layout
    };
    split_groups_section(
        SectionSink {
            page: &mut sections.flags,
            ungrouped: &mut sections.ungrouped_flags,
            grouped: &mut sections.grouped_flags,
            style,
        },
        "Flags",
        width,
        &own,
        |(f, _)| flag_help_heading(meta, *f),
        prose_of,
        |out, (f, usage)| write_row(out, &Row::flag(*f, usage), layout),
    );
    // After the command's own, and under a heading that says where they came from: `--config`
    // belongs to the program, not to this command, and a reader should be able to see that.
    // The text is precomputed, since a spelling a descendant claimed is left out of it.
    // Not grouped by `help_heading` — an ancestor's headings describe that command's page, and
    // borrowing them here would put a section title on flags that are only visiting.
    split_groups_section(
        SectionSink {
            page: &mut sections.flags,
            ungrouped: &mut sections.ungrouped_flags,
            grouped: &mut sections.grouped_flags,
            style,
        },
        "Global flags",
        width,
        &inherited,
        |_| None,
        |_| None,
        |out, (f, usage)| write_row(out, &Row::flag(*f, usage), layout),
    );
    if flatten_help(meta) {
        flat_commands(
            &mut sections.flattened,
            without_binary(path),
            meta,
            width,
            long,
            style,
        );
    }

    let out = &mut sections.after_help;
    examples_section(out, meta.examples(), long, style);
    let after = if long {
        meta.after_long_help().or(meta.after_help())
    } else {
        meta.after_help()
    };
    if let Some(after) = after {
        out.put_char('\n');
        write_wrapped_indented(out, after, width, 0);
    }
    if long && root && (spec.author.is_some() || spec.license.is_some()) {
        // The reference template starts the footer in a new paragraph without trimming the
        // configured trailing help. A newline deliberately present in `after_help` therefore
        // remains an additional blank line before package metadata.
        out.put_char('\n');
        if let Some(author) = spec.author {
            put(out, &["Author: ", author, "\n"]);
        }
        if let Some(license) = spec.license {
            put(out, &["License: ", license, "\n"]);
        }
    }

    sections
}

/// One argument or flag, as a help page lists it: what the row is spelled as, and everything
/// that may be written under or beside it.
///
/// Arguments and flags keep these in different places — a flag's rarer fields sit behind
/// [`FlagMeta::extra`] — so each is read into this once, with the fields its `hide_*` switches
/// turn off already empty. That lets one non-generic [`write_row`] serve every list on both
/// pages, the flattened bodies included, instead of each carrying its own copy.
struct Row<'a> {
    usage: &'a str,
    help: Option<&'a str>,
    long_help: Option<&'a str>,
    choices: &'a [&'a str],
    env: Option<&'a str>,
    env_fallback: &'a [&'a str],
    deprecated_env: &'a [&'a str],
    default: StrList<'a>,
    admonitions: &'a [AdmonitionMeta<'a>],
    deprecated: Option<&'a str>,
    deprecated_warn_at: Option<&'a str>,
    deprecated_remove_at: Option<&'a str>,
}

impl<'a> Row<'a> {
    fn arg(meta: ArgMetaRef<'a>, usage: &'a str) -> Self {
        Row {
            usage,
            help: meta.help(),
            long_help: meta.long_help(),
            choices: if meta.hide_possible_values() {
                &[]
            } else {
                meta.choices()
            },
            env: if meta.hide_env() { None } else { meta.env() },
            env_fallback: if meta.hide_env() {
                &[]
            } else {
                meta.env_fallback()
            },
            deprecated_env: if meta.hide_env() {
                &[]
            } else {
                meta.deprecated_env()
            },
            default: if meta.hide_default_value() {
                StrList::EMPTY
            } else {
                meta.default()
            },
            admonitions: meta.admonitions(),
            deprecated: None,
            deprecated_warn_at: None,
            deprecated_remove_at: None,
        }
    }

    fn flag(meta: FlagMetaRef<'a>, usage: &'a str) -> Self {
        Row {
            usage,
            help: meta.help(),
            long_help: meta.long_help(),
            choices: if meta.hide_possible_values() {
                &[]
            } else {
                meta.choices()
            },
            env: if meta.hide_env() { None } else { meta.env() },
            env_fallback: if meta.hide_env() {
                &[]
            } else {
                meta.env_fallback()
            },
            deprecated_env: if meta.hide_env() {
                &[]
            } else {
                meta.deprecated_env()
            },
            default: if meta.hide_default_value() {
                StrList::EMPTY
            } else {
                meta.default()
            },
            admonitions: meta.admonitions(),
            deprecated: meta.deprecated(),
            deprecated_warn_at: meta.deprecated_warn_at(),
            deprecated_remove_at: meta.deprecated_remove_at(),
        }
    }

    fn deprecation(&self) -> Option<String> {
        deprecation_label(
            self.deprecated,
            self.deprecated_warn_at,
            self.deprecated_remove_at,
        )
    }
}

/// Where a row goes, and which page it is on.
#[derive(Clone, Copy)]
struct RowLayout {
    col: usize,
    width: usize,
    next_line: bool,
    long: bool,
    /// Whether the long page's notes line up under the row's help. A flattened body puts them
    /// at the block indent instead.
    aligned: bool,
    style: Style,
}

/// Write one argument or flag row.
///
/// The long page gives each annotation a line of its own under the help, after the entry's
/// admonitions. The short page has no room for that: its annotations ride along with the
/// summary — unless the command asked for help on the next line, which leaves room for them
/// again at the block indent.
#[inline(never)]
fn write_row(out: &mut String, row: &Row<'_>, layout: RowLayout) {
    let RowLayout {
        col,
        width,
        next_line,
        long,
        aligned,
        style,
    } = layout;
    let painted = painted_usage(row.usage, style);
    let notes_at = if long {
        let indent = entry(
            out,
            row.usage,
            &painted,
            row.long_help.or(row.help),
            col,
            width,
            next_line,
        );
        admonitions(out, row.admonitions, width);
        if aligned { indent } else { BLOCK_INDENT }
    } else if next_line {
        line_at(out, 2, &painted);
        if let Some(help) = row.help.filter(|h| !h.is_blank()) {
            write_wrapped_block(out, help, width);
        }
        BLOCK_INDENT
    } else {
        let deprecation = row.deprecation();
        let environment = inline_environment_notes(row.env_fallback, row.deprecated_env);
        let notes = inline_annotations(
            row.choices,
            row.env,
            environment.as_deref(),
            row.default,
            deprecation.as_deref(),
        );
        entry(
            out,
            row.usage,
            &painted,
            with_annotations(row.help, notes).as_deref(),
            col,
            width,
            false,
        );
        return;
    };
    long_annotations(
        out,
        row,
        AnnotationLayout {
            indent: notes_at,
            width,
        },
    );
    if let Some(label) = row.deprecation() {
        write_wrapped_indented(out, &label, width, notes_at);
    }
}

/// The list of subcommands, and the `help` command every CLI with subcommands has.
/// The entry every command list ends with, unless the CLI turned it off.
const HELP_SUBCOMMAND: &str = "help";
const HELP_SUBCOMMAND_SUMMARY: &str = "Print this message or the help of the given subcommand(s)";

/// The visible default child on the root page, if the spec names one.
fn default_visible_child<'a>(
    spec: &Spec<'a>,
    root: &'a CommandMeta<'a>,
) -> Option<&'a CommandMeta<'a>> {
    let name = spec.default_subcommand?;
    // A command's own name outranks another command's alias — the same
    // precedence a typed word gets — so an earlier-declared alias can't
    // shadow the real match, and a hidden canonical match doesn't fall
    // through to a visible command that merely aliases the same name.
    root.subcommands
        .iter()
        .copied()
        .find(|sub| sub.cmd.name == name)
        .or_else(|| {
            root.subcommands
                .iter()
                .copied()
                .find(|sub| sub.cmd.aliases.contains(&name))
        })
        .filter(|sub| !sub.hide())
}

fn root_default_command_name<'a>(
    spec: &Spec<'a>,
    path: &[&str],
    meta: &'a CommandMeta<'a>,
) -> Option<&'a str> {
    (path.len() <= 1)
        .then(|| default_visible_child(spec, meta))
        .flatten()
        .map(|child| child.cmd.name)
}

/// Parent page, then the default command's own page when that opt-in is set.
fn with_default_command_help(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    long: bool,
    style: Style,
    inherit_version_actions: bool,
    parent: String,
) -> String {
    if path.len() > 1 || !spec.default_subcommand_help {
        return parent;
    }
    let Some(root) = chain.first().copied() else {
        return parent;
    };
    if flatten_help(root) {
        return parent;
    }
    let Some(child) = default_visible_child(spec, root) else {
        return parent;
    };
    let mut child_path = path.to_vec();
    child_path.push(child.cmd.name);
    let child_chain = [root, child];
    // The root's own page, printed directly above, already lists every one of its visible
    // flags under `Flags:` — global-marked or not. Since the child's only ancestor here is
    // that same root, its `Global flags:` section would repeat exactly that list, so it is
    // dropped from the appended page rather than shown twice.
    let child_page = rendered_page(
        spec,
        &child_path,
        &child_chain,
        long,
        style,
        inherit_version_actions,
        true,
    );
    let mut out = parent.trimmed_end().to_string();
    out.put_str("\n\nDefault command: ");
    out.put_str(&style.command(child.cmd.name));
    out.put_str("\n  Unmatched words select this command.\n\n");
    out.put_str(child_page.trimmed_end());
    out.put_char('\n');
    out
}

/// The command list, identical on both pages.
///
/// The name alone occupies the column, so the summaries line up down the page and the syntax a
/// command takes belongs to that command's own page. Both pages read the same summary: a
/// parent's list says what each child is *for*, and what a child does at length belongs on the
/// child's own page rather than repeated in every ancestor's.
fn commands_section(
    out: &mut String,
    path: &[&str],
    meta: &CommandMeta<'_>,
    width: usize,
    long: bool,
    default_name: Option<&str>,
    style: Style,
) {
    let mut visible: Vec<&&CommandMeta<'_>> = Vec::new();
    for sub in meta.subcommands {
        if !sub.hide() {
            visible.push(sub);
        }
    }
    order_commands(&mut visible);
    // Nothing visible, no section — `mise direnv` and `mise dotfiles` have subcommands and
    // every one of them is hidden. The usage *line* still says `<SUBCOMMAND>`, because
    // usage-lib computes it before filtering and stores it; matching the reference means
    // matching that too, odd as the pair looks together.
    if visible.is_empty() {
        return;
    }
    // Sorted by the rendered usage rather than by name, as usage-lib sorts them — for a
    // command with no flags or arguments the two agree, and where they differ this is the
    // order a reader sees in the reference. The usage is the sort key and nothing else now:
    // the row shows the name.
    let mut sub_path: Vec<&str> = path.to_vec();
    sub_path.push("");
    let last = sub_path.len() - 1;
    let mut lines: Vec<(String, &&CommandMeta<'_>)> = Vec::new();
    for sub in visible {
        if let Some(name) = sub_path.get_mut(last) {
            *name = sub.cmd.name;
        }
        lines.push((usage_line(&sub_path, sub), sub));
    }
    sort_rows(&mut lines, &mut |a, b| {
        a.1.display_order()
            .unwrap_or(999)
            .cmp(&b.1.display_order().unwrap_or(999))
            .then_with(|| a.0.cmp(&b.0))
    });

    // One column for the page, not for the section: a CLI that groups its commands reads as one
    // table with rules through it, which is what the flag list already does.
    let show_help = !meta.cmd.disable_help_subcommand();
    let mut longest = if show_help {
        char_count(HELP_SUBCOMMAND)
    } else {
        0
    };
    for (_, sub) in &lines {
        longest = longest.max(char_count(sub.cmd.name));
    }
    let col = if lines.is_empty() && !show_help {
        0
    } else {
        usage_column_width(longest, width)
    };

    let default_title = meta.subcommand_help_heading().unwrap_or("Commands");
    let mut headings = vec![None];
    for (_, sub) in &lines {
        let heading = command_help_section(sub, default_title);
        if !headings.contains(&heading) {
            headings.push(heading);
        }
    }
    // A section sits where its first-ordered command does, so `display_order` on one command
    // can move a whole section. Sections nothing orders keep their first-seen order, the
    // unheaded one leading, and the built-in `help` row never orders its section.
    headings.sort_by_key(|heading| {
        lines
            .iter()
            .filter(|(_, sub)| command_help_section(sub, default_title) == *heading)
            .map(|(_, sub)| sub.display_order().unwrap_or(999))
            .min()
            .unwrap_or(999)
    });
    for heading in headings {
        write_heading(out, heading.unwrap_or(default_title), style);
        // A `help_heading` on a subcommand builds a section like a flag's does, so it takes
        // prose on the same terms: the long page only, and only once declared.
        if long && let Some(prose) = heading.and_then(|title| heading_help(meta, title)) {
            write_wrapped_indented(out, prose, width, 2);
            out.put_char('\n');
        }
        for (_, sub) in lines
            .iter()
            .filter(|(_, sub)| command_help_section(sub, default_title) == heading)
        {
            entry(
                out,
                sub.cmd.name,
                &style.command(sub.cmd.name),
                command_row(sub, default_name == Some(sub.cmd.name)).as_deref(),
                col,
                width,
                meta.next_line_help(),
            );
        }
        if heading.is_none() && show_help {
            entry(
                out,
                HELP_SUBCOMMAND,
                &style.command(HELP_SUBCOMMAND),
                Some(HELP_SUBCOMMAND_SUMMARY),
                col,
                width,
                meta.next_line_help(),
            );
        }
    }
}

/// Everything that follows a command's name in its parent's list, as one string.
///
/// Aliases and deprecation trail the summary rather than sitting beside the name, so they wrap
/// with the text instead of pushing every description out of the column.
fn command_row<'a>(sub: &'a CommandMeta<'a>, is_default: bool) -> Option<Cow<'a, str>> {
    // A command that wrote only a long description still has a summary: its first line. Both
    // pages read the same one, so `-h` never says less about a command than `--help` does.
    let summary = summarize(sub.about)
        .or_else(|| summarize(sub.long_about.and_then(|about| about.lines().next())));
    // Visible aliases only: a hidden alias works and is not advertised, which is the whole of
    // the distinction.
    let mut visible_aliases = sub
        .cmd
        .aliases
        .iter()
        .copied()
        .filter(|a| !sub.hidden_aliases().contains(a))
        .peekable();
    let label = deprecation_label(
        sub.deprecated(),
        sub.deprecated_warn_at(),
        sub.deprecated_remove_at(),
    );
    // A summary and nothing else is what almost every row is, and borrowing it there keeps the
    // whole list off the allocator — which `usage --help` notices, since it renders one.
    if visible_aliases.peek().is_none() && label.is_none() && !is_default {
        return summary.map(Cow::Borrowed);
    }
    let mut row = String::new();
    if let Some(summary) = summary {
        row.put_str(summary);
    }
    if visible_aliases.peek().is_some() {
        if !row.is_empty() {
            row.put_char(' ');
        }
        row.put_str("[aliases: ");
        for (index, alias) in visible_aliases.enumerate() {
            if index > 0 {
                row.put_str(", ");
            }
            row.put_str(alias);
        }
        row.put_char(']');
    }
    if let Some(label) = label {
        if !row.is_empty() {
            row.put_char(' ');
        }
        row.put_str(&label);
    }
    if is_default {
        if !row.is_empty() {
            row.put_char(' ');
        }
        row.put_str("(default)");
    }
    Some(Cow::Owned(row))
}

/// The bodies of a `flatten_help` command's subcommands, in place of its command list.
///
/// Each one's rows are written by [`write_row`] like the page's own, except that the long
/// page's notes sit at the block indent rather than under a column: every subcommand has its
/// own columns, and notes aligned to one of them would wander from body to body.
fn flat_commands(
    out: &mut String,
    path: &[&str],
    meta: &CommandMeta<'_>,
    width: usize,
    long: bool,
    style: Style,
) {
    let mut visible: Vec<_> = meta.subcommands.iter().filter(|sub| !sub.hide()).collect();
    order_commands(&mut visible);
    for sub in visible {
        let mut sub_path = path.to_vec();
        sub_path.push(sub.cmd.name);
        write_heading(out, &joined(&sub_path, " "), style);
        let about = if long {
            sub.long_about.or(sub.about)
        } else {
            sub.about
        };
        if let Some(about) = about.filter(|about| !about.is_blank()) {
            write_wrapped_indented(out, about.trimmed_end(), width, 0);
        }
        command_deprecation(out, sub, 0, width);

        let positional_args = positional_args(sub);
        let mut args: Vec<_> = positional_args
            .filter(|arg| {
                !arg.hide() && !hidden_on(long, arg.hide_short_help(), arg.hide_long_help())
            })
            .collect();
        order_args(&mut args, positional_args);
        let mut flags: Vec<FlagMetaRef<'_>> = sub
            .flags()
            .filter(|flag| {
                !flag.flag().global()
                    && !flag.hide()
                    && !hidden_on(long, flag.hide_short_help(), flag.hide_long_help())
            })
            .collect();
        order_flags(&mut flags, sub.flags());
        let arg_col = args
            .iter()
            .map(|&arg| char_count(&arg_usage(arg)))
            .max()
            .map(|longest| usage_column_width(longest, width))
            .unwrap_or(0);
        let flag_col = flags
            .iter()
            .map(|&flag| char_count(&column_usage(flag)))
            .max()
            .map(|longest| usage_column_width(longest, width))
            .unwrap_or(0);
        let layout = RowLayout {
            col: arg_col,
            width,
            next_line: meta.next_line_help(),
            long,
            aligned: false,
            style,
        };
        for arg in args {
            write_row(out, &Row::arg(arg, &arg_usage(arg)), layout);
        }
        let layout = RowLayout {
            col: flag_col,
            ..layout
        };
        for flag in flags {
            write_row(out, &Row::flag(flag, &column_usage(flag)), layout);
        }
        if flatten_help(sub) {
            flat_commands(out, &sub_path, sub, width, long, style);
        }
        out.put_char('\n');
    }
}

/// The section a flag appears under: its own heading, else the flatten site's
/// `next_help_heading` when this flag arrived through that group.
fn flag_help_heading<'a>(meta: &'a CommandMeta<'a>, flag: FlagMetaRef<'a>) -> Option<&'a str> {
    flag.help_heading()
        .or_else(|| flatten_site_heading(meta.flatten_groups, flag))
}

fn flatten_site_heading<'a>(
    groups: &'a [crate::spec::FlattenGroup<'a>],
    flag: FlagMetaRef<'_>,
) -> Option<&'a str> {
    for group in groups {
        if group
            .meta
            .flags()
            .any(|candidate| candidate.flag().ptr_eq(flag.flag()))
        {
            return group
                .help_heading
                .or_else(|| flatten_site_heading(group.meta.flatten_groups, flag));
        }
        if let Some(heading) = flatten_site_heading(group.meta.flatten_groups, flag) {
            return Some(heading);
        }
    }
    None
}

/// The prose introducing a section, from this command's own declarations or from a
/// flattened type that declared the text where it declared the group.
fn heading_help<'a>(meta: &'a CommandMeta<'a>, title: &str) -> Option<&'a str> {
    if let Some(found) = meta
        .headings()
        .iter()
        .find(|heading| heading.title == title)
        .map(|heading| heading.help)
    {
        return Some(found);
    }
    // The host's own declaration wins; only then does a flattened type get to speak for
    // the section it contributed.
    meta.flatten_groups
        .iter()
        .find_map(|group| heading_help(group.meta, title))
}

/// Where a rendered section goes: the page, plus the two partitions a template can name, and
/// the style its headings are written in.
///
/// One value rather than three parameters, because the three strings always travel together —
/// a section written to the page but not to its partition is a bug, not a configuration.
struct SectionSink<'s> {
    page: &'s mut String,
    ungrouped: &'s mut String,
    grouped: &'s mut String,
    style: Style,
}

/// One section per heading, unheaded first, while also keeping the named and default groups
/// available to a template.
fn split_groups_section<'m, T>(
    sink: SectionSink<'_>,
    default_title: &str,
    width: usize,
    items: &[T],
    heading_of: impl Fn(&T) -> Option<&'m str>,
    prose_of: impl Fn(&str) -> Option<&'m str>,
    mut write_item: impl FnMut(&mut String, &T),
) {
    // A thin shell over one non-generic body: every section on both pages shares it, rather
    // than each call site inlining its own copy of the grouping loop.
    grouped_sections(
        sink,
        default_title,
        width,
        items.len(),
        &|index| items.get(index).and_then(&heading_of),
        &prose_of,
        &mut |out, index| {
            if let Some(item) = items.get(index) {
                write_item(out, item);
            }
        },
    );
}

#[inline(never)]
fn grouped_sections<'m>(
    sink: SectionSink<'_>,
    default_title: &str,
    width: usize,
    len: usize,
    heading_of: &dyn Fn(usize) -> Option<&'m str>,
    prose_of: &dyn Fn(&str) -> Option<&'m str>,
    write_item: &mut dyn FnMut(&mut String, usize),
) {
    // Headings in first-seen order, with the unheaded group before them. Collected rather
    // than sorted so that "first seen" means what it says.
    let mut headings: Vec<Option<&str>> = Vec::new();
    for index in 0..len {
        let heading = heading_of(index);
        if !headings.contains(&heading) {
            headings.push(heading);
        }
    }
    if let Some(index) = headings.iter().position(Option::is_none) {
        // The unheaded group moves to the front, the rest keeping their order.
        if let Some(upto) = headings.get_mut(..=index) {
            upto.rotate_right(1);
        }
    }

    for heading in headings {
        let mut section = String::new();
        write_heading(&mut section, heading.unwrap_or(default_title), sink.style);
        // Between the heading and its entries, where a reader looking at the section is
        // already looking. Written verbatim like an admonition rather than rewrapped, so
        // an author's own line breaks survive and the reference renderer can match it.
        //
        // Only a declared heading takes prose. The default title names the group that
        // exists because entries did not ask for a section, and it is not one title: the
        // same unheaded flags render under `Flags` here and under `Global Flags` in a
        // Markdown page, so keying prose to it would mean different things per renderer.
        if let Some(prose) = heading.and_then(prose_of) {
            write_wrapped_indented(&mut section, prose, width, 2);
            section.put_char('\n');
        }
        for index in (0..len).filter(|&index| heading_of(index) == heading) {
            write_item(&mut section, index);
        }
        sink.page.put_str(&section);
        match heading {
            Some(_) => sink.grouped.put_str(&section),
            None => sink.ungrouped.put_str(&section),
        }
    }
}

fn order_args<'a>(items: &mut Vec<ArgMetaRef<'a>>, declared: ArgMetaIter<'a>) {
    let mut positions: Vec<(crate::spec::MetaIdentity, usize)> = declared
        .enumerate()
        .map(|(i, item)| (item.identity_key(), i))
        .collect();
    positions.sort_unstable_by_key(|&(k, i)| (k, i));
    positions.dedup_by_key(|(k, _)| *k);
    let mut keyed: Vec<((usize, usize), ArgMetaRef<'a>)> = items
        .drain(..)
        .map(|item| {
            let position = positions
                .binary_search_by_key(&item.identity_key(), |&(k, _)| k)
                .map_or(usize::MAX, |idx| positions[idx].1);
            (
                (
                    item.display_order()
                        .map_or(position, |order| order as usize),
                    position,
                ),
                item,
            )
        })
        .collect();
    sort_rows(&mut keyed, &mut |a, b| a.0.cmp(&b.0));
    items.extend(keyed.into_iter().map(|(_, item)| item));
}

fn order_flags<'a>(items: &mut Vec<FlagMetaRef<'a>>, declared: FlagMetaIter<'a>) {
    let mut positions: Vec<(crate::spec::MetaIdentity, usize)> = declared
        .enumerate()
        .map(|(i, item)| (item.identity_key(), i))
        .collect();
    positions.sort_unstable_by_key(|&(k, i)| (k, i));
    positions.dedup_by_key(|(k, _)| *k);
    let mut keyed: Vec<((usize, usize), FlagMetaRef<'a>)> = items
        .drain(..)
        .map(|item| {
            let position = positions
                .binary_search_by_key(&item.identity_key(), |&(k, _)| k)
                .map_or(usize::MAX, |idx| positions[idx].1);
            (
                (
                    item.display_order()
                        .map_or(position, |order| order as usize),
                    position,
                ),
                item,
            )
        })
        .collect();
    sort_rows(&mut keyed, &mut |a, b| a.0.cmp(&b.0));
    items.extend(keyed.into_iter().map(|(_, item)| item));
}

fn order_commands(items: &mut Vec<&&CommandMeta<'_>>) {
    fn compare(a: &CommandMeta<'_>, b: &CommandMeta<'_>) -> core::cmp::Ordering {
        a.display_order()
            .unwrap_or(999)
            .cmp(&b.display_order().unwrap_or(999))
            .then_with(|| a.cmd.name.cmp(b.cmd.name))
    }
    sort_rows(items, &mut |a, b| compare(a, b));
}

fn command_help_section<'a>(sub: &'a CommandMeta<'a>, default_title: &str) -> Option<&'a str> {
    sub.help_heading()
        .filter(|heading| *heading != default_title)
}

fn joined_list(list: StrList<'_>, sep: &str) -> String {
    let mut out = String::new();
    for (i, item) in list.enumerate() {
        if i > 0 {
            out.put_str(sep);
        }
        out.put_str(item);
    }
    out
}

/// The bracketed notes after an entry's help, composed before the narrow layout wraps them.
fn inline_annotations(
    choices: &[&str],
    env: Option<&str>,
    environment: Option<&str>,
    default: StrList<'_>,
    suffix: Option<&str>,
) -> Option<String> {
    let mut out = String::new();
    let mut push = |part: &str| {
        if !out.is_empty() {
            out.put_char(' ');
        }
        out.put_str(part);
    };
    if !choices.is_empty() {
        push(&cat(&["[", &joined(choices, ", "), "]"]));
    }
    if let Some(env) = env {
        push(&cat(&["[env: ", env, "]"]));
    }
    if let Some(environment) = environment {
        push(environment);
    }
    if !default.is_empty() {
        push(&cat(&["(default: ", &joined_list(default, ", "), ")"]));
    }
    if let Some(suffix) = suffix {
        push(suffix);
    }
    (!out.is_empty()).then_some(out)
}

/// A narrow entry's description with its annotations joined on.
///
/// The wide layout gives each annotation a line of its own; the narrow one has no room for
/// that, so they ride along with the description — and they have to be joined *before* it is
/// wrapped, or an entry with a long description keeps its `[env: …]` out past the column the
/// wrapping was supposed to bring the text back into.
///
/// A description with nothing to add to it is borrowed rather than copied, which is most of
/// them.
fn with_annotations<'a>(
    help: Option<&'a str>,
    annotations: Option<String>,
) -> Option<Cow<'a, str>> {
    match (summarize(help), annotations) {
        (Some(help), None) => Some(Cow::Borrowed(help)),
        (None, Some(annotations)) => Some(Cow::Owned(annotations)),
        (Some(help), Some(annotations)) => Some(Cow::Owned(cat(&[help, " ", &annotations]))),
        (None, None) => None,
    }
}

/// How a usage line writes a flag: its first long form, or its short if that is all it has.
///
/// Shared with the diagnostics for the same reason as [`arg_usage`], and gated with them: under
/// `spec` alone nothing calls it, and a `dead_code` warning is an error in this workspace.
#[cfg(feature = "diagnostics")]
pub(crate) fn flag_spelling(meta: FlagMetaRef<'_>) -> String {
    let flag = meta.flag();
    flag.longs()
        .find(|long| !meta.hidden_longs().contains(long))
        .map(long_form)
        .or_else(|| {
            flag.shorts()
                .iter()
                .find(|short| !meta.hidden_shorts().contains(short))
                .map(|short| short_form(*short))
        })
        .or_else(|| flag.negate().map(long_form))
        .unwrap_or_else(|| flag.name().to_string())
}

fn display_usage_masked(meta: FlagMetaRef<'_>, show: &Shown) -> String {
    let usage = flag_usage_masked(meta, show);
    match meta.flag().negate().filter(|_| show.negate) {
        // A flag whose only spelling is its negation has nothing before it: the name prefix
        // would repeat the spelling, so `flag_usage_masked` writes nothing and the negation
        // is the whole entry. Joining with a space put one at the front of the column.
        Some(negate) if usage.is_empty() => long_form(negate),
        Some(negate) if show.long.is_none() && show.short.is_none() => {
            cat(&[&usage, " --", negate])
        }
        Some(negate) => cat(&[&usage, " / --", negate]),
        None => usage,
    }
}

/// The width of the short column: `-x, `, or the blank that stands in for it.
///
/// Fixed, because a short form is one character. clap's, measured.
const SHORT_COL: usize = 4;

/// A flag as the *flags section* lists it, with its long form in a column of its own.
///
/// Separate from [`flag_usage`], which feeds the usage line — `Usage: ex [-f --force]` must
/// not be padded, and this must be. clap's shape, measured from clap 4:
///
/// ```text
///       --github-release
///   -n, --dry-run
///   -o, --output <OUTPUT>
///   -j <JOBS>
/// ```
///
/// Two rules in there worth stating. The short column is only spent where there is a long form
/// to line up *with*: a flag with no long one writes `-j <JOBS>` and does not pad, which is
/// what clap does. And a flag with neither — usage can name one the forms do not imply,
/// `verbose: -v`, which clap has no equivalent for — takes the same path as short-only.
fn column_usage(meta: FlagMetaRef<'_>) -> String {
    column_usage_masked(meta, &Shown::all(meta))
}

fn column_usage_masked(meta: FlagMetaRef<'_>, show: &Shown) -> String {
    let rest = display_usage_masked(meta, show);
    let Some(long) = show.long else {
        return rest;
    };
    // Only when the text actually begins with the long form. The `name:` prefix case does not,
    // and splitting it would put `verbose:` in a column meant for `-v, `.
    let Some(at) = find_str(&rest, &long_form(long)) else {
        return rest;
    };
    let (before, after) = rest.split_at(at);
    let short = before.trimmed();
    // Only a bare short form belongs in the short column. A flag may carry a declared name the
    // forms do not imply — `jobs: -j --parallel` — and that prefix is not something to line up
    // with a comma after: it rendered `jobs: -j,--parallel`, losing the space entirely, because
    // the glued string is already wider than the column.
    let bare_short = short.is_empty()
        || (short.starts_with('-') && !short.starts_with("--") && char_count(short) == 2);
    if !bare_short {
        return rest;
    }
    let short = match short {
        "" => String::new(),
        s => format!("{s},"),
    };
    format!("{short:<SHORT_COL$}{after}")
}

/// A blank line between examples, and none above the first or below the last.
///
/// A CLI with a handful of examples reads as a list either way; one with twenty — mise has
/// that many on its front page — reads as a wall of commands without the separation, and
/// there is no way to tell where the interesting one is. The same rule applies to both
/// pages, so `-h` and `--help` do not disagree about how a list is spaced.
fn examples_section(out: &mut String, examples: &[Example<'_>], long: bool, style: Style) {
    if examples.is_empty() {
        return;
    }
    write_heading(out, "Examples", style);
    for (index, example) in examples.iter().enumerate() {
        if index > 0 {
            out.put_char('\n');
        }
        if let Some(header) = example.header {
            put(out, &["  ", header, ":\n"]);
        }
        // The long page describes the command before it, which is the order the reference
        // prints them in: the description introduces the line rather than commenting on it.
        if let Some(help) = example.help.filter(|_| long) {
            line_at(out, 4, help);
        }
        put(out, &["    $ ", example.code, "\n"]);
    }
}

/// The width help is wrapped to.
///
/// A fixed width wins over terminal detection and the maximum, as in clap. Zero means
/// unbounded for either setting.
///
/// Without a declaration the width is whatever the terminal says it is: `COLUMNS` first,
/// since that is how a user or a test says what to assume, then the terminal itself through
/// [`crate::tty::columns`], and 80 only when neither answers — a redirected page, a build
/// log. `COLUMNS` alone used to be the whole rule, which meant almost every CLI wrapped at
/// 80 on a terminal twice that wide, because no shell exports it.
fn terminal_width(meta: &CommandMeta<'_>) -> usize {
    if let Some(width) = meta.term_width() {
        return if width == 0 {
            usize::MAX
        } else {
            usize::from(width)
        };
    }
    let detected = std::env::var("COLUMNS")
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|columns| *columns > 0)
        .or_else(probed_width)
        .unwrap_or(80);
    match meta.max_term_width() {
        Some(0) | None => detected,
        Some(max) => detected.min(usize::from(max)),
    }
}

/// The terminal's width — except under this crate's own tests, which have no business
/// measuring the developer's window.
///
/// `cargo test` leaves the harness's standard output attached to the terminal it was started
/// from, so a page rendered in a test would be laid out for whatever that window happened to
/// be and would match a pinned expectation only at 80 columns. A test that cares about a
/// width says so with `term_width`; one that does not gets the same page everywhere.
fn probed_width() -> Option<usize> {
    if cfg!(test) {
        return None;
    }
    crate::tty::columns()
}

/// Keep a single long spelling from narrowing every description on the page.
///
/// After the two-space indent and gap, usage gets at most two fifths of what remains. Entries
/// beyond the cap use block layout on their own; an explicitly unbounded page keeps its natural
/// column.
#[inline(never)]
fn usage_column_width(longest: usize, terminal_width: usize) -> usize {
    if terminal_width == usize::MAX {
        return longest;
    }
    let available = terminal_width.saturating_sub(4);
    let cap = available / 5 * 2 + available % 5 * 2 / 5;
    longest.min(cap)
}

/// Everything `--help` prints.
///
/// The same content as [`short_help`] through a wider layout: help is aligned into a column and
/// wrapped, the long form of each description is preferred over the short one, and the
/// annotations — choices, environment, default — each get their own line.
///
/// An entry whose help contains a line break is laid out as a block instead, its text indented
/// under the usage rather than beside it, because there is no column that keeps a line the
/// author already broke readable.
pub fn long_help(spec: &Spec<'_>, path: &[&str], chain: &[&CommandMeta<'_>]) -> String {
    with_default_command_help(
        spec,
        path,
        chain,
        true,
        Style::PLAIN,
        false,
        long_help_with(spec, path, chain, false),
    )
}

fn long_help_with(
    spec: &Spec<'_>,
    path: &[&str],
    chain: &[&CommandMeta<'_>],
    inherit_version_actions: bool,
) -> String {
    assemble(
        spec,
        path,
        chain,
        &page_sections(
            spec,
            path,
            chain,
            true,
            inherit_version_actions,
            false,
            Style::PLAIN,
        ),
        Style::PLAIN,
    )
}

/// Write text with every line indented, leaving blank lines blank.
///
/// An indented empty line would be trailing whitespace, which the reference does not emit and
/// a diff would show as a line that is not empty.
fn write_indented(out: &mut String, text: &str, indent: usize) {
    for (i, line) in lines_of(text).into_iter().enumerate() {
        // The first line is always indented, even when it is empty, and later blank lines are
        // left blank. That is not a choice: the reference writes the indent literally before the
        // text and indents the *rest* with a filter that skips blanks, so an opening empty line
        // comes out as whitespace and a later one does not.
        // `is_empty`, not `trim().is_empty()`: the reference's filter skips a line with nothing
        // on it and still indents one that holds only spaces, so emptying the latter would lose
        // whitespace the author wrote.
        if i == 0 || !line.is_empty() {
            line_at(out, indent, line);
        } else {
            out.put_char('\n');
        }
    }
    // A text that ends with a break has a blank line at the end, and `lines()` does not report
    // it. The reference writes the text verbatim, so the blank is part of what it prints.
    if text.ends_with('\n') {
        out.put_char('\n');
    }
}

/// One entry: its usage, and its help either beside it or beneath it.
fn entry(
    out: &mut String,
    usage: &str,
    painted: &str,
    help: Option<&str>,
    col: usize,
    width: usize,
    next_line: bool,
) -> usize {
    // The column layout only works for text that has not been broken already, and only when
    // there is room left for it to say anything.
    let indent = 2 + col + 2;
    let room = width.saturating_sub(indent);
    // A long outlier leaves the shared column to ordinary entries, but keeps its own help on
    // the row when at least a useful line of prose remains.
    let overflow = char_count(usage) > col;
    let inline_start = if overflow {
        2 + char_count(usage) + 2
    } else {
        indent
    };
    let inline_room = width.saturating_sub(inline_start);
    let can_inline = !next_line
        && if overflow {
            inline_room >= MIN_INLINE_HELP_WIDTH
        } else {
            room >= 10
        };
    let block = !can_inline;
    let block_indent = if !next_line && width.saturating_sub(indent) >= 10 {
        indent
    } else {
        BLOCK_INDENT
    };
    let Some(help) = help.filter(|h| !h.is_blank()) else {
        line_at(out, 2, painted);
        // An entry with nothing in the column still has annotations to place, and the column is
        // where they go: it is this entry's row that is empty, not the table's.
        return if block { block_indent } else { indent };
    };

    if block {
        line_at(out, 2, painted);
        write_wrapped_indented(out, help, width, block_indent);
        return block_indent;
    }

    if overflow {
        wrap_lead(
            out,
            &["  ", painted, "  "],
            help,
            inline_room,
            room,
            indent,
            true,
        );
        return indent;
    }

    // Assembled rather than formatted. This is the row every entry on every page takes, and
    // `{usage:<col$}` drags in the whole formatting machinery to pad a string — and would pad
    // a coloured usage by its escapes as well as its text.
    out.put_str("  ");
    out.put_str(painted);
    // Padded by characters, measured on the plain spelling: a usage can hold a `…`.
    for _ in 0..col.saturating_sub(char_count(usage)) {
        out.put_char(' ');
    }
    out.put_str("  ");
    // Text that already fits is text `wrap` would hand straight back, so skip it and the two
    // allocations it makes. Worth the check because it is the common case — most descriptions
    // are shorter than the column leaves room for.
    if fits(help, room) {
        out.put_str(help);
        out.put_char('\n');
        return indent;
    }

    wrap_lead(out, &[], help, room, room, indent, false);
    // No blank line after a wrapped entry. The reference's template asks for one, and its
    // whitespace trimming eats it before it reaches the output — so a wrapped entry is followed
    // directly by the next, and matching means matching that.
    indent
}

/// Wrapped text, written out: the first line follows `lead`, the others sit at `indent` with
/// blank ones left blank.
///
/// `per_line` wraps each line the text already has on its own, the first to `first_width` and
/// the rest to `width`; without it the text is wrapped as one, to `width`, and a line of nothing
/// but spaces vanishes rather than staying a blank.
fn wrap_lead(
    out: &mut String,
    lead: &[&str],
    text: &str,
    first_width: usize,
    width: usize,
    indent: usize,
    per_line: bool,
) {
    let mut first = true;
    let mut emit = |line: &str| {
        if first {
            first = false;
            put(out, lead);
            out.put_str(line);
            out.put_char('\n');
        } else if line.is_empty() {
            out.put_char('\n');
        } else {
            line_at(out, indent, line);
        }
    };
    if per_line {
        let mut index = 0;
        let mut rest = Some(text);
        while let Some(remaining) = rest {
            let (line, next) = split_line(remaining);
            rest = next;
            wrap_lines(
                line,
                if index == 0 { first_width } else { width },
                &mut emit,
            );
            index += 1;
        }
    } else {
        wrap_lines(text, width, &mut emit);
    }
}

/// Wrap an overflowing entry's description across the width below its usage.
fn write_wrapped_block(out: &mut String, help: &str, width: usize) {
    write_wrapped_indented(out, help, width, BLOCK_INDENT);
}

#[inline(never)]
fn write_wrapped_indented(out: &mut String, help: &str, width: usize, indent: usize) {
    let room = width.saturating_sub(indent);
    wrap_lines(help, room, &mut |line| {
        if line.is_empty() {
            out.put_char('\n');
        } else {
            line_at(out, indent, line);
        }
    });
}

/// Whether [`wrap`] would return this text unchanged as a single line.
///
/// True only for text already spelled the way `wrap` spells it — one line, single spaces
/// between words, none at either end — and no wider than the room available.
///
/// Answering conservatively is free: a false answer costs only the wrap it was going to avoid,
/// and `wrap` returns the same single line anyway. So this reads bytes rather than characters —
/// a byte count is never below a character count, which settles the width without counting, and
/// anything non-ASCII is handed to `wrap` rather than reasoned about here, since the whitespace
/// it would fold is not all ASCII.
fn fits(text: &str, room: usize) -> bool {
    if text.len() > room {
        return false;
    }
    // The start counts as a space so that a leading one, which `wrap` would drop, fails here.
    let mut after_space = true;
    for &byte in text.as_bytes() {
        match byte {
            // A run of spaces collapses, which is `wrap` rewriting the text.
            b' ' if after_space => return false,
            b' ' => after_space = true,
            // Any other whitespace becomes a space, and any non-ASCII byte may be some.
            b'\t' | b'\n' | b'\r' | 0x0b | 0x0c => return false,
            0x80.. => return false,
            _ => after_space = false,
        }
    }
    // A trailing space would be dropped too.
    !after_space
}

/// Break text at word boundaries to fit a width, keeping any breaks it already has.
///
/// The width of the line under construction is carried along rather than recounted for each
/// word. Recounting made this quadratic in the length of a line, which went unnoticed while
/// only the long page wrapped and was 3% of `usage --help` once the command list did too.
#[inline(never)]
fn wrap_lines(text: &str, width: usize, emit: &mut dyn FnMut(&str)) {
    let mut emitted = false;
    let mut line = String::new();
    let mut rest = Some(text);
    while let Some(remaining) = rest {
        let (paragraph, next) = split_line(remaining);
        rest = next;
        if paragraph.is_empty() {
            emit("");
            emitted = true;
            continue;
        }
        if paragraph.starts_with("    ") || paragraph.starts_with('\t') {
            emit(paragraph);
            emitted = true;
            continue;
        }
        let trimmed = paragraph.trimmed();
        let leading_trimmed = paragraph.trim_start_matches(' ');
        let (prefix, body) = match list_prefix(leading_trimmed) {
            Some((marker, body)) => (
                &paragraph[..paragraph.len() - leading_trimmed.len() + marker.len()],
                body,
            ),
            None => ("", trimmed),
        };
        let prefix_width = char_count(prefix);
        let body_width = width.saturating_sub(prefix_width);
        // The line under construction, prefix included; `words` says whether it holds any yet.
        line.clear();
        line.put_str(prefix);
        let mut words = false;
        let mut line_width = 0;
        for word in body.split_whitespace() {
            let word_width = char_count(word);
            if words && line_width + 1 + word_width > body_width {
                emit(&line);
                emitted = true;
                line.clear();
                put_pad(&mut line, prefix_width);
                words = false;
                line_width = 0;
            }
            if words {
                line.put_char(' ');
                line_width += 1;
            }
            line.put_str(word);
            words = true;
            line_width += word_width;
        }
        if words {
            emit(&line);
            emitted = true;
        }
    }
    if !emitted {
        emit("");
    }
}

#[cfg(test)]
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    wrap_lines(text, width, &mut |line| lines.push(line.to_string()));
    lines
}

fn list_prefix(line: &str) -> Option<(&str, &str)> {
    for marker in ["* ", "- ", "+ "] {
        if let Some(body) = line.strip_prefix(marker) {
            return Some((marker, body));
        }
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 && line.as_bytes().get(digits..digits + 2) == Some(b". ") {
        return Some(line.split_at(digits + 2));
    }
    None
}

/// The annotations, each on its own line as the wider layout puts them.
///
/// `indent` is where the entry above them ended up: the description column when the
/// description reached it, and [`BLOCK_INDENT`] when it did not. An annotation is a note about
/// the same entry, so it belongs under the text it qualifies rather than in the gutter beside a
/// column it is ignoring.
fn long_annotations(out: &mut String, row: &Row<'_>, layout: AnnotationLayout) {
    let AnnotationLayout { indent, width } = layout;
    let Row {
        choices,
        env,
        env_fallback,
        deprecated_env,
        default,
        ..
    } = *row;
    // Most entries annotate nothing, and this is called for every one of them — so the indent
    // is not built until there is a line to put it on.
    if choices.is_empty()
        && env.is_none()
        && env_fallback.is_empty()
        && deprecated_env.is_empty()
        && default.is_empty()
    {
        return;
    }
    let mut note = |prefix: &str, body: &str, suffix: &str| {
        write_wrapped_indented(out, &cat(&[prefix, body, suffix]), width, indent);
    };
    if !choices.is_empty() {
        note("[possible values: ", &joined(choices, ", "), "]");
    }
    if let Some(env) = env {
        note("[env: ", env, "]");
    }
    for env in env_fallback {
        note("[env fallback: ", env, "]");
    }
    for env in deprecated_env {
        note("[deprecated env: ", env, "]");
    }
    if !default.is_empty() {
        note("(default: ", &joined_list(default, ", "), ")");
    }
}

#[derive(Clone, Copy)]
struct AnnotationLayout {
    indent: usize,
    width: usize,
}

fn admonitions(out: &mut String, blocks: &[AdmonitionMeta<'_>], width: usize) {
    for block in blocks {
        let label = match block.kind {
            AdmonitionKind::Note => "Note",
            AdmonitionKind::Warning => "Warning",
        };
        write_labelled(out, label, block.text, width, 4);
    }
}

fn write_labelled(out: &mut String, label: &str, text: &str, width: usize, indent: usize) {
    let continuation = indent + char_count(label) + 2;
    let mut lead = String::new();
    put_pad(&mut lead, indent);
    put(&mut lead, &[label, ": "]);
    let room = width.saturating_sub(continuation);
    wrap_lead(out, &[&lead], text, room, room, continuation, false);
}

/// A description reduced to what a list can show, or nothing if it says nothing.
fn summarize(text: Option<&str>) -> Option<&str> {
    text.map(|text| text.trimmed_end())
        .filter(|text| !text.is_empty())
}

#[inline(never)]
fn deprecation_label(
    message: Option<&str>,
    warn_at: Option<&str>,
    remove_at: Option<&str>,
) -> Option<String> {
    if message.is_none() && warn_at.is_none() && remove_at.is_none() {
        return None;
    }
    let mut out = String::from("[deprecated: ");
    let mut first = true;
    for (lead, part) in [
        ("", message),
        ("warns at ", warn_at),
        ("removed at ", remove_at),
    ] {
        if let Some(part) = part {
            if !first {
                out.put_str("; ");
            }
            first = false;
            put(&mut out, &[lead, part]);
        }
    }
    out.put_char(']');
    Some(out)
}

#[inline(never)]
fn command_deprecation(out: &mut String, meta: &CommandMeta<'_>, indent: usize, width: usize) {
    if let Some(label) = deprecation_label(
        meta.deprecated(),
        meta.deprecated_warn_at(),
        meta.deprecated_remove_at(),
    ) {
        write_wrapped_indented(out, &label, width, indent);
    }
}

/// A row's other environment names, for the short page. A hidden environment arrives here
/// already empty: see [`Row`].
fn inline_environment_notes(fallbacks: &[&str], deprecated: &[&str]) -> Option<String> {
    let mut out = String::new();
    for (label, names) in [
        ("[env fallback: ", fallbacks),
        ("[deprecated env: ", deprecated),
    ] {
        for name in names {
            if !out.is_empty() {
                out.put_char(' ');
            }
            put(&mut out, &[label, name, "]"]);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The path and metadata for a command, found by identity within a spec.
///
/// [`Error::Help`](crate::Error::Help) carries the `Command` the request was about, because the
/// parse tables are what a parse walks and the metadata is behind a feature. Rendering needs the
/// metadata and the path a user typed to reach it, and both are in the tree — so this walks it,
/// comparing addresses rather than names, which two commands can share.
///
/// `None` when the command is not in this spec, which means the two came from different CLIs.
pub fn find<'a>(
    spec: &Spec<'a>,
    cmd: &Command<'_>,
) -> Option<(Vec<&'a str>, Vec<&'a CommandMeta<'a>>)> {
    fn walk<'a>(
        path: &mut Vec<&'a str>,
        chain: &mut Vec<&'a CommandMeta<'a>>,
        meta: &'a CommandMeta<'a>,
        cmd: &Command<'_>,
    ) -> bool {
        chain.push(meta);
        if core::ptr::eq(meta.cmd, cmd) {
            return true;
        }
        for sub in meta.subcommands {
            path.push(sub.cmd.name);
            if walk(path, chain, sub, cmd) {
                return true;
            }
            path.pop();
        }
        chain.pop();
        false
    }

    let mut path = vec![spec.bin.unwrap_or(spec.name)];
    let mut chain = Vec::new();
    walk(&mut path, &mut chain, spec.root, cmd).then_some((path, chain))
}

/// The entries for `--help` and `--version`, which the parser supplies and no spec declares.
///
/// Listed because help is written for people: a reader looking for how to get help should find
/// it on the page. This reverses the rule these two used to follow — that a page lists exactly
/// what its spec declares — and the reason is that the spec has its own readers, and they are
/// not the ones reading this.
///
/// Four spellings each, because a CLI may have claimed either form for itself. The parser
/// yields to a declaration (`in_scope` looks a command's own flags up first), so a page that
/// claimed otherwise would be describing a flag that never binds.
mod supplied {
    use crate::spec::{FlagMetaDef, FlagMetaRef, FlagMetaTable};
    use crate::{ArgAction, FlagDef, FlagTable};

    static FLAGS: FlagTable<'static> = crate::flag_table![
        FlagDef {
            key: crate::HELP_LONG_KEY,
            name: "help",
            longs: &["help"],
            shorts: b"h",
            action: ArgAction::Help,
            ..FlagDef::BOOL
        },
        FlagDef {
            key: crate::HELP_LONG_KEY,
            name: "help",
            longs: &["help"],
            shorts: b"",
            action: ArgAction::Help,
            ..FlagDef::BOOL
        },
        // Named `h`, not `help`: the declared name is judged against the forms the entry shows,
        // and a short-only entry called `help` reads as a renamed flag — it printed `help: -h`.
        FlagDef {
            key: crate::HELP_SHORT_KEY,
            name: "h",
            longs: &[],
            shorts: b"h",
            action: ArgAction::Help,
            ..FlagDef::BOOL
        },
        FlagDef {
            key: crate::VERSION_LONG_KEY,
            name: "version",
            longs: &["version"],
            shorts: b"V",
            action: ArgAction::Version,
            ..FlagDef::BOOL
        },
        FlagDef {
            key: crate::VERSION_LONG_KEY,
            name: "version",
            longs: &["version"],
            shorts: b"",
            action: ArgAction::Version,
            ..FlagDef::BOOL
        },
        FlagDef {
            key: crate::VERSION_SHORT_KEY,
            name: "V",
            longs: &[],
            shorts: b"V",
            action: ArgAction::Version,
            ..FlagDef::BOOL
        },
    ];

    static METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
        &FLAGS,
        [
            FlagMetaDef {
                help: Some("Print help"),
                builtin: true,
                ..FlagMetaDef::EMPTY
            },
            FlagMetaDef {
                help: Some("Print help"),
                builtin: true,
                ..FlagMetaDef::EMPTY
            },
            FlagMetaDef {
                help: Some("Print help"),
                builtin: true,
                ..FlagMetaDef::EMPTY
            },
            FlagMetaDef {
                help: Some("Print version"),
                builtin: true,
                ..FlagMetaDef::EMPTY
            },
            FlagMetaDef {
                help: Some("Print version"),
                builtin: true,
                ..FlagMetaDef::EMPTY
            },
            FlagMetaDef {
                help: Some("Print version"),
                builtin: true,
                ..FlagMetaDef::EMPTY
            },
        ]
    );

    pub const HELP_BOTH: FlagMetaRef<'static> = FlagMetaRef::new(&METAS, 0);
    pub const HELP_LONG_ONLY: FlagMetaRef<'static> = FlagMetaRef::new(&METAS, 1);
    pub const HELP_SHORT_ONLY: FlagMetaRef<'static> = FlagMetaRef::new(&METAS, 2);
    pub const VERSION_BOTH: FlagMetaRef<'static> = FlagMetaRef::new(&METAS, 3);
    pub const VERSION_LONG_ONLY: FlagMetaRef<'static> = FlagMetaRef::new(&METAS, 4);
    pub const VERSION_SHORT_ONLY: FlagMetaRef<'static> = FlagMetaRef::new(&METAS, 5);
}

/// The supplied entries a page should list, given what the command already claims.
///
/// `--version` only where the parser actually accepts it: on a command whose table says so,
/// which the derive sets on the root when a version is declared. A page offering one that the
/// parser would refuse is worse than a page that stays quiet.
pub(crate) fn supplied_entries(cmd: &Command<'_>, taken: &[Form<'_>]) -> Vec<FlagMetaRef<'static>> {
    // Against the same set every other decision on this page uses, so a spelling claimed by a
    // hidden declaration or by a negation is claimed here too. Offering a `--help` that
    // something else binds is exactly the lie the model exists to prevent.
    let pick = |long: &str, short: u8, both, l, s| match (
        taken.contains(&Form::Long(long)),
        taken.contains(&Form::Short(short)),
    ) {
        (true, true) => None,
        (true, false) => Some(s),
        (false, true) => Some(l),
        (false, false) => Some(both),
    };

    let mut out = Vec::new();
    if !cmd.disable_help_flag() {
        out.extend(pick(
            "help",
            b'h',
            supplied::HELP_BOTH,
            supplied::HELP_LONG_ONLY,
            supplied::HELP_SHORT_ONLY,
        ));
    }
    // Only where the parser accepts one, which is the root of a CLI that declared a version.
    if cmd.version() && !cmd.disable_version_flag() {
        out.extend(pick(
            "version",
            b'V',
            supplied::VERSION_BOTH,
            supplied::VERSION_LONG_ONLY,
            supplied::VERSION_SHORT_ONLY,
        ));
    }
    out
}

/// Every flag a page should list, split into the command's own and the ones it inherits.
///
/// The rule the parser follows on the way down, and the same one the diagnostics suggest
/// from: a command's own flags, and from each ancestor only what it declared `global`.
///
/// Inherited flags were listed nowhere. `communique generate` accepts `--config`, `--verbose`
/// and `--quiet` from its root, and its page mentioned none of them — a flag a user can type
/// and cannot discover, which is the worst way for help to be wrong.
fn own_and_global<'a>(
    chain: &[&'a CommandMeta<'a>],
    inherit_version_actions: bool,
) -> (Vec<FlagMetaRef<'a>>, Vec<(FlagMetaRef<'a>, String)>) {
    let Some((here, ancestors)) = chain.split_last() else {
        return (Vec::new(), Vec::new());
    };
    let own: Vec<FlagMetaRef<'_>> = here.flags().filter(|f| !f.hide()).collect();

    fn negation<'f>(f: FlagMetaRef<'f>) -> Option<Form<'f>> {
        f.flag().negate().map(Form::Long)
    }

    let mut taken: Vec<Form<'_>> = Vec::new();
    let mut taken_negations: Vec<Form<'_>> = Vec::new();
    for f in here.flags() {
        push_forms(&mut taken, f);
        if let Some(form) = negation(f) {
            taken_negations.push(form);
        }
    }
    // A root page has nothing to inherit. Do not allocate another copy of every
    // spelling just to resolve shadowing against an empty ancestor list.
    let mut inherited = if ancestors.is_empty() {
        Vec::new()
    } else {
        // Every long and short anything in scope answers to, near or far: one of these always
        // beats a negation, so a negation survives only where none of them is the same word.
        let visits = |f: FlagMetaRef<'_>| {
            f.flag().global() || (inherit_version_actions && crate::is_version_flag(f.flag()))
        };
        let mut every_form: Vec<Form<'_>> = taken.clone();
        for meta in ancestors {
            for f in meta.flags().filter(|&f| visits(f)) {
                push_forms(&mut every_form, f);
            }
        }

        let mut keep: Vec<(usize, crate::spec::MetaIdentity, Shown<'_>)> = Vec::new();
        for (anc_idx, meta) in ancestors.iter().enumerate().rev() {
            for f in meta.flags().filter(|&f| visits(f)) {
                let show = Shown::surviving(f, &taken, &taken_negations, &every_form);
                // Reserved whether or not it is shown: a hidden one still binds, and so does one
                // whose every spelling something nearer already took.
                push_forms(&mut taken, f);
                if let Some(form) = negation(f) {
                    taken_negations.push(form);
                }
                if f.hide() || show.nothing() {
                    continue;
                }
                keep.push((anc_idx, f.identity_key(), show));
            }
        }
        let mut keyed: Vec<((usize, usize), (FlagMetaRef<'_>, String))> = Vec::new();
        for (anc_idx, meta) in ancestors.iter().enumerate() {
            for f in meta.flags() {
                if let Some((_, _, show)) = keep
                    .iter()
                    .find(|(a, id, _)| *a == anc_idx && *id == f.identity_key())
                {
                    let position = keyed.len();
                    let sort_key = (
                        f.display_order().map_or(position, |order| order as usize),
                        position,
                    );
                    keyed.push((sort_key, (f, column_usage_masked(f, show))));
                }
            }
        }
        sort_rows(&mut keyed, &mut |a, b| a.0.cmp(&b.0));

        keyed.into_iter().map(|(_, row)| row).collect()
    };

    // Last in the command's own section, which is where clap has them: they carry no
    // `help_heading`, so a CLI that groups its flags gets them at the end of the ungrouped
    // list rather than inside somebody's section.
    //
    // Given `taken` rather than the two lists: that set already counts hidden declarations and
    // negations, and a `--help` the page offers while something else binds it is exactly the
    // lie this whole model exists to prevent.
    let mut own = own;
    order_flags(&mut own, here.flags());
    // Forms *and* negations: `long_flag` asks `find_negation` before it offers `--version`,
    // so a declared negation beats a supplied flag even though it loses to a long.
    let claimed: Vec<Form<'_>> = taken.iter().chain(&taken_negations).copied().collect();
    if inherit_version_actions && let Some(root) = ancestors.first() {
        inherited.extend(
            supplied_entries(root.cmd, &claimed)
                .into_iter()
                .filter(|flag| {
                    matches!(
                        flag.flag().key(),
                        crate::VERSION_LONG_KEY | crate::VERSION_SHORT_KEY
                    )
                })
                .map(|flag| (flag, column_usage(flag))),
        );
    }
    own.extend(supplied_entries(here.cmd, &claimed));
    (own, inherited)
}

/// A named section of one command's help page.
///
/// `id` is a deterministic, command-local spelling suitable for `tool help <id>` and completion;
/// `title` is the heading users see. Topics include the ordinary Commands, Arguments, Flags,
/// and Global flags sections plus every declared `help_heading` group that has visible entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    pub id: String,
    pub title: String,
}

fn topic_id(title: &str) -> String {
    let mut out = String::new();
    let mut separator = false;
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            if separator && !out.is_empty() {
                out.put_char('-');
            }
            out.extend(ch.to_lowercase());
            separator = false;
        } else {
            separator = true;
        }
    }
    if out.is_empty() {
        "topic".to_string()
    } else {
        out
    }
}

fn topic_blocks<'m>(
    sections: &Sections,
    prose_of: impl Fn(&str) -> Option<&'m str>,
) -> Vec<(String, String)> {
    let mut topics: Vec<(String, String)> = Vec::new();
    for section in [&sections.commands, &sections.args, &sections.flags] {
        let mut title: Option<&str> = None;
        let mut block = String::new();
        let finish =
            |title: Option<&str>, block: &mut String, topics: &mut Vec<(String, String)>| {
                let Some(title) = title else {
                    block.clear();
                    return;
                };
                let text = block.trim().to_string();
                let Some((_, body)) = text.split_once('\n') else {
                    block.clear();
                    return;
                };
                if body.trim().is_empty() {
                    block.clear();
                    return;
                }
                if let Some((_, existing)) = topics.iter_mut().find(|(known, _)| known == title) {
                    // One heading can build a block in more than one section — args and flags
                    // both naming it — and each block introduces itself with the prose. Merged
                    // into the single topic that heading addresses, it must say it once.
                    let mut body = body;
                    if let Some(prose) = prose_of(title) {
                        let mut introduction = String::new();
                        write_indented(&mut introduction, prose, 2);
                        if let Some(rest) = body.strip_prefix(introduction.trim_end_matches('\n')) {
                            body = rest.trim_start_matches('\n');
                        }
                    }
                    if !existing.is_empty() {
                        existing.put_str("\n\n");
                    }
                    existing.put_str(body);
                } else {
                    topics.push((title.to_string(), text));
                }
                block.clear();
            };
        for line in section.lines() {
            let heading = (!line.starts_with(char::is_whitespace))
                .then(|| line.strip_suffix(':'))
                .flatten();
            if let Some(heading) = heading {
                finish(title, &mut block, &mut topics);
                title = Some(heading);
            }
            if title.is_some() {
                if !block.is_empty() {
                    block.put_char('\n');
                }
                block.put_str(line);
            }
        }
        finish(title, &mut block, &mut topics);
    }
    topics
}

fn topics_with_blocks(
    spec: &Spec<'_>,
    cmd: &Command<'_>,
    long: bool,
) -> Option<Vec<(Topic, String)>> {
    let (path, chain) = find(spec, cmd)?;
    let sections = page_sections(spec, &path, &chain, long, false, false, Style::PLAIN);
    let mut used = Vec::<String>::new();
    Some(
        topic_blocks(&sections, |title| heading_help(chain.last()?, title))
            .into_iter()
            .map(|(title, block)| {
                let base = topic_id(&title);
                let mut id = base.clone();
                let mut suffix = 2;
                while used.contains(&id) {
                    id = format!("{base}-{suffix}");
                    suffix += 1;
                }
                used.push(id.clone());
                (Topic { id, title }, block)
            })
            .collect(),
    )
}

/// List the addressable topics on one command's short or long help page.
pub fn topics(spec: &Spec<'_>, cmd: &Command<'_>, long: bool) -> Option<Vec<Topic>> {
    Some(
        topics_with_blocks(spec, cmd, long)?
            .into_iter()
            .map(|(topic, _)| topic)
            .collect(),
    )
}

/// Render one addressable help topic by its [`Topic::id`] or visible title.
///
/// The result contains the heading and its visible entries, independent of the page's
/// `help_template`. This makes a topic suitable for `tool help configuration`, an editor panel,
/// or an interactive picker without making the group a fake subcommand.
pub fn render_topic(spec: &Spec<'_>, cmd: &Command<'_>, topic: &str, long: bool) -> Option<String> {
    topics_with_blocks(spec, cmd, long)?
        .into_iter()
        .find(|(known, _)| known.id == topic || known.title.eq_ignore_ascii_case(topic))
        .map(|(_, mut block)| {
            block.put_char('\n');
            block
        })
}

/// The page a help request asks for, ready to print.
///
/// The two forms differ as clap has them: `-h` is the short one and `--help` the long one.
pub fn render(spec: &Spec<'_>, cmd: &Command<'_>, long: bool) -> Option<String> {
    let (path, chain) = find(spec, cmd)?;
    Some(if long {
        long_help(spec, &path, &chain)
    } else {
        short_help(spec, &path, &chain)
    })
}

/// Render a help page with an explicit colour policy.
pub fn render_styled(
    spec: &Spec<'_>,
    cmd: &Command<'_>,
    long: bool,
    style: Style,
) -> Option<String> {
    let (path, chain) = find(spec, cmd)?;
    Some(assembled_help(
        spec, &path, &chain, long, style, false, true,
    ))
}

/// Long help for a command and every visible descendant, in depth-first order.
///
/// # Panics
/// Panics without the `help-advanced` feature.
pub fn render_all(spec: &Spec<'_>, cmd: &Command<'_>) -> Option<String> {
    render_all_styled(spec, cmd, Style::PLAIN)
}

/// Recursive long help with an explicit colour policy.
///
/// # Panics
/// Panics without the `help-advanced` feature.
pub fn render_all_styled(spec: &Spec<'_>, cmd: &Command<'_>, style: Style) -> Option<String> {
    let (path, chain) = find(spec, cmd)?;
    Some(recursive_help(spec, path, chain, style, false))
}

/// The route the words took to a command, for rendering its page unambiguously.
///
/// Rebuilt by re-parsing, because [`Error::Help`](crate::Error::Help) carries the command and
/// not the way there — putting a route in it would put an allocation in every parser error.
/// The parse is deterministic, so walking the same argv reaches the same place.
///
/// `ex help config set` asks about a command *deeper* than the parse reached, so the route is
/// extended over [`Parser::help_span`](crate::Parser::help_span) — the words the parser itself
/// resolved as a command path, which is the only reading that cannot mistake a flag's value for
/// a command name.
///
/// `None` where the command is not below this spec at all, which a caller should treat as a
/// reason to fall back rather than a failure.
pub fn route_to<'t>(
    root: &'t Command<'t>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
) -> Option<Vec<&'t Command<'t>>> {
    route_to_with_features::<{ crate::PARSER_FEATURES_ALL }>(root, argv, cmd)
}

#[doc(hidden)]
pub fn route_to_with_features<'t, const FEATURES: u32>(
    root: &'t Command<'t>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
) -> Option<Vec<&'t Command<'t>>> {
    route_to_inner::<FEATURES>(root, argv, cmd, None)
}

fn route_to_inner<'t, const FEATURES: u32>(
    root: &'t Command<'t>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
    view: Option<&ViewMeta<'_>>,
) -> Option<Vec<&'t Command<'t>>> {
    let mut parser = crate::Parser::<FEATURES>::with_features(root, argv);
    if let Some(view) = view {
        parser = parser.with_view(view);
    }
    while let Some(event) = parser.next_event() {
        if event.is_err() {
            break;
        }
    }
    let (help_from, help_to) = parser.help_span();
    let mut route: Vec<&Command<'_>> = parser.command_path().into_iter().map(|(c, _)| c).collect();
    if route.is_empty() {
        route.push(root);
    }

    // Already there for `--help`, whose span is empty. For the `help` word the parse stopped at
    // the command that *saw* it, and the words naming the one being asked about are exactly the
    // span — which the parser resolved itself, one subcommand at a time.
    //
    // Taken from the parser rather than re-scanned out of `argv`, because only the parser knows
    // which tokens were in command position. Scanning every token from where the parse stopped
    // read `ex --config alpha help beta shared` as a descent into `alpha`, since a flag's
    // detached value is just a word — and the wrong mount's page passed the arrival check
    // below, both mounts being one address.
    //
    // By name and not by address for the same reason: looking for a child that *contains* the
    // target picks whichever mount comes first, which is the bug this function exists for.
    for token in argv.get(help_from..help_to).unwrap_or_default() {
        let here = *route.last()?;
        let word = token.as_encoded_bytes();
        // Through `find_named`, so this walk ranks names above aliases exactly as the parse
        // that reached here did. Matching on name and alias together instead answered with
        // whichever subcommand came first, which for a colliding word is a different command
        // than the one the parser selected.
        let next = crate::find_named(here, word)?;
        route.push(next);
    }
    // Only if the walk actually arrived: a caller should fall back rather than be handed a
    // page about some other command.
    core::ptr::eq(*route.last()?, cmd).then_some(route)
}

/// Recover a command route from the full argv of a declared executable view.
///
/// `argv` includes the view executable as argv0. The promoted root is inserted internally,
/// matching the derive-generated `parse_from_argv` without requiring callers to reconstruct its
/// private rewrite.
pub fn route_to_view<'t>(
    root: &'t Command<'t>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
    view: &ViewMeta<'_>,
) -> Option<Vec<&'t Command<'t>>> {
    route_to_view_with_features::<{ crate::PARSER_FEATURES_ALL }>(root, argv, cmd, view)
}

#[doc(hidden)]
pub fn route_to_view_with_features<'t, const FEATURES: u32>(
    root: &'t Command<'t>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
    view: &ViewMeta<'_>,
) -> Option<Vec<&'t Command<'t>>> {
    let words = argv.get(1..).unwrap_or_default();
    let mut rewritten =
        Vec::with_capacity(words.len() + view.root.split_ascii_whitespace().count());
    rewritten.extend(view.root.split_ascii_whitespace().map(std::ffi::OsStr::new));
    rewritten.extend_from_slice(words);
    route_to_inner::<FEATURES>(root, &rewritten, cmd, Some(view))
}

/// The same page, for a command reached by a known route.
///
/// [`render`] has only a `&Command` to go on and finds it by address. That is enough until one
/// `Subcommands` type is mounted under two parents: both splice the same `&'static [Command]`,
/// so the two mounts *are* one address and the search returns whichever comes first. A page for
/// the second one then carried the first one's path and the first one's globals.
///
/// The route tells them apart, and the parser has it — `Parser::command_path` is the sequence of
/// commands the words actually went through. Callers holding only a command keep [`render`] and
/// its answer; callers that parsed something should prefer this.
fn route_context<'a>(
    spec: &'a Spec<'a>,
    route: &[&Command<'_>],
) -> Option<(Vec<&'a str>, Vec<&'a CommandMeta<'a>>)> {
    let mut names = vec![spec.bin.unwrap_or(spec.name)];
    let mut chain = vec![spec.root];
    for cmd in route.iter().skip(1) {
        // Matched among *this* command's children, which is unambiguous even when the child is
        // shared: a parent's own list is its own.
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

pub fn render_at(spec: &Spec<'_>, route: &[&Command<'_>], long: bool) -> Option<String> {
    let (names, chain) = route_context(spec, route)?;
    Some(if long {
        long_help(spec, &names, &chain)
    } else {
        short_help(spec, &names, &chain)
    })
}

/// Render a route-specific help page with an explicit colour policy.
pub fn render_at_styled(
    spec: &Spec<'_>,
    route: &[&Command<'_>],
    long: bool,
    style: Style,
) -> Option<String> {
    let (path, chain) = route_context(spec, route)?;
    Some(assembled_help(
        spec, &path, &chain, long, style, false, true,
    ))
}

/// Render help through a spec-declared executable view.
///
/// The parser still walks the canonical static tables. This changes only the cold presentation:
/// the promoted command becomes the displayed root and only the root globals declared by the
/// view remain inherited.
pub fn render_view_at_styled(
    spec: &Spec<'_>,
    route: &[&Command<'_>],
    view: &ViewMeta<'_>,
    long: bool,
    style: Style,
) -> Option<String> {
    let (canonical_path, canonical_chain) = route_context(spec, route)?;
    let depth = view.root.split_ascii_whitespace().count();
    let promoted = *canonical_chain.get(depth)?;

    let (carried, root_groups) = view_root_fields(spec, promoted, view);
    let carried_flag_table = carried.flag_table();
    let carried_meta_table = carried.meta_table(&carried_flag_table);
    let mut root_meta_tables: Vec<&FlagMetaTable<'_>> =
        Vec::with_capacity(1 + promoted.flag_meta_tables.len());
    if !carried.is_empty() {
        root_meta_tables.push(&carried_meta_table);
    }
    root_meta_tables.extend_from_slice(promoted.flag_meta_tables);
    let version_bits = spec.root.cmd.bits & (crate::CMD_VERSION | crate::CMD_DISABLE_VERSION_FLAG);
    let root_command = Command {
        // Version actions belong to the executable, not to the promoted command. The parser
        // retains that host policy before projection, so help must synthesize the same flag.
        bits: (promoted.cmd.bits & !(crate::CMD_VERSION | crate::CMD_DISABLE_VERSION_FLAG))
            | version_bits,
        ..*promoted.cmd
    };
    let root = CommandMeta {
        cmd: &root_command,
        flag_meta_tables: &root_meta_tables,
        groups: &root_groups,
        ..*promoted
    };
    let mut chain = Vec::with_capacity(canonical_chain.len());
    chain.push(&root);
    chain.extend_from_slice(canonical_chain.get(depth + 1..).unwrap_or_default());

    let mut path = Vec::with_capacity(canonical_path.len().saturating_sub(depth));
    path.push(view.bin);
    path.extend_from_slice(canonical_path.get(depth + 1..).unwrap_or_default());
    let viewed = Spec {
        name: view.name,
        bin: Some(view.bin),
        about: promoted.about,
        long_about: promoted.long_about,
        usage: None,
        default_subcommand: None,
        default_subcommand_help: false,
        multicall: false,
        root: &root,
        ..*spec
    };
    Some(assembled_help(
        &viewed, &path, &chain, long, style, true, true,
    ))
}

/// Recursive long help for a command reached by a known route.
///
/// # Panics
/// Panics without the `help-advanced` feature.
pub fn render_all_at(spec: &Spec<'_>, route: &[&Command<'_>]) -> Option<String> {
    render_all_at_styled(spec, route, Style::PLAIN)
}

/// Route-specific recursive long help with an explicit colour policy.
///
/// # Panics
/// Panics without the `help-advanced` feature.
pub fn render_all_at_styled(
    spec: &Spec<'_>,
    route: &[&Command<'_>],
    style: Style,
) -> Option<String> {
    let (path, chain) = route_context(spec, route)?;
    Some(recursive_help(spec, path, chain, style, false))
}

/// Recursive long help through a spec-declared executable view.
///
/// # Panics
/// Panics without the `help-advanced` feature.
pub fn render_all_view_at_styled(
    spec: &Spec<'_>,
    route: &[&Command<'_>],
    view: &ViewMeta<'_>,
    style: Style,
) -> Option<String> {
    let (canonical_path, canonical_chain) = route_context(spec, route)?;
    let depth = view.root.split_ascii_whitespace().count();
    let promoted = *canonical_chain.get(depth)?;
    let (carried, root_groups) = view_root_fields(spec, promoted, view);
    let carried_flag_table = carried.flag_table();
    let carried_meta_table = carried.meta_table(&carried_flag_table);
    let mut root_meta_tables: Vec<&FlagMetaTable<'_>> =
        Vec::with_capacity(1 + promoted.flag_meta_tables.len());
    if !carried.is_empty() {
        root_meta_tables.push(&carried_meta_table);
    }
    root_meta_tables.extend_from_slice(promoted.flag_meta_tables);
    let version_bits = spec.root.cmd.bits & (crate::CMD_VERSION | crate::CMD_DISABLE_VERSION_FLAG);
    let root_command = Command {
        bits: (promoted.cmd.bits & !(crate::CMD_VERSION | crate::CMD_DISABLE_VERSION_FLAG))
            | version_bits,
        ..*promoted.cmd
    };
    let root = CommandMeta {
        cmd: &root_command,
        flag_meta_tables: &root_meta_tables,
        groups: &root_groups,
        ..*promoted
    };
    let mut chain = Vec::with_capacity(canonical_chain.len().saturating_sub(depth));
    chain.push(&root);
    chain.extend_from_slice(canonical_chain.get(depth + 1..).unwrap_or_default());
    let mut path = Vec::with_capacity(canonical_path.len().saturating_sub(depth));
    path.push(view.bin);
    path.extend_from_slice(canonical_path.get(depth + 1..).unwrap_or_default());
    let viewed = Spec {
        name: view.name,
        bin: Some(view.bin),
        about: promoted.about,
        long_about: promoted.long_about,
        usage: None,
        default_subcommand: None,
        default_subcommand_help: false,
        multicall: false,
        root: &root,
        ..*spec
    };
    Some(recursive_help(&viewed, path, chain, style, true))
}

/// Which page a help request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// `-h`: the short page for one command.
    Short,
    /// `--help`: the long page for one command.
    Long,
    /// [`ArgAction::HelpAll`](crate::ArgAction::HelpAll): the long page for the command and
    /// every visible descendant.
    All,
}

/// The page a help request becomes, by the route the words took.
///
/// The parser reports the command a request arrived at, but a page is about the route that
/// reached it: one `Subcommands` type mounted under two parents is one address, and a page
/// found by searching for that address carries the first mount's path and globals. Falls back
/// to rendering by address where the route cannot be rebuilt, which only a command from
/// another CLI's tables can reach.
///
/// One function rather than a shape each caller reassembles. `parse()` renders a request this
/// way, and so does anything that wants to know what a command line would have printed
/// without running the program — a test harness, most of all, since a page it renders
/// differently from the process is a page that proves nothing.
pub fn page(
    spec: &Spec<'_>,
    root: &Command<'_>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
    page: Page,
    style: Style,
) -> Option<String> {
    page_with_features::<{ crate::PARSER_FEATURES_ALL }>(spec, root, argv, cmd, page, style)
}

#[doc(hidden)]
pub fn page_with_features<const FEATURES: u32>(
    spec: &Spec<'_>,
    root: &Command<'_>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
    page: Page,
    style: Style,
) -> Option<String> {
    // The same page either way; only how the command is located differs.
    let (path, chain) = match route_to_with_features::<FEATURES>(root, argv, cmd) {
        Some(route) => route_context(spec, &route)?,
        None => find(spec, cmd)?,
    };
    Some(match page {
        Page::Short | Page::Long => assembled_help(
            spec,
            &path,
            &chain,
            matches!(page, Page::Long),
            style,
            false,
            true,
        ),
        Page::All => recursive_help(spec, path, chain, style, false),
    })
}

/// The page a help request becomes when a declared executable view is what the user invoked.
///
/// `argv` includes argv0 here, as [`route_to_view`] requires: the view's own name is what
/// selected it. The fallback is the canonical page, which is better than nothing where the
/// route cannot be rebuilt.
pub fn page_view(
    spec: &Spec<'_>,
    root: &Command<'_>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
    view: &ViewMeta<'_>,
    page: Page,
    style: Style,
) -> Option<String> {
    page_view_with_features::<{ crate::PARSER_FEATURES_ALL }>(
        spec, root, argv, cmd, view, page, style,
    )
}

fn find_cmd_under<'t>(
    here: &'t Command<'t>,
    target: &Command<'_>,
    route: &mut Vec<&'t Command<'t>>,
) -> bool {
    if core::ptr::eq(here, target) {
        return true;
    }
    for &sub in here.subcommands {
        route.push(sub);
        if find_cmd_under(sub, target, route) {
            return true;
        }
        route.pop();
    }
    false
}

/// Fallback route for a command inside `view`'s promoted subtree when `argv` could not be
/// re-routed through the parser (for example when an omitted root global stopped the walk).
fn fallback_view_route<'t>(
    root: &'t Command<'t>,
    cmd: &Command<'_>,
    view: &ViewMeta<'_>,
) -> Option<Vec<&'t Command<'t>>> {
    let mut route = vec![root];
    let mut here = root;
    for segment in view.root.split_ascii_whitespace() {
        here = crate::find_named(here, segment.as_bytes())?;
        route.push(here);
    }
    find_cmd_under(here, cmd, &mut route).then_some(route)
}

#[doc(hidden)]
pub fn page_view_with_features<const FEATURES: u32>(
    spec: &Spec<'_>,
    root: &Command<'_>,
    argv: &[&std::ffi::OsStr],
    cmd: &Command<'_>,
    view: &ViewMeta<'_>,
    page: Page,
    style: Style,
) -> Option<String> {
    let route = route_to_view_with_features::<FEATURES>(root, argv, cmd, view)
        .or_else(|| fallback_view_route(root, cmd, view));
    match route {
        Some(route) => match page {
            Page::Short => render_view_at_styled(spec, &route, view, false, style),
            Page::Long => render_view_at_styled(spec, &route, view, true, style),
            Page::All => render_all_view_at_styled(spec, &route, view, style),
        },
        None => match page {
            Page::Short => render_styled(spec, cmd, false, style),
            Page::Long => render_styled(spec, cmd, true, style),
            Page::All => render_all_styled(spec, cmd, style),
        },
    }
}

/// Owned compact tables for the root globals carried into an executable view.
pub(crate) struct CarriedViewFlags<'a> {
    flag_strings: String,
    flag_bytes: Vec<u8>,
    flags: Vec<crate::Flag>,
    meta_strings: String,
    metas: Vec<FlagMeta<'a>>,
}

impl<'a> CarriedViewFlags<'a> {
    pub(crate) fn is_empty(&self) -> bool {
        self.metas.is_empty()
    }

    pub(crate) fn flag_table(&self) -> crate::FlagTable<'_> {
        crate::FlagTable {
            strings: &self.flag_strings,
            bytes: &self.flag_bytes,
            flags: &self.flags,
        }
    }

    pub(crate) fn meta_table<'b>(&'b self, flags: &'b crate::FlagTable<'b>) -> FlagMetaTable<'b> {
        FlagMetaTable {
            flags,
            strings: &self.meta_strings,
            metas: &self.metas,
        }
    }
}

pub(crate) fn view_root_fields<'a>(
    spec: &'a Spec<'a>,
    promoted: &CommandMeta<'a>,
    view: &ViewMeta<'a>,
) -> (CarriedViewFlags<'a>, Vec<crate::spec::GroupMeta<'a>>) {
    let selected = |flag: &FlagMetaRef<'a>| {
        let f = flag.flag();
        let carried = crate::is_version_flag(f)
            || (f.global()
                && (view.all_globals
                    || view.globals.iter().any(|selector| {
                        selector
                            .strip_prefix("--")
                            .is_some_and(|long| f.longs().contains(long))
                            || selector
                                .strip_prefix('-')
                                .filter(|short| short.len() == 1)
                                .and_then(|short| short.as_bytes().first().copied())
                                .is_some_and(|short| crate::has_byte(f.shorts(), short))
                    })));
        carried
            && !promoted
                .flags()
                .any(|local| crate::spec::flag_forms_overlap(f, local.flag()))
    };
    let carried_refs: Vec<FlagMetaRef<'a>> = spec.root.flags().filter(selected).collect();
    let mut flag_str = StrTableBuilder::new();
    let mut flag_bytes = crate::strtab::ByteTableBuilder::new();
    let mut meta_str = StrTableBuilder::new();
    let mut flags = Vec::with_capacity(carried_refs.len());
    let mut metas = Vec::with_capacity(carried_refs.len());
    for m in &carried_refs {
        let f = m.flag();
        let raw_f = f.raw();
        let longs: Vec<&str> = f.longs().collect();
        let name_span = if f.name().is_empty() || longs.first().copied() == Some(f.name()) {
            crate::strtab::StrSpan::NONE
        } else {
            flag_str.push(f.name())
        };
        flags.push(crate::Flag {
            key: raw_f.key,
            binding_key: raw_f.binding_key,
            name: name_span,
            longs: flag_str.push_list(&longs),
            shorts: flag_bytes.push(f.shorts()),
            negate: flag_str.push_opt(f.negate()),
            value_terminator: flag_bytes.push_opt(f.value_terminator()),
            default_missing: flag_bytes.push_opt(f.default_missing()),
            var_max: raw_f.var_max,
            bits: raw_f.bits,
            delimiter: raw_f.delimiter,
            action: raw_f.action,
        });
        let raw_m = m.raw();
        let defaults: Vec<&str> = m.default().collect();
        metas.push(FlagMeta {
            help: meta_str.push_opt(m.help()),
            long_help: meta_str.push_opt(m.long_help()),
            value_name: meta_str.push_opt(m.value_name()),
            env: meta_str.push_opt(m.env()),
            default: meta_str.push_list(&defaults),
            help_heading: meta_str.push_opt(m.help_heading()),
            bits: raw_m.bits,
            extra: raw_m.extra,
        });
    }
    let matches = |flag: FlagMetaRef<'_>, selector: &str| {
        let f = flag.flag();
        selector
            .strip_prefix("--")
            .is_some_and(|long| f.longs().contains(long))
            || selector
                .strip_prefix('-')
                .filter(|short| short.len() == 1)
                .and_then(|short| short.as_bytes().first().copied())
                .is_some_and(|short| crate::has_byte(f.shorts(), short))
    };
    let mut groups = Vec::new();
    for group in spec.root.groups {
        let members: Vec<usize> = group
            .members
            .iter()
            .filter_map(|selector| {
                carried_refs
                    .iter()
                    .position(|&flag| matches(flag, selector))
            })
            .collect();
        match members.as_slice() {
            [only] if group.required => metas[*only].bits |= FM_REQUIRED,
            [_, _, ..] => {
                // Help and diagnostics only need the relationship and its requiredness; the
                // parser continues to enforce the canonical group. Retaining the original
                // selector slice avoids allocating self-referential metadata on this cold path.
                groups.push(*group);
            }
            _ => {}
        }
    }
    groups.extend_from_slice(promoted.groups);
    (
        CarriedViewFlags {
            flag_strings: flag_str.finish(),
            flag_bytes: flag_bytes.finish(),
            flags,
            meta_strings: meta_str.finish(),
            metas,
        },
        groups,
    )
}

fn recursive_help<'a>(
    spec: &'a Spec<'a>,
    path: Vec<&'a str>,
    chain: Vec<&'a CommandMeta<'a>>,
    style: Style,
    inherit_version_actions: bool,
) -> String {
    __usage_advanced_help(true);
    fn append<'a>(
        out: &mut String,
        spec: &'a Spec<'a>,
        path: &mut Vec<&'a str>,
        chain: &mut Vec<&'a CommandMeta<'a>>,
        style: Style,
        inherit_version_actions: bool,
    ) {
        if !out.is_empty() {
            out.put_char('\n');
        }
        out.put_str(&assembled_help(
            spec,
            path,
            chain,
            true,
            style,
            inherit_version_actions,
            false,
        ));

        let current = *chain.last().expect("a recursive page has a command");
        let mut children: Vec<_> = current
            .subcommands
            .iter()
            .filter(|cmd| !cmd.hide())
            .collect();
        order_commands(&mut children);
        for child in children {
            path.push(child.cmd.name);
            chain.push(child);
            append(out, spec, path, chain, style, inherit_version_actions);
            chain.pop();
            path.pop();
        }
    }

    let mut out = String::new();
    let mut path = path;
    let mut chain = chain;
    append(
        &mut out,
        spec,
        &mut path,
        &mut chain,
        style,
        inherit_version_actions,
    );
    out
}

#[cfg(test)]
mod style_tests {
    use super::{
        AnnotationLayout, Palette, Row, Shown, Style, commands_section, default_visible_child,
        display_usage_masked, flag_usage, flat_commands, inline_environment_notes,
        long_annotations, long_help, paint_synopsis, painted_prose, render, render_styled,
        render_view_at_styled, styled_flag_usage, styled_inline, usage_line, wrap, write_heading,
    };
    use crate::spec::{
        ArgExtra, ArgMetaDef, ArgMetaIter, ArgMetaTable, ClauseMeta, CommandExtra, CommandMeta,
        Example, FlagExtra, FlagMetaDef, FlagMetaIter, FlagMetaRef, FlagMetaTable, Spec, ViewMeta,
    };
    use crate::{ArgAction, ArgDef, ArgTable, CMD_VERSION, Clause, Command, FlagDef, FlagTable};

    #[test]
    fn filtered_help_rows_keep_declaration_order_as_the_tie_breaker() {
        static ARGS: ArgTable<'static> = crate::arg_table![
            ArgDef::REQUIRED,
            ArgDef::REQUIRED,
            ArgDef::REQUIRED,
            ArgDef::REQUIRED,
            ArgDef::REQUIRED,
        ];
        static ORDER_0: ArgExtra<'static> = ArgExtra {
            display_order: Some(0),
            ..ArgExtra::EMPTY
        };
        static ORDER_1: ArgExtra<'static> = ArgExtra {
            display_order: Some(1),
            ..ArgExtra::EMPTY
        };
        static ARG_METAS: ArgMetaTable<'static> = crate::arg_meta_table!(
            &ARGS,
            [
                ArgMetaDef::EMPTY,
                ArgMetaDef {
                    extra: Some(&ORDER_1),
                    ..ArgMetaDef::EMPTY
                },
                ArgMetaDef::EMPTY,
                ArgMetaDef {
                    extra: Some(&ORDER_0),
                    ..ArgMetaDef::EMPTY
                },
                ArgMetaDef {
                    extra: Some(&ORDER_1),
                    ..ArgMetaDef::EMPTY
                },
            ]
        );
        let arg_tables = [&ARG_METAS];
        let declared_args: Vec<_> = ArgMetaIter::new(&arg_tables).collect();
        let mut arg_rows = vec![
            declared_args[4],
            declared_args[2],
            declared_args[3],
            declared_args[1],
        ];
        super::order_args(&mut arg_rows, ArgMetaIter::new(&arg_tables));
        for (row, expected) in arg_rows.iter().zip([3, 1, 4, 2]) {
            assert!(core::ptr::eq(
                row.as_ptr(),
                declared_args[expected].as_ptr()
            ));
        }

        static FLAGS: FlagTable<'static> = crate::flag_table![
            FlagDef::BOOL,
            FlagDef::BOOL,
            FlagDef::BOOL,
            FlagDef::BOOL,
            FlagDef::BOOL,
        ];
        static FLAG_ORDER_0: FlagExtra<'static> = FlagExtra {
            display_order: Some(0),
            ..FlagExtra::EMPTY
        };
        static FLAG_ORDER_1: FlagExtra<'static> = FlagExtra {
            display_order: Some(1),
            ..FlagExtra::EMPTY
        };
        static FLAG_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FLAGS,
            [
                FlagMetaDef::EMPTY,
                FlagMetaDef {
                    extra: Some(&FLAG_ORDER_1),
                    ..FlagMetaDef::EMPTY
                },
                FlagMetaDef::EMPTY,
                FlagMetaDef {
                    extra: Some(&FLAG_ORDER_0),
                    ..FlagMetaDef::EMPTY
                },
                FlagMetaDef {
                    extra: Some(&FLAG_ORDER_1),
                    ..FlagMetaDef::EMPTY
                },
            ]
        );
        let flag_tables = [&FLAG_METAS];
        let declared_flags: Vec<_> = FlagMetaIter::new(&flag_tables).collect();
        let mut flag_rows = vec![
            declared_flags[4],
            declared_flags[2],
            declared_flags[3],
            declared_flags[1],
        ];
        super::order_flags(&mut flag_rows, FlagMetaIter::new(&flag_tables));
        for (row, expected) in flag_rows.iter().zip([3, 1, 4, 2]) {
            assert!(core::ptr::eq(
                row.as_ptr(),
                declared_flags[expected].as_ptr()
            ));
        }
    }

    #[test]
    fn compiled_clause_arguments_appear_in_usage_and_help() {
        static POSTINSTALL: FlagTable<'static> = crate::flag_table![FlagDef {
            key: 4,
            name: "postinstall",
            longs: &["postinstall"],
            ..FlagDef::VALUE
        }];
        static CLAUSE_ARGS: ArgTable<'static> = crate::arg_table![
            ArgDef {
                name: "TASK",
                ..ArgDef::REQUIRED
            },
            ArgDef {
                name: "ARGS",
                required: false,
                var: true,
                ..ArgDef::REQUIRED
            },
        ];
        static POSTINSTALL_META: FlagMetaTable<'static> = crate::flag_meta_table!(
            &POSTINSTALL,
            [FlagMetaDef {
                required: true,
                help: Some("Command to run after install"),
                ..FlagMetaDef::EMPTY
            }]
        );
        static ARGS_EXTRA: ArgExtra<'static> = ArgExtra {
            var_min: Some(0),
            ..ArgExtra::EMPTY
        };
        static CLAUSE_ARG_METAS: ArgMetaTable<'static> = crate::arg_meta_table!(
            &CLAUSE_ARGS,
            [
                ArgMetaDef {
                    required: true,
                    help: Some("Task to run"),
                    ..ArgMetaDef::EMPTY
                },
                ArgMetaDef {
                    required: false,
                    help: Some("Arguments for the task"),
                    extra: Some(&ARGS_EXTRA),
                    ..ArgMetaDef::EMPTY
                },
            ]
        );
        let command = Command {
            name: "run",
            flag_tables: &[&POSTINSTALL],
            clause: Some(&Clause {
                key: 0,
                name: "tasks",
                separator: Some(b":::"),
                flag_tables: &[&POSTINSTALL],
                arg_tables: &[&CLAUSE_ARGS],
            }),
            ..Command::EMPTY
        };
        let meta = CommandMeta {
            cmd: &command,
            flag_meta_tables: &[&POSTINSTALL_META],
            extra: Some(&CommandExtra {
                clause: Some(&ClauseMeta {
                    name: "tasks",
                    separator: Some(":::"),
                    flag_meta_tables: &[&POSTINSTALL_META],
                    help: None,
                    long_help: None,
                    canonical_selector: |_| None,
                    arg_meta_tables: &[&CLAUSE_ARG_METAS],
                }),
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            root: &meta,
            ..Spec::EMPTY
        };

        assert_eq!(
            usage_line(&["ex"], &meta),
            "ex [<TASK> [ARGS]… [::: <TASK> [ARGS]…]…]"
        );
        let help = super::short_help(&spec, &["ex"], &[&meta]);
        assert!(help.contains("Arguments:"), "{help}");
        assert!(help.contains("<TASK>"), "{help}");
        assert!(help.contains("[ARGS]…"), "{help}");
    }

    #[test]
    fn nested_lists_keep_their_hanging_indent() {
        assert_eq!(
            wrap("  - a nested item with enough words to wrap", 24),
            ["  - a nested item with", "    enough words to wrap"]
        );
        assert_eq!(
            wrap("  1. a numbered item with enough words to wrap", 24),
            [
                "  1. a numbered item",
                "     with enough words",
                "     to wrap"
            ]
        );
    }

    #[test]
    fn root_help_stays_on_the_root_page() {
        let leaf_cmd = Command {
            name: "now",
            ..Command::EMPTY
        };
        let leaf_meta = CommandMeta {
            cmd: &leaf_cmd,
            about: Some("run it now"),
            ..CommandMeta::EMPTY
        };
        let sub_commands = [&leaf_cmd];
        let sub_cmd = Command {
            name: "run",
            subcommands: &sub_commands,
            ..Command::EMPTY
        };
        let sub_subcommands = [&leaf_meta];
        let sub_examples = [Example {
            code: "ex run",
            header: None,
            help: None,
        }];
        let sub_meta = CommandMeta {
            cmd: &sub_cmd,
            about: Some("run it"),
            subcommands: &sub_subcommands,
            extra: Some(&CommandExtra {
                after_help: Some("run after"),
                after_long_help: Some("run after long"),
                examples: &sub_examples,
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let root_commands = [&sub_cmd];
        let root_cmd = Command {
            name: "ex",
            subcommands: &root_commands,
            ..Command::EMPTY
        };
        let root_subcommands = [&sub_meta];
        let examples = [Example {
            code: "ex build",
            header: None,
            help: None,
        }];
        let root_meta = CommandMeta {
            cmd: &root_cmd,
            subcommands: &root_subcommands,
            extra: Some(&CommandExtra {
                before_help: Some("root before"),
                before_long_help: Some("root before long"),
                after_help: Some("root after"),
                after_long_help: Some("root after long"),
                examples: &examples,
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            author: Some("Root Author"),
            license: Some("MIT"),
            root: &root_meta,
            ..Spec::EMPTY
        };

        for page in [
            super::short_help(
                &spec,
                &["ex", "run", "now"],
                &[&root_meta, &sub_meta, &leaf_meta],
            ),
            super::long_help(
                &spec,
                &["ex", "run", "now"],
                &[&root_meta, &sub_meta, &leaf_meta],
            ),
        ] {
            for root_only in [
                "root before",
                "root after",
                "$ ex build",
                "run after",
                "$ ex run",
                "Root Author",
                "License: MIT",
            ] {
                assert!(
                    !page.contains(root_only),
                    "inherited ancestor metadata {root_only:?}:\n{page}"
                );
            }
        }

        let sub_short = super::short_help(&spec, &["ex", "run"], &[&root_meta, &sub_meta]);
        let sub_long = super::long_help(&spec, &["ex", "run"], &[&root_meta, &sub_meta]);
        assert!(sub_short.contains("run after"), "{sub_short}");
        assert!(sub_short.contains("$ ex run"), "{sub_short}");
        assert!(sub_long.contains("run after long"), "{sub_long}");
        assert!(sub_long.contains("$ ex run"), "{sub_long}");

        let short = super::short_help(&spec, &["ex"], &[&root_meta]);
        let long = super::long_help(&spec, &["ex"], &[&root_meta]);
        assert!(short.contains("root before"), "{short}");
        assert!(short.contains("root after"), "{short}");
        assert!(short.contains("$ ex build"), "{short}");
        assert!(long.contains("root before long"), "{long}");
        assert!(long.contains("root after long"), "{long}");
        assert!(long.contains("$ ex build"), "{long}");
        assert!(long.contains("Author: Root Author"), "{long}");
        assert!(long.contains("License: MIT"), "{long}");
    }

    #[test]
    fn optional_equals_values_put_the_equals_inside_the_brackets() {
        static FLAGS: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "color",
            longs: &["color"],
            require_equals: true,
            ..FlagDef::VALUE
        }];
        static METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FLAGS,
            [FlagMetaDef {
                value_name: Some("WHEN"),
                value_optional: true,
                ..FlagMetaDef::EMPTY
            }]
        );

        assert_eq!(flag_usage(FlagMetaRef::new(&METAS, 0)), "--color[=WHEN]");
    }

    #[test]
    fn a_negation_left_after_positive_spellings_are_masked_keeps_its_flag_name() {
        static FLAGS: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "color",
            shorts: b"c",
            longs: &["color"],
            negate: Some("no-color"),
            ..FlagDef::BOOL
        }];
        static METAS: FlagMetaTable<'static> =
            crate::flag_meta_table!(&FLAGS, [FlagMetaDef::EMPTY]);
        let shown = Shown {
            long: None,
            short: None,
            negate: true,
        };

        assert_eq!(
            display_usage_masked(FlagMetaRef::new(&METAS, 0), &shown),
            "color: --no-color"
        );
    }

    #[test]
    fn a_flag_spelled_only_as_its_negation_writes_that_spelling_and_nothing_before_it() {
        // clap's `SetFalse`, tak's `--no-credit`: the flag is *named* after its negation, so
        // the `name:` prefix would repeat the spelling and there is no positive form to join
        // it to. Both halves wrote nothing, and the join put a space at the front of the
        // column: `" --no-credit"`.
        static FLAGS: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "no-credit",
            negate: Some("no-credit"),
            ..FlagDef::BOOL
        }];
        static METAS: FlagMetaTable<'static> =
            crate::flag_meta_table!(&FLAGS, [FlagMetaDef::EMPTY]);
        let shown = Shown {
            long: None,
            short: None,
            negate: true,
        };

        assert_eq!(
            display_usage_masked(FlagMetaRef::new(&METAS, 0), &shown),
            "--no-credit"
        );
    }

    #[test]
    fn flattened_next_line_deprecation_follows_help_without_a_blank_row() {
        static FLAGS: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "old",
            longs: &["old"],
            ..FlagDef::BOOL
        }];
        static OLD_EXTRA: FlagExtra<'static> = FlagExtra {
            deprecated: Some("use --new"),
            ..FlagExtra::EMPTY
        };
        static FLAG_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FLAGS,
            [FlagMetaDef {
                help: Some("Use the old mode"),
                extra: Some(&OLD_EXTRA),
                ..FlagMetaDef::EMPTY
            }]
        );
        let sub_cmd = Command {
            name: "run",
            ..Command::EMPTY
        };
        let sub_meta = CommandMeta {
            cmd: &sub_cmd,
            flag_meta_tables: &[&FLAG_METAS],
            ..CommandMeta::EMPTY
        };
        let subcommands = [&sub_meta];
        let root_meta = CommandMeta {
            subcommands: &subcommands,
            extra: Some(&CommandExtra {
                next_line_help: true,
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let mut page = String::new();

        flat_commands(&mut page, &["tool"], &root_meta, 80, false, Style::PLAIN);

        assert!(
            page.contains("    Use the old mode\n    [deprecated: use --new]"),
            "{page}"
        );
        assert!(!page.contains("Use the old mode\n\n    [deprecated"));
    }

    #[test]
    fn flattened_next_line_flags_without_help_still_end_their_usage_rows() {
        static FLAGS: FlagTable<'static> = crate::flag_table![
            FlagDef {
                name: "old",
                longs: &["old"],
                ..FlagDef::BOOL
            },
            FlagDef {
                name: "new",
                longs: &["new"],
                ..FlagDef::BOOL
            },
        ];
        static OLD_EXTRA: FlagExtra<'static> = FlagExtra {
            deprecated: Some("use --new"),
            ..FlagExtra::EMPTY
        };
        static FLAG_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FLAGS,
            [
                FlagMetaDef {
                    extra: Some(&OLD_EXTRA),
                    ..FlagMetaDef::EMPTY
                },
                FlagMetaDef::EMPTY,
            ]
        );
        let sub_cmd = Command {
            name: "run",
            ..Command::EMPTY
        };
        let sub_meta = CommandMeta {
            cmd: &sub_cmd,
            flag_meta_tables: &[&FLAG_METAS],
            ..CommandMeta::EMPTY
        };
        let subcommands = [&sub_meta];
        let root_meta = CommandMeta {
            subcommands: &subcommands,
            extra: Some(&CommandExtra {
                next_line_help: true,
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let mut page = String::new();

        flat_commands(&mut page, &["tool"], &root_meta, 80, false, Style::PLAIN);

        assert!(page.contains("--old\n"), "{page}");
        assert!(page.contains("[deprecated: use --new]\n"), "{page}");
        assert!(page.contains("--new\n"), "{page}");
        assert!(!page.contains("--old    [deprecated"), "{page}");
    }

    #[test]
    fn hidden_environment_names_include_fallbacks_and_deprecated_aliases() {
        static FLAGS: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "token",
            ..FlagDef::BOOL
        }];
        static TOKEN_EXTRA: FlagExtra<'static> = FlagExtra {
            env_fallback: &["OLD_TOKEN"],
            deprecated_env: &["LEGACY_TOKEN"],
            ..FlagExtra::EMPTY
        };
        static FLAG_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FLAGS,
            [FlagMetaDef {
                hide_env: true,
                extra: Some(&TOKEN_EXTRA),
                ..FlagMetaDef::EMPTY
            }]
        );
        let row = Row::flag(FlagMetaRef::new(&FLAG_METAS, 0), "--token");
        let mut page = String::new();

        long_annotations(
            &mut page,
            &row,
            AnnotationLayout {
                indent: 4,
                width: 80,
            },
        );

        assert!(page.is_empty());
        assert!(inline_environment_notes(row.env_fallback, row.deprecated_env).is_none());

        let visible = inline_environment_notes(&["OLD_TOKEN"], &["LEGACY_TOKEN"])
            .expect("visible environment notes");
        assert!(visible.contains("[env fallback: OLD_TOKEN]"));
        assert!(visible.contains("[deprecated env: LEGACY_TOKEN]"));
    }

    #[test]
    fn short_command_rows_trim_trailing_help_whitespace() {
        let sub_cmd = Command {
            name: "run",
            ..Command::EMPTY
        };
        let sub_meta = CommandMeta {
            cmd: &sub_cmd,
            about: Some("run it\n"),
            ..CommandMeta::EMPTY
        };
        let subcommands = [&sub_meta];
        let root_meta = CommandMeta {
            subcommands: &subcommands,
            ..CommandMeta::EMPTY
        };
        let mut page = String::new();

        commands_section(&mut page, &[], &root_meta, 80, false, None, Style::PLAIN);

        assert!(page.contains("  run   run it\n  help"));
        assert!(!page.contains("  run   run it\n\n  help"));
    }

    #[test]
    fn long_help_preserves_configured_spacing_before_package_metadata() {
        let command = Command {
            name: "ex",
            ..Command::EMPTY
        };
        let root = CommandMeta {
            cmd: &command,
            extra: Some(&CommandExtra {
                after_help: Some("More help.\n"),
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            author: Some("Example Author"),
            root: &root,
            ..Spec::EMPTY
        };

        let page = long_help(&spec, &["ex"], &[&root]);

        assert!(
            page.contains("More help.\n\n\nAuthor: Example Author\n"),
            "{page}"
        );
    }

    #[test]
    fn view_help_keeps_declared_and_synthesized_host_version_actions() {
        static BUILD_INFO: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "build-info",
            longs: &["build-info"],
            action: ArgAction::Version,
            ..FlagDef::BOOL
        }];
        static BUILD_INFO_META: FlagMetaTable<'static> = crate::flag_meta_table!(
            &BUILD_INFO,
            [FlagMetaDef {
                help: Some("Print build information"),
                ..FlagMetaDef::EMPTY
            }]
        );
        let nested_command = Command {
            name: "status",
            ..Command::EMPTY
        };
        let child_command = Command {
            name: "serve",
            subcommands: &[&nested_command],
            ..Command::EMPTY
        };
        let root_command = Command {
            name: "host",
            flag_tables: &[&BUILD_INFO],
            subcommands: &[&child_command],
            bits: CMD_VERSION,
            ..Command::EMPTY
        };
        let nested_meta = CommandMeta {
            cmd: &nested_command,
            ..CommandMeta::EMPTY
        };
        let child_meta = CommandMeta {
            cmd: &child_command,
            subcommands: &[&nested_meta],
            ..CommandMeta::EMPTY
        };
        let root_meta = CommandMeta {
            cmd: &root_command,
            flag_meta_tables: &[&BUILD_INFO_META],
            subcommands: &[&child_meta],
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "host",
            bin: Some("host"),
            root: &root_meta,
            ..Spec::EMPTY
        };
        let view = ViewMeta {
            id: "server",
            name: "server",
            bin: "server",
            root: "serve",
            all_globals: false,
            globals: &[],
        };

        let page = render_view_at_styled(
            &spec,
            &[&root_command, &child_command, &nested_command],
            &view,
            false,
            Style::PLAIN,
        )
        .expect("view route");

        assert!(page.contains("--build-info"), "{page}");
        assert!(page.contains("-V, --version"), "{page}");
    }

    #[test]
    fn coloured_help_styles_only_the_structure_it_wrote() {
        let prose = "A summary ending in:\nUsage: prose is not a synopsis\nOptions:\n  -f, --force  Only mentioned\n  build  Also only mentioned\n";
        let page = |style: Style| {
            let mut page = prose.to_string();
            let mut usage = "Usage: ex [OPTIONS]\n       ex --all\n".to_string();
            paint_synopsis(&mut usage, style);
            page.push_str(&usage);
            write_heading(&mut page, "Options", style);
            page.push_str("    [possible values: --auto]\n    (default: -1)\n");
            painted_prose(page, style)
        };
        let plain = page(Style::PLAIN);
        assert_eq!(
            plain,
            format!(
                "{prose}Usage: ex [OPTIONS]\n       ex --all\n\nOptions:\n    [possible values: --auto]\n    (default: -1)\n"
            )
        );

        let coloured = page(Style::COLOURED);
        assert!(coloured.starts_with(prose), "{coloured:?}");
        assert!(coloured.contains("\u{1b}[1;33mUsage:\u{1b}[0m ex [\u{1b}[1;35mOPTIONS\u{1b}[0m]"));
        assert!(coloured.contains("\n       ex \u{1b}[1;32m--all\u{1b}[0m\n"));
        assert!(coloured.contains("\n\u{1b}[1;33mOptions:\u{1b}[0m\n"));
        assert!(coloured.contains("[possible values: --auto]"));
        assert!(!coloured.contains('\u{1}'), "{coloured:?}");
        assert_eq!(strip_ansi(&coloured), plain);
    }

    #[test]
    fn rendered_command_rows_receive_command_style() {
        let build_command = Command {
            name: "build",
            ..Command::EMPTY
        };
        let root_command = Command {
            name: "ex",
            subcommands: &[&build_command],
            ..Command::EMPTY
        };
        let build_meta = CommandMeta {
            cmd: &build_command,
            about: Some("Build it"),
            ..CommandMeta::EMPTY
        };
        let root_meta = CommandMeta {
            cmd: &root_command,
            subcommands: &[&build_meta],
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            root: &root_meta,
            ..Spec::EMPTY
        };

        let plain = render_styled(&spec, &root_command, false, Style::PLAIN).expect("root help");
        let coloured =
            render_styled(&spec, &root_command, false, Style::COLOURED).expect("root help");
        assert!(
            coloured.contains("\u{1b}[1;32mbuild\u{1b}[0m  Build it"),
            "{coloured:?}"
        );
        assert!(
            coloured.contains(
                "\u{1b}[1;32mhelp\u{1b}[0m   Print this message or the help of the given subcommand(s)"
            ),
            "{coloured:?}"
        );
        assert_eq!(strip_ansi(&coloured), plain);
    }

    #[test]
    fn a_help_template_can_style_its_own_text_without_styling_plain_output() {
        static FORCE: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "force",
            longs: &["force"],
            ..FlagDef::BOOL
        }];
        static FORCE_META: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FORCE,
            [FlagMetaDef {
                help: Some("Do it anyway"),
                ..FlagMetaDef::EMPTY
            }]
        );
        let command = Command {
            name: "ex",
            flag_tables: &[&FORCE],
            ..Command::EMPTY
        };
        let root = CommandMeta {
            cmd: &command,
            flag_meta_tables: &[&FORCE_META],
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            help_template: Some("{$heading}CUSTOM HELP{/$}\n\n{{usage}}\n\n{$cyan}{{flags}}{/$}"),
            root: &root,
            ..Spec::EMPTY
        };

        let plain = render_styled(&spec, &command, false, Style::PLAIN).expect("root page");
        assert!(plain.starts_with("CUSTOM HELP\n\nUsage: ex"), "{plain}");
        assert!(!plain.contains("{$"), "{plain}");

        let coloured = render_styled(&spec, &command, false, Style::COLOURED).expect("root page");
        assert!(coloured.starts_with("\u{1b}[1;33mCUSTOM HELP\u{1b}[0m"));
        assert!(coloured.contains("\u{1b}[36m\u{1b}[1;33mFlags:"));
        assert_eq!(strip_ansi(&coloured), plain);

        let malformed = Spec {
            name: "ex",
            help_template: Some("before {$red and {{usage}}"),
            root: &root,
            ..Spec::EMPTY
        };
        let page = render_styled(&malformed, &command, false, Style::COLOURED)
            .expect("a programmatic malformed template remains renderable");
        assert!(page.starts_with("before {$red and \u{1b}[1;33mUsage:"));
    }

    #[test]
    fn plain_help_strips_ansi_authored_before_style_selection() {
        let command = Command {
            name: "ex",
            ..Command::EMPTY
        };
        let root = CommandMeta {
            cmd: &command,
            extra: Some(&CommandExtra {
                after_long_help: Some(
                    "\u{1b}[1m\u{1b}[4mExamples:\u{1b}[22m\u{1b}[24m\n\n    \u{1b}[1mex run\u{1b}[22m",
                ),
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            root: &root,
            ..Spec::EMPTY
        };

        let plain = render_styled(&spec, &command, true, Style::PLAIN).expect("root page");
        assert!(plain.contains("Examples:\n\n    ex run"), "{plain}");
        assert!(!plain.contains('\u{1b}'), "{plain:?}");
        assert_eq!(render(&spec, &command, true).as_deref(), Some(&*plain));

        let coloured = render_styled(&spec, &command, true, Style::COLOURED).expect("root page");
        assert!(coloured.contains("\u{1b}[1m\u{1b}[4mExamples:"));
        assert_eq!(strip_ansi(&coloured), plain);
    }

    #[test]
    fn equals_separates_a_coloured_flag_from_its_value() {
        assert_eq!(
            styled_flag_usage("--output=<FILE>", Style::COLOURED),
            "\u{1b}[1;32m--output\u{1b}[0m=\u{1b}[1;35m<FILE>\u{1b}[0m"
        );
        assert_eq!(
            styled_flag_usage("--color[=WHEN]", Style::COLOURED),
            "\u{1b}[1;32m--color\u{1b}[0m[=\u{1b}[1;35mWHEN\u{1b}[0m]"
        );
        assert_eq!(
            styled_flag_usage("<--output <OUTPUT>>", Style::COLOURED),
            "<\u{1b}[1;32m--output\u{1b}[0m \u{1b}[1;35m<OUTPUT>\u{1b}[0m>"
        );
    }

    #[test]
    fn a_palette_remaps_metavar_colour_without_changing_plain_text() {
        const CYAN_METAVAR: Palette = Palette::DEFAULT.metavar("cyan+bold");
        let cyan = Style::COLOURED.palette(&CYAN_METAVAR);
        assert_eq!(
            styled_flag_usage("--output=<FILE>", cyan),
            "\u{1b}[1;32m--output\u{1b}[0m=\u{1b}[1;36m<FILE>\u{1b}[0m"
        );
        assert_eq!(
            styled_flag_usage("--output=<FILE>", Style::PLAIN.palette(&CYAN_METAVAR)),
            "--output=<FILE>"
        );
    }

    #[test]
    fn a_palette_remaps_template_role_tags() {
        const CYAN_HEADING: Palette = Palette::DEFAULT.heading("cyan+bold");
        let command = Command {
            name: "ex",
            ..Command::EMPTY
        };
        let root = CommandMeta {
            cmd: &command,
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            help_template: Some("{$heading}CUSTOM HELP{/$}\n\n{{usage}}"),
            root: &root,
            ..Spec::EMPTY
        };
        let cyan = Style::COLOURED.palette(&CYAN_HEADING);
        let coloured = render_styled(&spec, &command, false, cyan).expect("root page");
        assert!(
            coloured.starts_with("\u{1b}[1;36mCUSTOM HELP\u{1b}[0m"),
            "{coloured:?}"
        );
    }

    #[test]
    fn a_palette_expands_role_names_once() {
        const PALETTE: Palette = Palette::DEFAULT.heading("cyan+bold").metavar("heading");
        assert_eq!(
            styled_flag_usage("<FILE>", Style::COLOURED.palette(&PALETTE)),
            "\u{1b}[1;33m<FILE>\u{1b}[0m"
        );
    }

    #[test]
    fn metavar_scanning_handles_lowercase_capitalized_and_unicode_words() {
        assert_eq!(
            styled_flag_usage("ex [file]", Style::COLOURED),
            "ex [\u{1b}[1;35mfile\u{1b}[0m]"
        );
        assert_eq!(
            styled_flag_usage("ex Add [ÜBERSICHT]", Style::COLOURED),
            "ex Add [\u{1b}[1;35mÜBERSICHT\u{1b}[0m]"
        );
        assert_eq!(
            styled_flag_usage("ex TOOL@VERSION", Style::COLOURED),
            "ex \u{1b}[1;35mTOOL@VERSION\u{1b}[0m"
        );
    }

    #[test]
    #[cfg(feature = "help-advanced")]
    fn flattened_descendant_rows_receive_argument_and_flag_styles() {
        static FILE: ArgTable<'static> = crate::arg_table![ArgDef {
            name: "file",
            ..ArgDef::REQUIRED
        }];
        static FORCE: FlagTable<'static> = crate::flag_table![FlagDef {
            name: "force",
            longs: &["force"],
            ..FlagDef::BOOL
        }];
        static FILE_META: ArgMetaTable<'static> = crate::arg_meta_table!(
            &FILE,
            [ArgMetaDef {
                help: Some("A file"),
                required: false,
                ..ArgMetaDef::EMPTY
            }]
        );
        static FORCE_META: FlagMetaTable<'static> = crate::flag_meta_table!(
            &FORCE,
            [FlagMetaDef {
                help: Some("Force it"),
                ..FlagMetaDef::EMPTY
            }]
        );
        let run = Command {
            name: "run",
            arg_tables: &[&FILE],
            flag_tables: &[&FORCE],
            ..Command::EMPTY
        };
        let root_command = Command {
            name: "ex",
            subcommands: &[&run],
            ..Command::EMPTY
        };
        let run_meta = CommandMeta {
            cmd: &run,
            arg_meta_tables: &[&FILE_META],
            flag_meta_tables: &[&FORCE_META],
            ..CommandMeta::EMPTY
        };
        let root_meta = CommandMeta {
            cmd: &root_command,
            subcommands: &[&run_meta],
            extra: Some(&CommandExtra {
                flatten_help: true,
                ..CommandExtra::EMPTY
            }),
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            root: &root_meta,
            ..Spec::EMPTY
        };

        let page = render_styled(&spec, &root_command, false, Style::COLOURED).expect("root help");
        assert!(page.contains("[\u{1b}[1;35mfile\u{1b}[0m]"), "{page:?}");
        assert!(page.contains("\u{1b}[1;32m--force\u{1b}[0m"), "{page:?}");
    }

    #[test]
    fn coloured_help_renders_inline_markdown_emphasis() {
        let page = "Use **force** for *all* files, _including_hidden_, `--literally`, and ~~never~~ this.\n  --dry_run  Keep snake_case and an unmatched * glob\n\nExamples:\n    $ echo `date`\n";
        let coloured = painted_prose(page.to_string(), Style::COLOURED);

        assert!(
            coloured.contains("\u{1b}[1mforce\u{1b}[22m"),
            "{coloured:?}"
        );
        assert!(coloured.contains("\u{1b}[3mall\u{1b}[23m"), "{coloured:?}");
        assert!(
            coloured.contains("\u{1b}[3mincluding_hidden\u{1b}[23m"),
            "{coloured:?}"
        );
        assert!(
            coloured.contains("\u{1b}[36m--literally\u{1b}[39m"),
            "{coloured:?}"
        );
        assert!(
            coloured.contains("\u{1b}[9mnever\u{1b}[29m"),
            "{coloured:?}"
        );
        assert!(coloured.contains("--dry_run  Keep snake_case and an unmatched * glob"));
        assert!(coloured.contains("    $ echo `date`"));
        assert!(!coloured.contains("**force**"));
    }

    #[test]
    fn inline_emphasis_nests_and_can_be_escaped() {
        assert_eq!(
            styled_inline("**bold and *italic*** plus \\*literal\\*", None),
            "\u{1b}[1mbold and \u{1b}[3mitalic\u{1b}[23m\u{1b}[1m\u{1b}[22m plus *literal*"
        );
        assert_eq!(
            styled_inline("*italic and **bold***", None),
            "\u{1b}[3mitalic and \u{1b}[1mbold\u{1b}[22m\u{1b}[3m\u{1b}[23m"
        );
        assert_eq!(
            styled_inline("_italic and __bold___", None),
            "\u{1b}[3mitalic and \u{1b}[1mbold\u{1b}[22m\u{1b}[3m\u{1b}[23m"
        );
    }

    #[test]
    fn intraword_underscore_runs_remain_literal() {
        assert_eq!(
            styled_inline("foo__bar__ foo___bar___ baz_qux", None),
            "foo__bar__ foo___bar___ baz_qux"
        );
    }

    #[test]
    fn an_escape_skips_one_closing_marker() {
        assert_eq!(
            styled_inline("*italic \\**", None),
            "\u{1b}[3mitalic *\u{1b}[23m"
        );
        assert_eq!(
            styled_inline("**bold \\***", None),
            "\u{1b}[1mbold *\u{1b}[22m"
        );
    }

    #[test]
    fn a_shared_delimiter_run_is_bold_and_italic() {
        assert_eq!(
            styled_inline("***combined***", None),
            "\u{1b}[1;3mcombined\u{1b}[22;23m"
        );
        assert_eq!(
            styled_inline("___combined___", None),
            "\u{1b}[1;3mcombined\u{1b}[22;23m"
        );
    }

    #[test]
    fn combined_emphasis_can_nest_in_single_emphasis() {
        assert_eq!(
            styled_inline("*italic ***combined*** tail*", None),
            "\u{1b}[3mitalic \u{1b}[1;3mcombined\u{1b}[22;23m\u{1b}[3m tail\u{1b}[23m"
        );
        assert_eq!(
            styled_inline("**bold ***combined*** tail**", None),
            "\u{1b}[1mbold \u{1b}[1;3mcombined\u{1b}[22;23m\u{1b}[1m tail\u{1b}[22m"
        );
    }

    #[test]
    fn a_closing_run_remainder_can_open_an_adjacent_span() {
        assert_eq!(
            styled_inline("*italic***bold**", None),
            "\u{1b}[3mitalic\u{1b}[23m\u{1b}[1mbold\u{1b}[22m"
        );
        assert_eq!(
            styled_inline("**bold***italic*", None),
            "\u{1b}[1mbold\u{1b}[22m\u{1b}[3mitalic\u{1b}[23m"
        );
    }

    fn strip_ansi(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\u{1b}' && chars.peek() == Some(&'[') {
                chars.next();
                for code in chars.by_ref() {
                    if code == 'm' {
                        break;
                    }
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    #[test]
    fn a_commands_own_name_outranks_another_commands_alias() {
        // `query` is declared first and aliases "install" — the same name
        // `install` uses as its own. Resolving the default must not let the
        // earlier-declared alias shadow the real match.
        let query = Command {
            name: "query",
            aliases: &["install"],
            ..Command::EMPTY
        };
        let install = Command {
            name: "install",
            ..Command::EMPTY
        };
        let query_meta = CommandMeta {
            cmd: &query,
            ..CommandMeta::EMPTY
        };
        let install_meta = CommandMeta {
            cmd: &install,
            ..CommandMeta::EMPTY
        };
        let root_cmd = Command {
            name: "ex",
            ..Command::EMPTY
        };
        let root_meta = CommandMeta {
            cmd: &root_cmd,
            subcommands: &[&query_meta, &install_meta],
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            name: "ex",
            default_subcommand: Some("install"),
            root: &root_meta,
            ..Spec::EMPTY
        };

        let resolved = default_visible_child(&spec, &root_meta).expect("a default is resolved");
        assert_eq!(resolved.cmd.name, "install");
    }

    #[test]
    fn route_to_view_respects_view_global_filter() {
        static ROOT_FLAGS: crate::FlagTable<'static> = crate::flag_table![crate::FlagDef {
            key: 1,
            name: "config",
            longs: &["config"],
            global: true,
            ..crate::FlagDef::VALUE
        }];
        let run = Command {
            name: "run",
            ..Command::EMPTY
        };
        let tool = Command {
            name: "tool",
            subcommands: &[&run],
            ..Command::EMPTY
        };
        let root = Command {
            name: "app",
            flag_tables: &[&ROOT_FLAGS],
            subcommands: &[&tool],
            ..Command::EMPTY
        };
        let omitted_view = ViewMeta {
            id: "tool-view",
            name: "tool-view",
            bin: "tool-view",
            root: "tool",
            all_globals: false,
            globals: &[],
        };
        let carried_view = ViewMeta {
            globals: &["--config"],
            ..omitted_view
        };
        let argv =
            ["tool-view", "--config", "file.toml", "run", "--help"].map(std::ffi::OsStr::new);
        assert!(
            super::route_to_view(&root, &argv, &run, &omitted_view).is_none(),
            "omitted root global must stop routing before run"
        );
        let carried = super::route_to_view(&root, &argv, &run, &carried_view)
            .expect("carried root global should route to run");
        assert_eq!(
            carried.iter().map(|c| c.name).collect::<Vec<_>>(),
            ["app", "tool", "run"]
        );

        static ROOT_FLAG_METAS: FlagMetaTable<'static> =
            crate::flag_meta_table!(&ROOT_FLAGS, [FlagMetaDef::EMPTY]);
        let run_meta = CommandMeta {
            cmd: &run,
            ..CommandMeta::EMPTY
        };
        let tool_meta = CommandMeta {
            cmd: &tool,
            subcommands: &[&run_meta],
            ..CommandMeta::EMPTY
        };
        let root_meta = CommandMeta {
            cmd: &root,
            flag_meta_tables: &[&ROOT_FLAG_METAS],
            subcommands: &[&tool_meta],
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            root: &root_meta,
            ..Spec::EMPTY
        };
        let page = super::page_view(
            &spec,
            &root,
            &argv,
            &run,
            &omitted_view,
            super::Page::Short,
            super::Style::PLAIN,
        )
        .expect("view fallback page renders");
        assert!(
            page.contains("Usage: tool-view run"),
            "fallback should stay scoped to view: {page}"
        );
        assert!(
            !page.contains("--config"),
            "fallback must not leak omitted root global: {page}"
        );
    }

    #[test]
    fn shared_flattened_global_table_renders_once_in_leaf_help() {
        static SHARED_FLAGS: crate::FlagTable<'static> = crate::flag_table![crate::FlagDef {
            key: 7,
            name: "verbose",
            longs: &["verbose"],
            global: true,
            ..crate::FlagDef::BOOL
        }];
        static SHARED_METAS: FlagMetaTable<'static> = crate::flag_meta_table!(
            &SHARED_FLAGS,
            [FlagMetaDef {
                help: Some("Verbose output"),
                ..FlagMetaDef::EMPTY
            }]
        );
        let leaf = Command {
            name: "leaf",
            ..Command::EMPTY
        };
        let mid = Command {
            name: "mid",
            flag_tables: &[&SHARED_FLAGS],
            subcommands: &[&leaf],
            ..Command::EMPTY
        };
        let root = Command {
            name: "app",
            flag_tables: &[&SHARED_FLAGS],
            subcommands: &[&mid],
            ..Command::EMPTY
        };
        let leaf_meta = CommandMeta {
            cmd: &leaf,
            ..CommandMeta::EMPTY
        };
        let mid_meta = CommandMeta {
            cmd: &mid,
            flag_meta_tables: &[&SHARED_METAS],
            subcommands: &[&leaf_meta],
            ..CommandMeta::EMPTY
        };
        let root_meta = CommandMeta {
            cmd: &root,
            flag_meta_tables: &[&SHARED_METAS],
            subcommands: &[&mid_meta],
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            root: &root_meta,
            ..Spec::EMPTY
        };
        let page = super::render_styled(&spec, &leaf, false, super::Style::PLAIN)
            .expect("leaf help renders");
        assert_eq!(
            page.matches("--verbose").count(),
            1,
            "shared flattened global must appear only once in leaf help:\n{page}"
        );
    }

    #[test]
    fn distinct_tables_sharing_meta_slice_preserve_help_identity_and_order() {
        static FLAGS_A: crate::FlagTable<'static> = crate::flag_table![crate::FlagDef {
            name: "aaa",
            longs: &["aaa"],
            global: true,
            ..crate::FlagDef::BOOL
        }];
        static FLAGS_B: crate::FlagTable<'static> = crate::flag_table![crate::FlagDef {
            name: "bbb",
            longs: &["bbb"],
            global: true,
            ..crate::FlagDef::BOOL
        }];
        static SHARED_META_SLICE: [crate::spec::FlagMeta<'static>; 1] =
            [crate::spec::FlagMeta::EMPTY];
        static META_A: FlagMetaTable<'static> = FlagMetaTable {
            flags: &FLAGS_A,
            strings: "\0",
            metas: &SHARED_META_SLICE,
        };
        static META_B: FlagMetaTable<'static> = FlagMetaTable {
            flags: &FLAGS_B,
            strings: "\0",
            metas: &SHARED_META_SLICE,
        };
        let leaf = Command {
            name: "leaf",
            ..Command::EMPTY
        };
        let root = Command {
            name: "app",
            flag_tables: &[&FLAGS_A, &FLAGS_B],
            subcommands: &[&leaf],
            ..Command::EMPTY
        };
        let leaf_meta = CommandMeta {
            cmd: &leaf,
            ..CommandMeta::EMPTY
        };
        let root_meta = CommandMeta {
            cmd: &root,
            flag_meta_tables: &[&META_A, &META_B],
            subcommands: &[&leaf_meta],
            ..CommandMeta::EMPTY
        };
        let spec = Spec {
            root: &root_meta,
            ..Spec::EMPTY
        };
        let page = super::render_styled(&spec, &leaf, false, super::Style::PLAIN)
            .expect("leaf help renders");
        assert!(
            page.contains("--aaa") && page.contains("--bbb"),
            "shared metas slice across distinct FlagTables must render both flags:\n{page}"
        );
    }
}
#[cfg(test)]
#[test]
fn an_overflowing_entry_wraps_even_when_the_page_is_very_narrow() {
    let mut page = String::new();
    let width = 10;
    let col = usage_column_width("--long".chars().count(), width);

    entry(
        &mut page,
        "--long",
        "--long",
        Some("alpha beta"),
        col,
        width,
        false,
    );

    assert_eq!(page, "  --long\n    alpha\n    beta\n");
}

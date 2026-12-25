//! Checks that the commands a CLI's docs show are ones its spec declares.
//!
//! Each command a page shows is walked through the spec: every subcommand has to be one the CLI
//! has, and every flag one that command accepts. Values are not checked, so a placeholder such
//! as `<file>` is fine, and nor is anything left out, since prose names a command without its
//! required arguments.
//!
//! This is stricter than the parser in one place. A spec that says nothing about unknown flags
//! has them handed on as values, which in a page is far more often a flag that was renamed, so
//! only an explicit `unknown_flags "value"` is read as forwarding them.
//!
//! A command that is wrong on purpose, or that nobody types (output, a message the program
//! prints), is skipped with `<!-- cli: skip -->`. On a line of its own, the marker skips the
//! fenced block or the heading that follows. Directly after an inline code span, with no space
//! between, it skips that span.

mod extract;

use std::path::{Path, PathBuf};

use usage::miette::{Result, bail, miette};
use usage::spec::arg::SpecDoubleDashChoices;
use usage::spec::unknown_flags::UnknownFlags;
use usage::{Spec, SpecArg, SpecCommand, SpecFlag, SpecFlagAction};

use super::{LintIssue, Severity, program_basename};
use extract::{Word, commands_in};

/// What a program prints after its own name in log lines, which console blocks show.
const LOG_LEVELS: &[&str] = &["TRACE", "DEBUG", "INFO", "WARN", "ERROR"];

/// The findings for every command under `paths`, in the order the pages show them.
pub(super) fn lint_docs(spec: &Spec, paths: &[PathBuf]) -> Result<Vec<LintIssue>> {
    let programs = programs(spec);
    let mut issues = vec![];
    let mut checked = 0;
    for page in pages(paths)? {
        let markdown = std::fs::read_to_string(&page)
            .map_err(|err| miette!("Failed to read {}: {err}", shown(&page)))?;
        for (line, words) in commands_in(&markdown) {
            let Some((program, applet, args)) = invoked(&programs, &words) else {
                continue;
            };
            checked += 1;
            if let Err(problem) = check(program, applet, args) {
                issues.push(LintIssue {
                    severity: Severity::Error,
                    code: problem.code.to_string(),
                    message: printable(&format!(
                        "{}, shown as `{}`",
                        problem.message,
                        text(&words)
                    )),
                    location: Some(format!("{}:{line}", shown(&page))),
                });
            }
        }
    }
    // a wrong path, or a spec under another name, would otherwise pass forever
    if checked == 0 {
        let names: Vec<String> = programs
            .iter()
            .flat_map(|program| &program.names)
            .map(|name| format!("`{name}`"))
            .collect();
        issues.push(LintIssue {
            severity: Severity::Error,
            code: "no-doc-commands".to_string(),
            message: format!("The docs show no {} commands to check", names.join(" or ")),
            location: None,
        });
    }
    Ok(issues)
}

/// Escapes control characters, so that a page cannot change how a terminal shows the report.
fn printable(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

fn shown(path: &Path) -> String {
    printable(&path.display().to_string())
}

/// The Markdown pages at `paths`. A file is read whatever it is called; a directory is searched
/// for Markdown, in name order so that the findings come out the same everywhere. A path given
/// here is followed when it is a symlink; the ones found by searching are not.
fn pages(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut found = vec![];
    for path in paths {
        if path.is_dir() {
            search(path, &mut found)?;
        } else if path.exists() {
            add(&mut found, path.clone());
        } else {
            bail!("No docs at {}", path.display());
        }
    }
    Ok(found)
}

/// Adds a page that is not there yet, as `docs` and `docs/cli.md` would both name one.
fn add(found: &mut Vec<PathBuf>, page: PathBuf) {
    if !found.contains(&page) {
        found.push(page);
    }
}

fn search(dir: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    let failed = |err| miette!("Failed to read {}: {err}", shown(dir));
    let mut paths = vec![];
    for entry in std::fs::read_dir(dir).map_err(failed)? {
        paths.push(entry.map_err(failed)?.path());
    }
    paths.sort();
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        // dependencies and site output (`.vitepress`) hold pages about other programs, or copies
        // of these; a symlink could lead back up the tree
        if name.starts_with('.') || name == "node_modules" || path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            search(&path, found)?;
        } else if path.is_file()
            // a named pipe would be waited on forever
            && [".md", ".mdx", ".markdown"]
                .iter()
                .any(|ext| name.ends_with(ext))
        {
            add(found, path);
        }
    }
    Ok(())
}

/// A program the spec describes: the CLI itself, or one of its views.
struct Program {
    names: Vec<String>,
    spec: Spec,
}

fn programs(spec: &Spec) -> Vec<Program> {
    let program = |names: &[&str], spec: Spec| {
        let mut names: Vec<String> = names
            .iter()
            .filter(|name| !name.is_empty())
            .map(|name| program_basename(name).to_string())
            .collect();
        names.dedup();
        Program { names, spec }
    };
    let mut programs = vec![program(&[&spec.bin, &spec.name], spec.clone())];
    for view in spec.views.values() {
        // one that cannot be built has a finding of its own
        if let Ok(spec) = spec.for_view(&view.id) {
            programs.push(program(&[&view.bin, &view.id], spec));
        }
    }
    programs
}

/// The program a command runs, the command its name selects and the words after it. A program
/// named on its own is prose, and so is one followed by what the program prints rather than what
/// someone types.
fn invoked<'a>(
    programs: &'a [Program],
    words: &'a [Word],
) -> Option<(&'a Program, Option<&'a SpecCommand>, &'a [Word])> {
    let (name, args) = words.split_first()?;
    let base = program_basename(&name.text);
    let named = |program: &&Program| program.names.iter().any(|name| name == base);
    let (program, applet) = match programs.iter().find(named) {
        Some(program) => (program, None),
        // a multicall program also goes by the names of its commands
        None => programs
            .iter()
            .filter(|program| program.spec.multicall)
            .find_map(|program| Some((program, Some(program.spec.cmd.find_subcommand(base)?))))?,
    };
    let first = args.first()?;
    let output = first.text == "=" || LOG_LEVELS.contains(&first.text.as_str());
    (!output).then_some((program, applet, args))
}

fn text(words: &[Word]) -> String {
    let words: Vec<&str> = words.iter().map(|word| word.text.as_str()).collect();
    words.join(" ")
}

#[derive(Debug)]
struct Problem {
    code: &'static str,
    message: String,
}

/// Walks the words after the program through its spec, from the command its name selects.
fn check(program: &Program, applet: Option<&SpecCommand>, words: &[Word]) -> Result<(), Problem> {
    let spec = &program.spec;
    // the commands entered so far; a global flag of any of them is accepted
    let mut path = vec![&spec.cmd];
    path.extend(applet);
    let mut place = Place::default();
    // after `--`, every word is an argument
    let mut trailing = false;
    // also after one that an argument keeps as a value, which separates nothing
    let mut flags = true;
    // an argument has started that takes everything after it, dash or not
    let mut rest = false;
    // a separator such as `:::` was read, after which the command stays the same
    let mut again = false;
    let mut i = 0;
    while i < words.len() {
        let word = &words[i];
        let text = word.text.as_str();
        let cmd = *path.last().unwrap();
        i += 1;
        let clause = cmd.clause.as_ref().and_then(|c| c.separator.as_deref());
        if cmd.restart_token.as_deref() == Some(text) || (!trailing && clause == Some(text)) {
            (place, trailing, flags) = (Place::default(), false, true);
            (rest, again) = (false, true);
            continue;
        }
        if rest {
            // an explicit `--` still protects a separator after it
            trailing |= text == "--";
            continue;
        }
        // `[--json]`, `[FLAGS]`, `<FLAGS>` (a command with required flags) and `<--json>` are
        // usage notation: the line describes the command and is not something to type
        if !word.quoted && (text.starts_with('[') || text.starts_with("<-") || text == "<FLAGS>") {
            return Ok(());
        }
        if text == "--" && !trailing {
            // `mycli -- x`: what takes `x` depends on the program
            if !place.started && !cmd.subcommands.is_empty() {
                return Ok(());
            }
            flags = false;
            let keeps = arg_at(cmd, place, true).is_some_and(|(_, arg)| {
                arg.var && arg.double_dash == SpecDoubleDashChoices::Preserve
            });
            if !keeps {
                trailing = true;
                // the parser goes on at the argument that has to follow it
                let after = |arg: &SpecArg| arg.double_dash == SpecDoubleDashChoices::Required;
                if let Some(target) = active_args(cmd).iter().position(after)
                    && target > place.arg
                {
                    (place.arg, place.taken) = (target, 0);
                }
                continue;
            }
        }
        // a flag is checked by its name, also when its value is a placeholder
        if flags && (is_flag(text) || is_numeric_short(&path, text)) {
            match flag_values(spec, &path, text, &words[i..]) {
                FlagWord::Known { values } => i += values,
                FlagWord::Exits => return Ok(()),
                // `mycli run <script> --watch`: the script's own flags start here
                FlagWord::Unknown(_) if starts_trailing_args(spec, &path, place) => {
                    rest = true;
                }
                FlagWord::Unknown(flag) => {
                    if path.len() == 1
                        && spec.default_subcommand_flags
                        && let Some(default) = default_subcommand(spec)
                    {
                        path.push(default);
                        i -= 1;
                    } else if unknown_flags(spec, &path) != Some(UnknownFlags::Value)
                        // a mount names its command before the flags that command takes
                        || (!cmd.mounts.is_empty() && !place.started)
                    {
                        return Err(Problem {
                            code: "unknown-doc-flag",
                            message: format!("{} has no flag {flag}", name_of(program, &path)),
                        });
                    } else {
                        match positional(program, &path, &mut place, trailing, again, word)? {
                            Taken::Word => {}
                            Taken::Rest => rest = true,
                            Taken::Clause => (trailing, flags) = (false, true),
                            Taken::Unknown => return Ok(()),
                        }
                    }
                }
            }
            continue;
        }
        if !place.started && !trailing && !again {
            if let Some(sub) = cmd.find_subcommand(text) {
                path.push(sub);
                continue;
            }
            if text == "help" && !cmd.subcommands.is_empty() && !cmd.disable_help_subcommand {
                return help_target(program, path, &words[i..]);
            }
            if path.len() == 1
                && !is_placeholder(text)
                // a mount can name commands that come before the default one
                && !cmd.mounts.iter().any(|mount| mount.overrides_default)
                && let Some(default) = default_subcommand(spec)
            {
                // the word may name a command of the default one
                path.push(default);
                i -= 1;
                continue;
            }
        }
        match positional(program, &path, &mut place, trailing, again, word)? {
            Taken::Word => {}
            Taken::Rest => rest = true,
            Taken::Clause => (trailing, flags) = (false, true),
            Taken::Unknown => return Ok(()),
        }
    }
    Ok(())
}

/// Checks the command that `mycli help` is asked about.
fn help_target<'a>(
    program: &'a Program,
    mut path: Vec<&'a SpecCommand>,
    words: &[Word],
) -> Result<(), Problem> {
    for word in words {
        if word.text.starts_with(['-', '[']) || is_placeholder(&word.text) {
            return Ok(());
        }
        let cmd = *path.last().unwrap();
        match cmd.find_subcommand(&word.text) {
            Some(sub) => path.push(sub),
            None if !cmd.mounts.is_empty() || cmd.external_subcommand => return Ok(()),
            None => return Err(unknown_command(program, &path, &word.text)),
        }
    }
    Ok(())
}

/// The argument that takes the next word.
#[derive(Clone, Copy, Default)]
struct Place {
    started: bool,
    arg: usize,
    /// The words that argument has so far.
    taken: usize,
}

impl Place {
    fn next_arg(&mut self) {
        self.arg += 1;
        self.taken = 0;
    }
}

/// What a positional word turned out to be.
enum Taken {
    /// One argument, or a part of one.
    Word,
    /// The start of an argument that takes everything after it.
    Rest,
    /// The last argument of a clause that has no separator, after which the next one starts.
    Clause,
    /// The start of something the spec does not describe, such as the task this one runs.
    Unknown,
}

fn positional(
    program: &Program,
    path: &[&SpecCommand],
    place: &mut Place,
    trailing: bool,
    again: bool,
    word: &Word,
) -> Result<Taken, Problem> {
    let text = word.text.as_str();
    let cmd = *path.last().unwrap();
    // the word names a command the mounted program declares, and the rest are its own
    if !cmd.mounts.is_empty() {
        return Ok(Taken::Unknown);
    }
    // a word with a sigil goes to its own argument, and the others keep their places
    let sigil = |arg: &SpecArg| {
        let rest = arg.sigil.as_deref().and_then(|s| text.strip_prefix(s));
        rest.is_some_and(|rest| !rest.is_empty())
    };
    if path.iter().flat_map(|cmd| &cmd.args).any(sigil) {
        return Ok(Taken::Word);
    }
    let first = !place.started;
    if first && !trailing && !again && cmd.external_subcommand {
        return Ok(Taken::Unknown);
    }
    // the word that ends a variadic argument is not one of its values
    if place.taken > 0 && ends_values(&active_args(cmd)[place.arg], text) {
        place.next_arg();
        return Ok(Taken::Word);
    }
    // `"$@"` or an unquoted `$ARGS` may be no words at all, so the ones after it are not
    // counted from it
    let counted = !text.starts_with('$') || (word.quoted && !text.contains('@'));
    place.started |= counted;
    if let Some((index, arg)) = arg_at(cmd, *place, trailing) {
        if counted {
            if index != place.arg {
                (place.arg, place.taken) = (index, 0);
            }
            place.taken += values_in(path, arg, trailing, text);
            if place.taken >= most_values(arg) {
                place.next_arg();
            }
        }
        // a clause without a separator has one argument, and starts again with each
        if cmd.clause.as_ref().is_some_and(|c| c.separator.is_none()) {
            if !counted {
                return Ok(Taken::Word);
            }
            (place.arg, place.taken) = (0, 0);
            return Ok(Taken::Clause);
        }
        return Ok(match arg.double_dash {
            SpecDoubleDashChoices::Automatic => Taken::Rest,
            _ => Taken::Word,
        });
    }
    if first && !cmd.subcommands.is_empty() {
        // `mycli db <command> --force`: which subcommand is not known
        return if is_placeholder(text) {
            Ok(Taken::Unknown)
        } else {
            Err(unknown_command(program, path, text))
        };
    }
    // a placeholder such as `…` is not one word
    if is_placeholder(text) {
        return Ok(Taken::Word);
    }
    Err(Problem {
        code: "unexpected-doc-arg",
        message: format!("{} takes no argument `{text}`", name_of(program, path)),
    })
}

/// The arguments a command takes: its own, or those of the clause it repeats.
fn active_args(cmd: &SpecCommand) -> &[SpecArg] {
    cmd.clause.as_ref().map_or(&cmd.args, |clause| &clause.args)
}

fn ends_values(arg: &SpecArg, text: &str) -> bool {
    arg.var && arg.value_terminator.as_deref() == Some(text)
}

/// The argument that takes the word at a place, and its position.
fn arg_at(cmd: &SpecCommand, place: Place, trailing: bool) -> Option<(usize, &SpecArg)> {
    let mut args = active_args(cmd).iter().enumerate().skip(place.arg);
    // an argument that has to follow `--` takes nothing before it, and one with a sigil only
    // takes words that start with it
    args.find(|(_, arg)| {
        arg.sigil.is_none() && (arg.double_dash != SpecDoubleDashChoices::Required || trailing)
    })
}

/// How many values a word gives an argument, which `a,b` can be two of.
fn values_in(path: &[&SpecCommand], arg: &SpecArg, trailing: bool, text: &str) -> usize {
    let whole = (trailing || arg.double_dash == SpecDoubleDashChoices::Automatic)
        && path.iter().any(|cmd| cmd.dont_delimit_trailing_values);
    match arg.delimiter {
        Some(delimiter) if arg.var && !whole => text.split(delimiter).count(),
        _ => 1,
    }
}

/// The most values an argument takes.
fn most_values(arg: &SpecArg) -> usize {
    if arg.var {
        arg.var_max.unwrap_or(usize::MAX)
    } else {
        arg.value_names.len().max(1)
    }
}

fn unknown_command(program: &Program, path: &[&SpecCommand], text: &str) -> Problem {
    Problem {
        code: "unknown-doc-command",
        message: format!("{} has no command `{text}`", name_of(program, path)),
    }
}

/// The command as someone types it, `mycli db migrate`.
fn name_of(program: &Program, path: &[&SpecCommand]) -> String {
    let mut name = program.names[0].clone();
    for cmd in &path[1..] {
        name.push(' ');
        name.push_str(&cmd.name);
    }
    format!("`{name}`")
}

fn default_subcommand(spec: &Spec) -> Option<&SpecCommand> {
    spec.cmd
        .find_subcommand(spec.default_subcommand.as_deref()?)
}

/// What a word that starts with a dash turned out to be.
enum FlagWord {
    /// A flag the command accepts, taking this many of the words after it as values.
    Known {
        values: usize,
    },
    /// A request for help or the version, after which nothing else is read.
    Exits,
    Unknown(String),
}

fn flag_values(spec: &Spec, path: &[&SpecCommand], text: &str, rest: &[Word]) -> FlagWord {
    let cmd = *path.last().unwrap();
    let root = path.len() == 1;
    let version = root
        && (spec.version.is_some() || spec.long_version.is_some())
        && !spec.cmd.disable_version_flag;
    if let Some(long) = text.strip_prefix("--") {
        let (name, attached) = match long.split_once('=') {
            Some((name, _)) => (name, true),
            None => (long, false),
        };
        let negated = format!("--{name}");
        let flag = find_flag(path, &|f| {
            f.long.iter().chain(&f.hidden_aliases).any(|l| l == name)
                || f.negate.as_deref() == Some(&negated)
        });
        return match flag {
            Some(flag) if flag.action != SpecFlagAction::Set => FlagWord::Exits,
            Some(flag) => FlagWord::Known {
                values: values_taken(flag, cmd, attached, rest),
            },
            // a command that declares no help flag may still answer it itself
            None if name == "help" || (version && name == "version") => FlagWord::Exits,
            None => FlagWord::Unknown(negated),
        };
    }
    let mut cluster = text[1..].chars().peekable();
    while let Some(c) = cluster.next() {
        match find_short(path, c) {
            Some(flag) if flag.action != SpecFlagAction::Set => return FlagWord::Exits,
            // the rest of the cluster is the value, or else the words after it
            Some(flag) if flag.arg.is_some() || cluster.peek() == Some(&'=') => {
                let attached = cluster.peek().is_some();
                let values = values_taken(flag, cmd, attached, rest);
                return FlagWord::Known { values };
            }
            Some(_) => {}
            None if matches!(c, 'h' | '?') || (version && c == 'V') => return FlagWord::Exits,
            None => return FlagWord::Unknown(format!("-{c}")),
        }
    }
    FlagWord::Known { values: 0 }
}

/// A flag of the innermost command, or a global flag of one it sits under.
fn find_flag<'a>(
    path: &[&'a SpecCommand],
    matches: &dyn Fn(&SpecFlag) -> bool,
) -> Option<&'a SpecFlag> {
    let (cmd, parents) = path.split_last()?;
    // a clause is a group of flags and arguments that repeats
    let clause = cmd.clause.iter().flat_map(|clause| &clause.flags);
    cmd.flags
        .iter()
        .chain(clause)
        .find(|f| matches(f))
        .or_else(|| {
            parents
                .iter()
                .rev()
                .flat_map(|parent| &parent.flags)
                .find(|f| f.global && matches(f))
        })
}

fn find_short<'a>(path: &[&'a SpecCommand], c: char) -> Option<&'a SpecFlag> {
    find_flag(path, &|f| {
        f.short.contains(&c) || f.hidden_short_aliases.contains(&c)
    })
}

/// Whether a word such as `-1` is a flag that is declared, and not a negative number.
fn is_numeric_short(path: &[&SpecCommand], text: &str) -> bool {
    matches!(text.as_bytes(), [b'-', c] if c.is_ascii_digit() && find_short(path, *c as char).is_some())
}

/// How many of the words after a flag are its values, when the word it is in holds the first one
/// (`--only=a b`) or not.
fn values_taken(flag: &SpecFlag, cmd: &SpecCommand, attached: bool, rest: &[Word]) -> usize {
    let Some(arg) = &flag.arg else {
        return 0;
    };
    let bare = flag.value_optional || flag.default_missing.is_some();
    // where a value may be left out, the name of a command is not one
    let command = |word: &Word| {
        (bare || !arg.required) && !word.quoted && cmd.find_subcommand(&word.text).is_some()
    };
    let separator = cmd.clause.as_ref().and_then(|c| c.separator.as_deref());
    let held = usize::from(attached);
    let mut taken = 0;
    while held + taken < most_values(arg)
        && let Some(word) = rest.get(taken)
    {
        let text = word.text.as_str();
        let number = text != "--" && !is_flag(text);
        let first = held + taken == 0;
        let is_value = if !first && ends_values(arg, text) {
            return taken + 1;
        } else if separator.is_some_and(|s| s == text)
            || first && (flag.require_equals || command(word))
        {
            false
        } else if !text.starts_with('-') || text == "-" {
            true
        } else {
            // only the first value may look like a flag
            (first && flag.allow_hyphen_values())
                || (number && (arg.allow_negative_numbers || (first && !bare)))
        };
        if !is_value {
            break;
        }
        taken += 1;
    }
    taken
}

/// What the command, the nearest one above it that says, or else the spec does with a flag it
/// does not know.
fn unknown_flags(spec: &Spec, path: &[&SpecCommand]) -> Option<UnknownFlags> {
    path.iter()
        .rev()
        .find_map(|cmd| cmd.unknown_flags)
        .or(spec.unknown_flags)
}

/// Whether the next argument takes everything after it, dash or not. A spec that refuses unknown
/// flags still refuses one that comes before that argument has started.
fn starts_trailing_args(spec: &Spec, path: &[&SpecCommand], place: Place) -> bool {
    unknown_flags(spec, path) != Some(UnknownFlags::Error)
        && arg_at(path.last().unwrap(), place, false)
            .is_some_and(|(_, arg)| arg.double_dash == SpecDoubleDashChoices::Automatic)
}

/// Whether a word is read as a flag; `-` and a negative number are values.
fn is_flag(text: &str) -> bool {
    text.strip_prefix('-')
        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// A word that stands for something the reader fills in.
fn is_placeholder(word: &str) -> bool {
    // `COMMAND`, `TOOL@VERSION` and `X.Y.Z`
    let upper = |c: char| c.is_ascii_uppercase() || matches!(c, '_' | '@' | '.');
    (word.len() > 1 && word.chars().all(upper) && word.contains(|c: char| c.is_ascii_uppercase()))
        || word.starts_with('$')
        || word.starts_with('<')
        || word.starts_with('{')
        || word.contains('…')
        || word.contains("...")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = r#"
name "Demo"
bin "demo"
version "1.0.0"
unknown_flags "error"
view "dx" root="exec" name="dev-exec"
flag "-v --verbose" global=#true
flag "-C --cd <dir>" global=#true
flag "--color" negate="--no-color"
cmd "install" {
    alias "i"
    flag "-j --jobs <n>"
    flag "--old" hide=#true
    flag "--only <tool>..." {
        arg "<tool>..." var_max=2
    }
    arg "[tool]..."
}
cmd "db" subcommand_required=#true {
    cmd "migrate" {
        flag "--dry-run"
        flag "--log [level]" {
            arg "[level]"
        }
    }
    cmd "dump" {
        arg "<file>"
    }
}
cmd "exec" unknown_flags="value" {
    arg "<command>"
    arg "[args]..." double_dash="automatic"
}
cmd "with" {
    arg "<tool>"
    arg "[-- command]..." double_dash="required"
}
"#;

    /// The findings for one command line, as `code: message`.
    fn problems(spec: &str, line: &str) -> Vec<String> {
        let programs = programs(&spec.parse().unwrap());
        extract::simple_commands(line)
            .iter()
            .filter_map(|words| invoked(&programs, words))
            .filter_map(|(program, applet, args)| check(program, applet, args).err())
            .map(|problem| format!("{}: {}", problem.code, problem.message))
            .collect()
    }

    fn accepts(spec: &str, lines: &[&str]) {
        for line in lines {
            assert_eq!(problems(spec, line), Vec::<String>::new(), "{line}");
        }
    }

    #[test]
    fn shows_control_characters_instead_of_writing_them() {
        assert_eq!(printable("a\u{1b}[2K b\té"), "a\\u{1b}[2K b\\té");
    }

    #[test]
    fn accepts_what_the_spec_declares() {
        accepts(
            SPEC,
            &[
                "demo install node -j4 --jobs 4 --jobs=4 -vj 4 --old",
                "./bin/demo i --verbose",
                "demo -C dir --no-color db --verbose migrate --dry-run",
                "demo db migrate --log debug --dry-run",
                "demo db dump out.sql",
                // greedy up to its limit, so the word after is an argument
                "demo install --only a b c",
                "demo exec --anything after --the program",
                "dx --anything prettier --write",
                "demo with node -- node --version",
                "demo --version",
                "demo -V",
                "demo db -h",
                "demo --help install",
                "demo help db migrate",
                "demo install -- --not-a-flag",
            ],
        );
    }

    /// The parser's rules for which argument a word goes to.
    #[test]
    fn counts_arguments_as_the_parser_does() {
        let spec = r#"
name "demo"
bin "demo"
unknown_flags "error"
cmd "ask" {
    flag "-1 --one"
    flag "--limit <n>" value_optional=#true
    arg "<name>" sigil="@"
    arg "[file]"
    cmd "again"
}
cmd "copy" {
    arg "<file>..." var_max=2
}
cmd "move" {
    arg "<from>..." var_max=2 delimiter=","
    arg "<to>"
}
cmd "sh" {
    arg "[name]"
    arg "[-- command]" double_dash="required"
}
cmd "keep" {
    arg "<name>" sigil="@"
    arg "[word]..." double_dash="preserve" var_max=3
    arg "[-- command]" double_dash="required"
}
"#;
        accepts(
            spec,
            &[
                "demo keep a -- -b",
                "demo keep @me a b -- -- -c",
                "demo ask @me again",
                "demo ask @me notes.txt",
                "demo ask -1 again",
                "demo ask --limit -5",
                "demo copy a b",
                "demo copy \"$@\" a b",
                "demo move a b c",
                "demo move a,b c",
                "demo sh box -- ls",
            ],
        );
        for (line, arg) in [
            ("demo ask @me a.txt b.txt", "b.txt"),
            ("demo ask --limit -5 a.txt", "a.txt"),
            ("demo copy a b c", "c"),
            ("demo copy \"$@\" a b c", "c"),
            ("demo copy a -- -b -c", "-c"),
            ("demo move a,b c d", "d"),
            ("demo keep a -- b c", "c"),
            ("demo sh box -- ls x", "x"),
            ("demo sh -- ls x", "x"),
        ] {
            let found = problems(spec, line);
            let expected = format!("takes no argument `{arg}`");
            assert!(
                found.len() == 1 && found[0].ends_with(&expected),
                "{line}: {found:?}"
            );
        }
    }

    /// A page describes commands as well as showing ones to type, and shows output.
    #[test]
    fn accepts_notation_placeholders_and_output() {
        accepts(
            SPEC,
            &[
                "demo",
                "demo <command>",
                "demo COMMAND --anything",
                "demo [FLAGS] <SUBCOMMAND>",
                "demo $cmd --anything",
                "demo X.Y.Z",
                "demo db <subcommand> --force",
                "demo db dump … ",
                "demo db dump out.sql \"$@\"",
                "demo WARN something happened",
                "other --made-up",
            ],
        );
    }

    #[test]
    fn reports_what_the_spec_does_not_declare() {
        for (line, expected) in [
            (
                "demo instal node",
                "unknown-doc-command: `demo` has no command `instal`",
            ),
            (
                "demo db rollback",
                "unknown-doc-command: `demo db` has no command `rollback`",
            ),
            (
                "demo help db rollback",
                "unknown-doc-command: `demo db` has no command `rollback`",
            ),
            (
                "demo install --job=4",
                "unknown-doc-flag: `demo install` has no flag --job",
            ),
            (
                "demo i -jx -vq",
                "unknown-doc-flag: `demo install` has no flag -q",
            ),
            (
                "demo --jobs 4 install",
                "unknown-doc-flag: `demo` has no flag --jobs",
            ),
            (
                "demo db migrate --version",
                "unknown-doc-flag: `demo db migrate` has no flag --version",
            ),
            (
                "demo db dump --made-up=<value>",
                "unknown-doc-flag: `demo db dump` has no flag --made-up",
            ),
            (
                "demo db dump a.sql b.sql",
                "unexpected-doc-arg: `demo db dump` takes no argument `b.sql`",
            ),
            (
                "demo with node npm",
                "unexpected-doc-arg: `demo with` takes no argument `npm`",
            ),
        ] {
            assert_eq!(problems(SPEC, line), [expected], "{line}");
        }
    }

    /// The parser hands an undeclared flag on as a value unless told otherwise, so every renamed
    /// flag of a spec that is silent about it would pass.
    #[test]
    fn a_spec_that_says_nothing_about_unknown_flags_has_them_reported() {
        let spec = r#"
name "demo"
bin "demo"
cmd "build" {
    arg "[target]..."
}
cmd "run" {
    arg "<script>"
    arg "[args]..." double_dash="automatic"
}
"#;
        assert_eq!(
            problems(spec, "demo build all --fast"),
            ["unknown-doc-flag: `demo build` has no flag --fast"]
        );
        accepts(spec, &["demo run test --watch"]);
        assert_eq!(
            problems(spec, "demo run --watch test"),
            ["unknown-doc-flag: `demo run` has no flag --watch"]
        );
    }

    /// A new instance starts the arguments over, and the command stays the one it was.
    #[test]
    fn starts_over_at_a_separator() {
        let restart = r#"
name "demo"
bin "demo"
cmd "run" restart_token=":::" {
    flag "--dry-run"
    arg "<task>"
    arg "[args]..." double_dash="automatic"
    cmd "build"
}
cmd "add" {
    clause "tools" separator="," {
        flag "--dev"
        flag "--note <text>"
        arg "<tool>"
        arg "[version]"
    }
}
cmd "use" {
    clause "tools" {
        flag "--dev"
        arg "<tool>"
    }
}
cmd "put" unknown_flags="error" {
    clause "tools" {
        arg "<tool>" double_dash="automatic"
    }
}
"#;
        accepts(
            restart,
            &[
                "demo run lint --any x ::: --dry-run test --any",
                "demo run -- lint --any ::: test",
                "demo add node 24 , --dev npm 11",
                "demo add node 24 --note , npm 11",
                "demo use node --dev npm deno",
                "demo use -- \"$@\" --bad",
            ],
        );
        for (line, expected) in [
            (
                "demo run lint --any ::: --any",
                "unknown-doc-flag: `demo run` has no flag --any",
            ),
            (
                "demo use -- node --bad",
                "unknown-doc-flag: `demo use` has no flag --bad",
            ),
            (
                "demo put \"$@\" --bad",
                "unknown-doc-flag: `demo put` has no flag --bad",
            ),
            (
                "demo add node 24 x",
                "unexpected-doc-arg: `demo add` takes no argument `x`",
            ),
            // after an explicit `--`, the separator of a clause is a word like others
            (
                "demo add node -- 24 , npm",
                "unexpected-doc-arg: `demo add` takes no argument `,`",
            ),
        ] {
            assert_eq!(problems(restart, line), [expected], "{line}");
        }
    }

    #[test]
    fn knows_a_view_by_what_runs_it() {
        let spec = "bin \"demo\"\ncmd \"exec\" { arg \"<file>\"; }\n\
                    view \"x\" root=\"exec\" name=\"dev-x\" bin=\"dx\"\n";
        for name in ["x", "dx"] {
            assert_eq!(
                problems(spec, &format!("{name} a b")),
                ["unexpected-doc-arg: `dx` takes no argument `b`"]
            );
        }
        // its display name may be another program's
        assert_eq!(problems(spec, "dev-x a b"), [""; 0]);
    }

    /// How many words belong to a flag decides whether the next one is an argument.
    #[test]
    fn gives_a_flag_the_values_the_parser_does() {
        let spec = r#"
name "demo"
bin "demo"
flag "--print-schema" action="help"
cmd "build" {
    flag "-o --only <x>..." {
        arg "<x>..." var_max=2
    }
    flag "-u --until <x>..." {
        arg "<x>..." value_terminator=";"
    }
    flag "--level [n]"
    arg "<file>"
}
cmd "move" {
    arg "<from>..." value_terminator=";"
    arg "<to>"
}
"#;
        accepts(
            spec,
            &[
                "demo build --only=a b file",
                "demo build -oa b file",
                "demo build --until a b ';' file",
                "demo build --until=a b ';' file",
                "demo build --level -5 file",
                "demo move a b ';' c",
                "demo --print-schema --anything",
            ],
        );
        for line in [
            "demo build --only=a b c d",
            "demo build --until a ';' file x",
            "demo build --level -5 a b",
            "demo move a ';' b c",
            "demo build \"$HOME\" b",
        ] {
            let found = problems(spec, line);
            assert!(
                found.len() == 1 && found[0].starts_with("unexpected-doc-arg"),
                "{line}: {found:?}"
            );
        }
    }

    /// `ls`, installed as a link to a multicall program, runs its `ls` command.
    #[test]
    fn checks_the_commands_of_a_multicall_program_by_name() {
        let spec = r#"
name "demo"
bin "demo"
multicall #true
cmd "list" {
    alias "ls"
    flag "--long"
}
"#;
        accepts(spec, &["list --long", "/bin/ls --long", "demo list --long"]);
        assert_eq!(
            problems(spec, "ls --wide"),
            ["unknown-doc-flag: `demo list` has no flag --wide"]
        );
    }

    /// A word after `--` is an argument, and not a command that is looked up.
    #[test]
    fn looks_up_no_command_after_a_separator() {
        let spec = "bin \"demo\"\nexternal_subcommand #true\narg \"[file]\"\n";
        accepts(spec, &["demo build a --watch", "demo -- a", "demo $ARGS a"]);
        assert_eq!(
            problems(spec, "demo -- a b"),
            ["unexpected-doc-arg: `demo` takes no argument `b`"]
        );
    }

    /// Scripts and tasks are found when the program runs, so their names are not in the spec.
    #[test]
    fn accepts_a_word_the_program_looks_up_itself() {
        let external = "name \"demo\"\nbin \"demo\"\nexternal_subcommand #true\ncmd \"install\"\n";
        accepts(
            external,
            &["demo build --watch", "demo install", "demo help build"],
        );
        assert_eq!(
            problems(external, "demo install --made-up"),
            ["unknown-doc-flag: `demo install` has no flag --made-up"]
        );
        let default = r#"
name "demo"
bin "demo"
default_subcommand "run"
cmd "run" {
    flag "--force"
    mount run="demo tasks"
}
cmd "install"
"#;
        accepts(
            default,
            &["demo build --watch", "demo run --force build -x"],
        );
        assert_eq!(
            problems(default, "demo run --made-up build"),
            ["unknown-doc-flag: `demo run` has no flag --made-up"]
        );
        let nested = r#"
name "demo"
bin "demo"
default_subcommand "run"
arg "[tool]..." sigil="+"
cmd "run" {
    cmd "say" {
        arg "<word>"
        flag "--loud"
    }
}
cmd "build" {
    flag "--fast"
}
"#;
        accepts(
            nested,
            &[
                "demo say hello --loud",
                "demo run +node say hello",
                "demo +node say hello",
            ],
        );
        assert_eq!(
            problems(nested, "demo sing hello"),
            ["unknown-doc-command: `demo run` has no command `sing`"]
        );
        let sigil = nested.replace("default_subcommand \"run\"\n", "");
        accepts(&sigil, &["demo +node build --fast"]);
        let outranked = r#"
name "demo"
bin "demo"
default_subcommand "run"
mount run="demo tasks" overrides_default=#true
cmd "run" {
    flag "--force"
}
"#;
        accepts(outranked, &["demo build --watch", "demo help build"]);
    }
}

//! Reads the commands a Markdown page shows.
//!
//! A command is read from a shell block, a block with no language or an inline code span,
//! where a program starts: at the start of a line or after `;`, `|`, `&&` or `$(`, behind a
//! prompt, assignments, the words in `PREFIXES`, or `env` or `sudo` with their options. A
//! program that another one is handed as an argument (`xargs mycli ...`) is not read.

use std::sync::LazyLock;

use regex::Regex;

/// Fence languages whose blocks hold commands someone types, in lowercase. A block with no
/// language is read too: many pages never name one.
const SHELLS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "fish",
    "shell",
    "console",
    "shell-session",
    "shellsession",
    "powershell",
    "pwsh",
    "ps1",
    "nushell",
    "nu",
    "xonsh",
    "dockerfile",
    "yaml",
    "yml",
];

/// What a shell prints before the command someone types.
const PROMPTS: &[&str] = &["$ ", "❯ ", "% "];

/// Words that come before the command they run.
const PREFIXES: &[&str] = &[
    "$", "❯", "%", "exec", "eval", "command", "time", "RUN", "run:", "-", "if", "!", "then", "do",
    "else", "&",
];

/// Programs that run the command that follows their own options.
const WRAPPERS: &[&str] = &["env", "sudo"];

/// The options of those programs whose value is the next word.
const WRAPPER_VALUES: &[&str] = &[
    "-u", "-g", "-C", "-P", "--unset", "--chdir", "--user", "--group",
];

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Word {
    pub(super) text: String,
    /// The word starts with a quote, so it is never a command prefix or usage notation. The
    /// shell removes the quotes before the program sees the word, so `"--flag"` is still a
    /// flag. `--flag='value'` is not quoted: only its value is.
    pub(super) quoted: bool,
}

static SKIP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<!--\s*cli:\s*skip\s*-->").unwrap());

/// The fence a line opens: its character, a backtick or a tilde, and how many
/// of them the line starts with. Fewer than three are not a fence.
fn fence(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start();
    let marker = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = trimmed.len() - trimmed.trim_start_matches(marker).len();
    (len >= 3).then_some((marker, len))
}

/// Whether a line ends the block a fence opened: the same character, at least as many times.
/// Spaces after it do not count.
fn closes(line: &str, marker: char, len: usize) -> bool {
    let line = line.trim();
    line.len() >= len && line.chars().all(|c| c == marker)
}

/// Whether the text after a fence names a shell, or nothing. What follows the name, such as
/// `{1,3}` or `:line-numbers`, is for the site that renders the page.
fn is_shell(info: &str) -> bool {
    let lang = info
        .trim_start()
        .split(|c: char| c.is_whitespace() || matches!(c, '{' | '[' | ':' | ','))
        .next()
        .unwrap_or("")
        .to_lowercase();
    lang.is_empty() || SHELLS.contains(&lang.as_str())
}

fn has_prompt(line: &str) -> bool {
    let line = line.trim_start();
    PROMPTS.iter().any(|prompt| line.starts_with(prompt))
}

/// Whether the text right after a code span is the skip marker.
fn skips_span(after: &str) -> bool {
    SKIP.find(after).is_some_and(|marker| marker.start() == 0)
}

/// The commands a Markdown document shows, with their 1-based line: the program, then the
/// words after it.
pub(super) fn commands_in(markdown: &str) -> Vec<(usize, Vec<Word>)> {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut found = vec![];
    // a marker on a line of its own skips the block or heading after it
    let mut skip_next = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();
        let Some((marker, len)) = fence(line) else {
            if !trimmed.is_empty() {
                let skipped_heading = skip_next && trimmed.starts_with('#');
                skip_next = SKIP.replace(line, "").trim().is_empty();
                for span in code_spans(line) {
                    if !skipped_heading {
                        found.extend(simple_commands(span).into_iter().map(|c| (i + 1, c)));
                    }
                }
            }
            i += 1;
            continue;
        };
        let checked = is_shell(&trimmed[len..]) && !skip_next;
        skip_next = false;
        i += 1;
        // where a block shows a prompt, the lines without one are what the commands print
        let prompted = lines[i..]
            .iter()
            .take_while(|line| !closes(line, marker, len))
            .any(|line| has_prompt(line));
        // a line ending in a backslash continues on the next one
        let mut logical = String::new();
        let mut start = i;
        while i < lines.len() {
            let content = lines[i].trim_start();
            i += 1;
            if closes(content, marker, len) {
                break;
            }
            if logical.is_empty() {
                start = i;
            }
            match content.trim_end().strip_suffix('\\') {
                Some(head) => {
                    logical.push_str(head);
                    logical.push(' ');
                    continue;
                }
                None => logical.push_str(content),
            }
            if checked && (!prompted || has_prompt(&logical)) {
                found.extend(simple_commands(&logical).into_iter().map(|c| (start, c)));
            }
            logical.clear();
        }
    }
    found
}

/// The contents of the inline code spans on a line, without the skipped ones.
fn code_spans(line: &str) -> Vec<&str> {
    let mut spans = vec![];
    let mut rest = line;
    while let Some(open) = rest.find('`') {
        let after = &rest[open..];
        let ticks = after.len() - after.trim_start_matches('`').len();
        let body = &after[ticks..];
        let closing = "`".repeat(ticks);
        let Some(close) = body.find(&closing) else {
            break;
        };
        rest = &body[close + ticks..];
        if !skips_span(rest) {
            spans.push(&body[..close]);
        }
    }
    spans
}

/// Splits a shell line into its simple commands, each the program and the words after it.
/// Redirections are left out, and a comment ends the line.
pub(super) fn simple_commands(line: &str) -> Vec<Vec<Word>> {
    let mut split = Splitter::default();
    // the commands around the `$(...)` being read, innermost last
    let mut outer: Vec<Outer> = vec![];
    let mut quote: Option<char> = None;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        i += 1;
        // a command substitution holds a command of its own, also inside quotes;
        // the command around it goes on after the closing parenthesis
        if c == '$' && next == Some('(') && quote != Some('\'') {
            i += 1;
            outer.push(split.enter(quote.take()));
            continue;
        }
        if let Some(q) = quote {
            match next {
                _ if c == q => quote = None,
                Some(escaped) if c == '\\' && q == '"' => {
                    split.cur.push(escaped);
                    i += 1;
                }
                _ => split.cur.push(c),
            }
            continue;
        }
        let bare = split.cur.is_empty() && !split.quoted;
        match c {
            '\'' | '"' => {
                quote = Some(c);
                split.quoted |= split.cur.is_empty();
            }
            c if c.is_whitespace() => split.end_word(),
            // a shebang line names the command that runs the script
            '#' if bare
                && next == Some('!')
                && split.words.is_empty()
                && split.commands.is_empty() =>
            {
                i += 1;
            }
            '#' if bare => break,
            // `2>&1` and `&>` are redirections, not the end of a command
            '&' if split.cur.is_empty() && (split.redirected || next == Some('>')) => {}
            '(' if !outer.is_empty() => {
                outer.last_mut().unwrap().parens += 1;
                split.end_command();
            }
            ')' if outer.last().is_some_and(|o| o.parens > 0) => {
                outer.last_mut().unwrap().parens -= 1;
                split.end_command();
            }
            ')' if !outer.is_empty() => quote = split.leave(outer.pop().unwrap()),
            ';' | '|' | '&' | '(' | ')' | '`' => split.end_command(),
            // a pipe inside a Markdown table is written `\|`
            '\\' if next == Some('|') => {}
            // `<name>` is a placeholder and `<--flag <VALUE>>` usage notation
            '<' if bare && (next == Some('-') || is_placeholder_start(&chars[i..])) => {
                split.cur.push(c)
            }
            '>' if split.cur.contains('<') => split.cur.push(c),
            '<' | '>' if !split.quoted && split.cur.chars().all(|d| d.is_ascii_digit()) => {
                split.cur.clear();
                split.redirected = true;
            }
            _ => split.cur.push(c),
        }
    }
    // a substitution left open ends with the line
    while let Some(around) = outer.pop() {
        split.leave(around);
    }
    split.end_command();

    split
        .commands
        .into_iter()
        .filter_map(|words| {
            let mut wrapper = false;
            let mut value = false;
            let start = words.iter().position(|w| {
                let text = w.text.as_str();
                // `env -u HOME mycli ...`: the value of a wrapper's option
                if std::mem::take(&mut value) {
                    return false;
                }
                if w.quoted {
                    return true;
                }
                // `env -S mycli ...`: its options come before the command too
                if wrapper && text.starts_with('-') {
                    value = WRAPPER_VALUES.contains(&text);
                    return false;
                }
                wrapper = WRAPPERS.contains(&text.rsplit('/').next().unwrap_or(text));
                !(wrapper || PREFIXES.contains(&text) || is_assignment(text))
            })?;
            Some(words[start..].to_vec())
        })
        .collect()
}

/// The state of `simple_commands` between characters.
#[derive(Default)]
struct Splitter {
    commands: Vec<Vec<Word>>,
    words: Vec<Word>,
    cur: String,
    /// The word in `cur` starts with a quote, so it is a word even when empty.
    quoted: bool,
    /// A redirection was read: the next word is its target, not an argument.
    redirected: bool,
}

/// The command `simple_commands` sets aside while it reads a `$(...)` inside it.
struct Outer {
    words: Vec<Word>,
    cur: String,
    quoted: bool,
    redirected: bool,
    /// The quote the substitution is written inside.
    quote: Option<char>,
    /// Parentheses opened inside the substitution and not closed yet.
    parens: usize,
}

impl Splitter {
    fn end_word(&mut self) {
        let text = std::mem::take(&mut self.cur);
        let quoted = std::mem::take(&mut self.quoted);
        if !quoted && text.is_empty() {
            return;
        }
        if !std::mem::take(&mut self.redirected) {
            self.words.push(Word { text, quoted });
        }
    }

    /// Sets the command being read aside for the `$(...)` that starts here.
    fn enter(&mut self, quote: Option<char>) -> Outer {
        Outer {
            words: std::mem::take(&mut self.words),
            cur: std::mem::take(&mut self.cur),
            quoted: std::mem::take(&mut self.quoted),
            redirected: std::mem::take(&mut self.redirected),
            quote,
            parens: 0,
        }
    }

    /// Ends the `$(...)` and goes back to the command around it, where the
    /// substitution stands for a value. Returns the quote it was written inside.
    fn leave(&mut self, around: Outer) -> Option<char> {
        self.end_command();
        self.words = around.words;
        self.cur = around.cur;
        self.cur.push('…');
        self.quoted = around.quoted;
        self.redirected = around.redirected;
        around.quote
    }

    fn end_command(&mut self) {
        self.end_word();
        self.commands.push(std::mem::take(&mut self.words));
        self.redirected = false;
    }
}

/// Whether the text after a `<` reads `name>`, so the `<` opens a placeholder
/// such as `<tool>` and is not a redirection.
fn is_placeholder_start(rest: &[char]) -> bool {
    let name: Vec<&char> = rest
        .iter()
        .take_while(|c| !c.is_whitespace() && **c != '>')
        .collect();
    !name.is_empty() && rest.get(name.len()) == Some(&'>')
}

fn is_assignment(word: &str) -> bool {
    static ASSIGNMENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*=").unwrap());
    ASSIGNMENT.is_match(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words after `mycli` in each command of a line that runs it.
    fn shown(line: &str) -> Vec<String> {
        text_of(simple_commands(line))
    }

    fn text_of(commands: Vec<Vec<Word>>) -> Vec<String> {
        commands
            .iter()
            .map(|words| words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>())
            .filter(|words| words[0] == "mycli")
            .map(|words| words[1..].join(" "))
            .collect()
    }

    /// The first word after `mycli` in each command of a page, with its line.
    fn found(markdown: &str) -> Vec<(usize, String)> {
        commands_in(markdown)
            .into_iter()
            .filter(|(_, words)| words[0].text == "mycli")
            .map(|(line, words)| (line, words[1].text.clone()))
            .collect()
    }

    #[test]
    fn finds_a_program_where_a_command_starts() {
        assert_eq!(shown("$ mycli use node@24"), ["use node@24"]);
        assert_eq!(
            shown("cd app && MYCLI_ENV=ci mycli install | tee log"),
            ["install"]
        );
        assert_eq!(shown(r#"eval "$(mycli activate bash)""#), ["activate bash"]);
        assert_eq!(
            shown("mycli ls --json > tools.json # all tools"),
            ["ls --json"]
        );
        assert_eq!(
            shown("mycli use <tool>@<version>"),
            ["use <tool>@<version>"]
        );
        assert_eq!(shown("mycli run build 2>&1"), ["run build"]);
        assert_eq!(
            shown("mycli bootstrap packages export <--format <FORMAT>>"),
            ["bootstrap packages export <--format <FORMAT>>"]
        );
        assert_eq!(
            shown("env -i FOO=bar mycli ls --json && sudo env mycli doctor"),
            ["ls --json", "doctor"]
        );
        assert_eq!(
            shown("#!/usr/bin/env -S mycli exec node@24 -- node"),
            ["exec node@24 -- node"]
        );
        assert_eq!(shown("#!/bin/sh mycli ls"), [] as [&str; 0]);
        assert_eq!(
            shown("env -u HOME --chdir \"$dir\" mycli ls --json"),
            ["ls --json"]
        );
        assert_eq!(shown("sudo -E -u deploy mycli install"), ["install"]);
        // an argument of another program is not a command
        assert_eq!(shown("xargs mycli install"), [] as [&str; 0]);
        // only the target of a redirection is left out
        assert_eq!(
            shown("mycli ls >tools.txt --json 2> /dev/null --current"),
            ["ls --json --current"]
        );
        // a substitution is a command of its own and a value of the one around it
        assert_eq!(
            shown("mycli install $(mycli ls --json | (jq -r keys)) --force"),
            ["ls --json", "install … --force"]
        );
        assert_eq!(
            shown(r#"mycli x "node@$(cat .node-version)" -- node -v"#),
            ["x node@… -- node -v"]
        );
        assert_eq!(shown(r"mycli activate fish \| source"), ["activate fish"]);
        assert_eq!(shown("echo mycli install"), Vec::<String>::new());
        assert_eq!(shown("mycli"), [""]);
    }

    #[test]
    fn reads_fenced_blocks_and_inline_code() {
        let markdown = "Run `mycli install` first.\n\n```sh\nmycli use \\\n  node@24\n```\n\n\
                        ```toml\nrun = \"mycli bogus\"\n```\n\n<!-- cli: skip -->\n```sh\nmycli bogus\n```\n\
                        A message, `mycli bogus`<!-- cli: skip -->, then `mycli ls`.\n\n\
                        <!-- cli: skip -->\n\n## `mycli bogus` is printed\n\nThen `mycli doctor`.\n\n\
                        ```\nmycli prune --dry-run\n```\n";
        assert_eq!(
            found(markdown),
            [
                (1, "install".to_string()),
                (4, "use".to_string()),
                (16, "ls".to_string()),
                (22, "doctor".to_string()),
                (25, "prune".to_string())
            ]
        );
    }

    #[test]
    fn ends_a_block_at_its_own_fence() {
        // a tilde fence holding a backtick line, then a four-backtick fence
        // holding a shorter one that is followed by a space
        let markdown = "~~~sh\nmycli install\n```\nmycli ls\n~~~  \n\n\
                        ````sh\nmycli use node\n``` \nmycli doctor\n````\n\nThen `mycli prune`.\n";
        assert_eq!(
            found(markdown),
            [
                (2, "install".to_string()),
                (4, "ls".to_string()),
                (8, "use".to_string()),
                (10, "doctor".to_string()),
                (13, "prune".to_string())
            ]
        );
    }

    #[test]
    fn reads_only_the_typed_lines_of_a_block_with_a_prompt() {
        let markdown = "```console\n$ mycli ls \\\n  --json\nmycli printed this\n$ mycli prune\n```\n\n\
                        ```console\nmycli install\n```\n";
        assert_eq!(
            found(markdown),
            [
                (2, "ls".to_string()),
                (5, "prune".to_string()),
                (9, "install".to_string())
            ]
        );
    }

    #[test]
    fn reads_the_language_before_what_the_site_adds_to_it() {
        for info in [
            "sh{1,3}",
            "bash [npm]",
            "Bash",
            "sh:line-numbers",
            " zsh",
            "",
        ] {
            assert!(is_shell(info), "{info}");
        }
        for info in ["toml", "js{1}", "text"] {
            assert!(!is_shell(info), "{info}");
        }
    }
}

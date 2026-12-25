//! Reads the commands a Markdown page shows.
//!
//! A command is read from a shell block, a block with no language or an inline code span,
//! where a program starts: at the start of a line or after `;`, `|`, `&&` or `$(`, behind a
//! prompt, assignments, the words in `PREFIXES`, or `env` or `sudo` with their options. A
//! program that another one is handed as an argument (`xargs mycli ...`) is not read.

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

/// What follows the skip marker, when the text starts with one.
fn after_marker(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("<!--")?.trim_start();
    let rest = rest.strip_prefix("cli:")?.trim_start();
    rest.strip_prefix("skip")?.trim_start().strip_prefix("-->")
}

/// The fence a line opens: its character, a backtick or a tilde, and how many
/// of them the line starts with. Fewer than three are not a fence.
fn fence(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start();
    let marker = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = trimmed.len() - trimmed.trim_start_matches(marker).len();
    // ```` ```mycli ls``` ```` on one line is inline code
    let inline = marker == '`' && trimmed[len..].contains(marker);
    (len >= 3 && !inline).then_some((marker, len))
}

/// A line without up to `most` of the `>` that quote it, and how many it had.
fn unquote(line: &str, most: usize) -> (usize, &str) {
    let mut line = line.trim_start();
    let mut depth = 0;
    while depth < most
        && let Some(rest) = line.strip_prefix('>')
    {
        depth += 1;
        line = rest.trim_start();
    }
    (depth, line)
}

/// Whether a line starts a heading, a table row or a list item, which ends the paragraph
/// before it.
fn starts_block(line: &str) -> bool {
    let word = line.split(' ').next().unwrap_or(line);
    let number = word.trim_end_matches(['.', ')']);
    line.starts_with(['#', '|'])
        || matches!(word, "-" | "*" | "+")
        || (number.len() < word.len() && number.chars().all(|c| c.is_ascii_digit()))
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

/// The command after the prompt a line starts with.
fn after_prompt(line: &str) -> Option<&str> {
    let line = line.trim_start();
    // PowerShell shows the directory in it: `PS C:\Users\me> `
    if let Some((dir, command)) = line.strip_prefix("PS").and_then(|l| l.split_once("> "))
        && (dir.is_empty() || dir.starts_with(' '))
    {
        return Some(command);
    }
    PROMPTS.iter().find_map(|prompt| line.strip_prefix(prompt))
}

/// The word that ends the here-document a line starts.
fn heredoc_end(line: &str) -> Option<&str> {
    let (_, after) = line.split_once("<<")?;
    let word = after.trim_start_matches('-').split_whitespace().next()?;
    let word = word.trim_matches(['\'', '"', '\\']);
    (!word.is_empty() && !word.starts_with('<')).then_some(word)
}

/// The commands a Markdown document shows, with their 1-based line: the program, then the
/// words after it.
pub(super) fn commands_in(markdown: &str) -> Vec<(usize, Vec<Word>)> {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut found = vec![];
    let mut read = |line: usize, text: &str| {
        for command in simple_commands(text) {
            found.push((line, command));
        }
    };
    // the paragraph being read, and the line it starts on; inline code may wrap
    let mut prose = String::new();
    let mut prose_line = 0;
    // a marker on a line of its own skips the block or heading after it
    let mut skip_next = false;
    let mut i = 0;
    while i <= lines.len() {
        // past the last line, the paragraph before it ends
        let (depth, text) = unquote(lines.get(i).unwrap_or(&""), usize::MAX);
        let text = text.trim_end();
        let fence = fence(text);
        let comment = text.starts_with("<!--");
        let ends = text.is_empty() || prose.starts_with('#') || starts_block(text);
        if ends || fence.is_some() || comment {
            for (at, span) in code_spans(&prose) {
                let line = prose_line + prose[..at].matches('\n').count();
                read(line, &span.replace('\n', " "));
            }
            prose.clear();
        }
        i += 1;
        if comment {
            if after_marker(text) == Some("") {
                skip_next = true;
            } else {
                // a comment ends with the line that closes it, and the page shows none of it
                while i < lines.len() && !lines[i - 1].contains("-->") {
                    i += 1;
                }
            }
            continue;
        }
        let Some((marker, len)) = fence else {
            if !text.is_empty() && !(std::mem::take(&mut skip_next) && text.starts_with('#')) {
                if prose.is_empty() {
                    prose_line = i;
                }
                prose.push_str(text);
                prose.push('\n');
            }
            continue;
        };
        let checked = is_shell(&text[len..]) && !skip_next;
        skip_next = false;
        let first = i + 1;
        let mut block = vec![];
        while i < lines.len() {
            let (quoted, line) = unquote(lines[i], depth);
            // a quoted block also ends with the quote
            if quoted < depth {
                break;
            }
            i += 1;
            if closes(line, marker, len) {
                break;
            }
            block.push(line);
        }
        if !checked {
            continue;
        }
        // where a block shows a prompt, the lines without one are what the commands print
        let prompted = block.iter().any(|line| after_prompt(line).is_some());
        let mut n = 0;
        while n < block.len() {
            let start = first + n;
            let mut command = String::new();
            // a line ending in a backslash continues on the next one; two are an escaped one
            while n < block.len() {
                let content = block[n].trim();
                n += 1;
                let head = content.trim_end_matches('\\');
                if (content.len() - head.len()) % 2 == 0 {
                    command.push_str(content);
                    break;
                }
                command.push_str(&content[..content.len() - 1]);
                command.push(' ');
            }
            let typed = if prompted {
                after_prompt(&command)
            } else {
                Some(command.as_str())
            };
            let Some(typed) = typed else {
                continue;
            };
            read(start, typed);
            // the lines of a here-document are what a command reads
            if let Some(word) = heredoc_end(typed)
                && let Some(lines) = block[n..].iter().position(|line| line.trim() == word)
            {
                n += lines + 1;
            }
        }
    }
    found
}

/// The contents of the inline code spans of a paragraph and where they start, without the ones
/// followed by a skip marker or inside a comment.
fn code_spans(text: &str) -> Vec<(usize, &str)> {
    let mut spans = vec![];
    let mut at = 0;
    while let Some(next) = text[at..].find(['`', '<']) {
        at += next;
        let rest = &text[at..];
        if rest.starts_with('<') {
            let comment = rest.starts_with("<!--").then(|| rest.find("-->")).flatten();
            at += comment.unwrap_or(1);
            continue;
        }
        let ticks = rest.len() - rest.trim_start_matches('`').len();
        let start = at + ticks;
        // an escaped backtick opens nothing, and neither does one that is never closed
        let close = if text[..at].ends_with('\\') {
            None
        } else {
            text[start..].find(&rest[..ticks])
        };
        at = start;
        if let Some(close) = close {
            at += close + ticks;
            if after_marker(&text[at..]).is_none() {
                spans.push((start, &text[start..start + close]));
            }
        }
    }
    spans
}

/// Splits a shell line into its simple commands, each the program and the words after it.
/// Redirections are left out, and a comment ends the line.
pub(super) fn simple_commands(line: &str) -> Vec<Vec<Word>> {
    let mut split = Splitter::default();
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        i += 1;
        // a command substitution holds a command of its own, also inside double quotes;
        // the command around it goes on after its end
        if split.now.quote != Some('\'') {
            if c == '$' && next == Some('(') {
                i += 1;
                split.enter(false);
                continue;
            }
            if c == '`' {
                if split.now.backtick && split.now.quote.is_none() {
                    split.leave();
                } else {
                    split.enter(true);
                }
                continue;
            }
        }
        let now = &mut split.now;
        if let Some(q) = now.quote {
            match next {
                _ if c == q => now.quote = None,
                Some(escaped) if c == '\\' && q == '"' => {
                    now.cur.push(escaped);
                    i += 1;
                }
                _ => now.cur.push(c),
            }
            continue;
        }
        let bare = now.cur.is_empty() && !now.quoted;
        match c {
            '\'' | '"' => {
                now.quote = Some(c);
                now.quoted |= now.cur.is_empty();
            }
            c if c.is_whitespace() => now.end_word(),
            // a shebang line names the command that runs the script
            '#' if bare
                && next == Some('!')
                && now.words.is_empty()
                && split.commands.is_empty() =>
            {
                i += 1;
            }
            '#' if bare => break,
            // `2>&1` and `&>` are redirections, not the end of a command
            '&' if now.cur.is_empty() && (now.redirected || next == Some('>')) => {}
            '(' => {
                now.parens += 1;
                split.end_command();
            }
            ')' if now.parens > 0 => {
                now.parens -= 1;
                split.end_command();
            }
            ')' if !split.outer.is_empty() && !now.backtick => split.leave(),
            ';' | '|' | '&' | ')' => split.end_command(),
            // a pipe inside a Markdown table is written `\|`
            '\\' if next == Some('|') => {}
            // an escaped character has no meaning of its own; before any other one, the
            // backslash is more likely part of a Windows path
            '\\' if next.is_some_and(|c| " ;&()<>\"'`$#\\".contains(c)) => {
                now.cur.extend(next);
                i += 1;
            }
            // `<name>` is a placeholder and `<--flag <VALUE>>` usage notation
            '<' if bare && (next == Some('-') || is_placeholder_start(&chars[i..])) => {
                now.cur.push(c)
            }
            '>' if now.cur.contains('<') => now.cur.push(c),
            '<' | '>' if !now.quoted && now.cur.chars().all(|d| d.is_ascii_digit()) => {
                now.cur.clear();
                now.redirected = true;
            }
            _ => now.cur.push(c),
        }
    }
    // a substitution left open ends with the line
    while !split.outer.is_empty() {
        split.leave();
    }
    split.end_command();
    split.commands
}

/// How many words come before the program a command runs.
fn prefix_len(words: &[Word]) -> usize {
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
    });
    start.unwrap_or(words.len())
}

/// The state of `simple_commands` between characters.
#[derive(Default)]
struct Splitter {
    commands: Vec<Vec<Word>>,
    now: Reading,
    /// The commands around the substitution being read, innermost last.
    outer: Vec<Reading>,
}

/// A command being read.
#[derive(Default)]
struct Reading {
    words: Vec<Word>,
    cur: String,
    /// The word in `cur` starts with a quote, so it is a word even when empty.
    quoted: bool,
    /// The quote being read.
    quote: Option<char>,
    /// A redirection was read: the next word is its target, not an argument.
    redirected: bool,
    /// Parentheses opened and not closed yet.
    parens: usize,
    /// This is a substitution written in backticks rather than `$(...)`.
    backtick: bool,
}

impl Reading {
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
}

impl Splitter {
    /// Sets the command being read aside for the substitution that starts here.
    fn enter(&mut self, backtick: bool) {
        self.outer.push(std::mem::take(&mut self.now));
        self.now.backtick = backtick;
    }

    /// Ends the substitution and goes back to the command around it, where it stands for a
    /// value.
    fn leave(&mut self) {
        self.end_command();
        self.now = self.outer.pop().unwrap_or_default();
        self.now.cur.push('…');
    }

    fn end_command(&mut self) {
        self.now.end_word();
        self.now.redirected = false;
        let mut words = std::mem::take(&mut self.now.words);
        words.drain(..prefix_len(&words));
        if !words.is_empty() {
            self.commands.push(words);
        }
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

/// Whether a word reads `NAME=value`.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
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
    fn reads_escapes_and_backtick_substitutions() {
        assert_eq!(
            shown("mycli install `mycli ls (x)` --force"),
            ["ls", "install … --force"]
        );
        assert_eq!(shown("echo \"in `mycli root`\""), ["root"]);
        assert_eq!(
            shown(r"mycli exec a\;b \( \& c\ d C:\bin"),
            [r"exec a;b ( & c d C:\bin"]
        );
        assert_eq!(shown(r"mycli x \`y\` '`z`'"), ["x `y` `z`"]);
    }

    #[test]
    fn reads_the_lines_a_shell_would_run() {
        // an even number of backslashes is escaped ones, and a here-document is input
        let markdown = "```sh\nmycli set \\\\\nmycli ls\ncat <<'EOF' > x\nmycli bogus\nEOF\n\
                        mycli prune\necho $((1 << 2))\nmycli doctor\n```\n";
        assert_eq!(
            found(markdown),
            [
                (2, "set".to_string()),
                (3, "ls".to_string()),
                (7, "prune".to_string()),
                (9, "doctor".to_string())
            ]
        );
    }

    #[test]
    fn reads_what_the_page_renders() {
        let markdown = "> ```sh\n> mycli ls\n> ```\n\n> ```sh\n> mycli prune\n\n\
                        Run `mycli\nset x`, or \\` and `mycli get`.\n- a ` b\n- `mycli use`\n\n\
                        <!-- `mycli bogus`\n\n```sh\nmycli bogus\n```\n-->\n\
                        Not <!-- `mycli bogus` --> `mycli exec`\n```mycli root```\n\
                        # `mycli doctor` ` x\n`mycli env`\n";
        assert_eq!(
            found(markdown),
            [
                (2, "ls".to_string()),
                (6, "prune".to_string()),
                (8, "set".to_string()),
                (9, "get".to_string()),
                (11, "use".to_string()),
                (19, "exec".to_string()),
                (20, "root".to_string()),
                (21, "doctor".to_string()),
                (22, "env".to_string())
            ]
        );
    }

    #[test]
    fn reads_powershell_prompts() {
        let markdown = "```powershell\nPS C:\\Users\\me> mycli ls\nmycli printed this\n\
                        PS> mycli prune\n```\n";
        assert_eq!(
            found(markdown),
            [(2, "ls".to_string()), (4, "prune".to_string())]
        );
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

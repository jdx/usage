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

/// The fence a line opens, also after a list marker: its character, a backtick or a tilde, how
/// many of them there are, and what follows. Fewer than three are not a fence.
fn fence(line: &str) -> Option<(char, usize, &str)> {
    let trimmed = match line.split_once(' ') {
        Some((marker, item)) if is_list_marker(marker) => item.trim_start(),
        _ => line,
    };
    let marker = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = trimmed.len() - trimmed.trim_start_matches(marker).len();
    // ```` ```mycli ls``` ```` on one line is inline code
    let inline = marker == '`' && trimmed[len..].contains(marker);
    (len >= 3 && !inline).then_some((marker, len, &trimmed[len..]))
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
    line.starts_with(['#', '|']) || line.split(' ').next().is_some_and(is_list_marker)
}

fn is_list_marker(word: &str) -> bool {
    let number = word.trim_end_matches(['.', ')']);
    matches!(word, "-" | "*" | "+")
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

/// The words that end the here-documents a line starts, in order. A `<<` in quotes starts none.
fn heredoc_ends(line: &str) -> Vec<&str> {
    let mut ends = vec![];
    // the quote being read in the line itself and in each `$(` inside it, where quotes start over
    let mut quotes = vec![None];
    let mut chars = line.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let depth = quotes.len();
        let Some(quote) = quotes.last_mut() else {
            break;
        };
        match c {
            '\\' if *quote != Some('\'') => {
                chars.next();
            }
            '\'' | '"' if quote.is_none() => *quote = Some(c),
            ')' if depth > 1 && (quote.is_none() || *quote == Some(')')) => {
                quotes.pop();
            }
            _ if *quote == Some(c) => *quote = None,
            '$' if *quote != Some('\'') && chars.next_if(|(_, c)| *c == '(').is_some() => {
                quotes.push(None);
                // `$((1 << 2))` is arithmetic, which is read like a quote
                if chars.next_if(|(_, c)| *c == '(').is_some() {
                    quotes.push(Some(')'));
                }
            }
            '(' if *quote == Some(')') => quotes.push(Some(')')),
            // the rest of the line is a comment
            '#' if quote.is_none()
                && !line[..at].ends_with(|c: char| !c.is_whitespace() && !";&|()".contains(c)) =>
            {
                while chars.next_if(|(_, c)| *c != '\n').is_some() {}
            }
            '<' if quote.is_none() && chars.next_if(|(_, c)| *c == '<').is_some() => {
                ends.extend(heredoc_end(&line[at + 2..]));
            }
            _ => {}
        }
    }
    ends
}

/// The word that ends a here-document, from the text after its `<<`.
fn heredoc_end(after: &str) -> Option<&str> {
    let word = after.trim_start_matches('-').trim_start();
    let word = match word.chars().next()? {
        quote @ ('\'' | '"') => word[1..].split(quote).next()?,
        _ => word
            .trim_start_matches('\\')
            .split(|c: char| c.is_whitespace() || ";&|<>()".contains(c))
            .next()?,
    };
    (!word.is_empty()).then_some(word)
}

/// The commands a Markdown document shows, with their 1-based line: the program, then the
/// words after it.
pub(super) fn commands_in(markdown: &str) -> Vec<(usize, Vec<Word>)> {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut found = vec![];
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
                let commands = simple_commands(&span.replace('\n', " "));
                found.extend(commands.into_iter().map(|command| (line, command)));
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
        let Some((marker, len, info)) = fence else {
            if text.is_empty() || (std::mem::take(&mut skip_next) && text.starts_with('#')) {
                continue;
            }
            if prose.is_empty() {
                prose_line = i;
            }
            prose.push_str(text);
            prose.push('\n');
            continue;
        };
        let checked = is_shell(info) && !skip_next;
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
            let mut command = String::new();
            // the lines of the page that the command is on
            let mut on = vec![first + n];
            // the here-documents whose lines were passed
            let mut inputs = 0;
            while n < block.len() {
                let line = block[n].trim();
                n += 1;
                // a line ending in a backslash continues on the next one; two are an escaped one
                let head = line.trim_end_matches('\\');
                if (line.len() - head.len()) % 2 == 1 && n < block.len() {
                    command.push_str(&line[..line.len() - 1]);
                    command.push(' ');
                    continue;
                }
                command.push_str(line);
                let typed = if prompted {
                    after_prompt(&command)
                } else {
                    Some(command.as_str())
                };
                let Some(typed) = typed else {
                    break;
                };
                let read = split(typed);
                let closes = |n: usize| {
                    read.open.is_some_and(|quote| {
                        block[n..]
                            .iter()
                            .take_while(|line| !prompted || after_prompt(line).is_none())
                            .any(|line| line.contains(quote))
                    })
                };
                // the lines of a here-document are what a command reads; they come after the
                // line that closes a quote opened next to it
                if !(read.quoted && closes(n)) {
                    for word in heredoc_ends(typed).into_iter().skip(inputs) {
                        inputs += 1;
                        if let Some(lines) = block[n..].iter().position(|line| line.trim() == word)
                        {
                            n += lines + 1;
                        }
                    }
                }
                // a quote left open goes on up to the line that closes it
                if !closes(n) {
                    let commands = read.commands.into_iter();
                    found.extend(commands.map(|(line, command)| (on[line], command)));
                    break;
                }
                command.push('\n');
                on.push(first + n);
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
        let before = &text[..at];
        let backslashes = before.len() - before.trim_end_matches('\\').len();
        let close = if backslashes % 2 == 1 {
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
    let commands = split(line).commands.into_iter();
    commands.map(|(_, command)| command).collect()
}

/// What `split` reads from a command, which has several lines when a quote in it does.
struct Read {
    /// The simple commands, each with the number of line breaks before it.
    commands: Vec<(usize, Vec<Word>)>,
    /// The quote it ends inside.
    open: Option<char>,
    /// That quote is open in the innermost command, not around a substitution.
    quoted: bool,
}

fn split(line: &str) -> Read {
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
            split.line += usize::from(c == '\n');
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
                now.apostrophe = c == '\'' && now.cur.ends_with(char::is_alphanumeric);
            }
            // only a command with a quote in it has several lines
            '\n' => {
                split.line += 1;
                split.end_command();
            }
            c if c.is_whitespace() => now.end_word(),
            // a shebang line names the command that runs the script
            '#' if bare
                && next == Some('!')
                && now.words.is_empty()
                && split.line == 0
                && split.commands.is_empty() =>
            {
                i += 1;
            }
            '#' if bare => {
                while chars.get(i).is_some_and(|c| *c != '\n') {
                    i += 1;
                }
            }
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
            // `<name>` and `<date or age>` are placeholders, each a word or a part of one, and
            // `<--flag <VALUE>>` is usage notation
            '<' if placeholder_len(&chars[i..]).is_some() => {
                let end = i + placeholder_len(&chars[i..]).unwrap_or(0);
                now.cur.push(c);
                now.cur.extend(&chars[i..end]);
                i = end;
            }
            '<' if bare && next == Some('-') => {
                now.angles += 1;
                now.cur.push(c);
            }
            '>' if now.angles > 0 => {
                now.angles -= 1;
                now.cur.push(c);
            }
            '<' | '>' => {
                // in `2>file`, the number says what is redirected
                if !now.quoted && now.cur.chars().all(|d| d.is_ascii_digit()) {
                    now.cur.clear();
                }
                now.end_word();
                now.redirected = true;
            }
            _ => now.cur.push(c),
        }
    }
    let open = |reading: &Reading| reading.quote.filter(|_| !reading.apostrophe);
    let quoted = open(&split.now).is_some();
    let open = open(&split.now).or_else(|| split.outer.iter().rev().find_map(open));
    // a substitution left open ends with the line
    while !split.outer.is_empty() {
        split.leave();
    }
    split.end_command();
    Read {
        commands: split.commands,
        open,
        quoted,
    }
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
    commands: Vec<(usize, Vec<Word>)>,
    /// The line breaks read so far.
    line: usize,
    now: Reading,
    /// The commands around the substitution being read, innermost last.
    outer: Vec<Reading>,
}

/// A command being read.
#[derive(Default)]
struct Reading {
    words: Vec<Word>,
    /// The line breaks before the command.
    line: usize,
    cur: String,
    /// The word in `cur` starts with a quote, so it is a word even when empty.
    quoted: bool,
    /// The quote being read.
    quote: Option<char>,
    /// That quote is inside a word, as in `don't`, so it may not be one that gets closed.
    apostrophe: bool,
    /// A redirection was read: the next word is its target, not an argument.
    redirected: bool,
    /// Usage notation opened with `<-` and not closed yet.
    angles: usize,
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
        self.now.line = self.line;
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
        self.now.angles = 0;
        let mut words = std::mem::take(&mut self.now.words);
        words.drain(..prefix_len(&words));
        if !words.is_empty() {
            self.commands.push((self.now.line, words));
        }
        self.now.line = self.line;
    }
}

/// How much of the text after a `<` belongs to a placeholder such as `<tool>`, up to and with its
/// `>` on the same line, or nothing when the `<` is a redirection: a name of several words has no flags, and the
/// `2>` of `<in 2>log` is a redirection of its own.
fn placeholder_len(rest: &[char]) -> Option<usize> {
    let mut line = rest.iter().take_while(|c| **c != '\n');
    let end = line.position(|c| *c == '>')?;
    let name = &rest[..end];
    let named = !name.first()?.is_whitespace() && !name.last()?.is_whitespace();
    let several = name.iter().any(|c| c.is_whitespace());
    let shell = name.iter().any(|c| "<|;&$\"'`".contains(*c))
        || name.windows(2).any(|c| c[0].is_whitespace() && c[1] == '-')
        || name.last()?.is_ascii_digit() && rest.get(end + 1).is_some_and(|c| !c.is_whitespace());
    (named && !(several && shell)).then_some(end + 1)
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
    fn reads_a_quoted_argument_to_its_end() {
        let page = "```sh\nmycli dump \"first\nmycli --bogus\nlast\"\nmycli ls\n```";
        let words = ["dump", "ls"].map(String::from);
        assert_eq!(found(page), [(2, words[0].clone()), (5, words[1].clone())]);
        // the line that closes the quote can continue, and a substitution in it has its own lines
        let page = "```sh\nmycli msg=\"a\nmycli --bogus\" \\\n  end\nmycli ls\n```";
        assert_eq!(found(page).len(), 2, "{page}");
        let page = "```sh\necho \"$(\n# it's <<X\ncat <<A\nmycli bogus\nA\nmycli ls -a\n)\"\n```";
        assert_eq!(found(page), [(7, words[1].clone())]);
        assert_eq!(found("```sh\nmycli ls \\\n```"), [(2, words[1].clone())]);
        // only the first line is a shebang
        let page = "```sh\n\"$(\n#! mycli bogus\nmycli ls\n)\"\n```";
        assert_eq!(found(page), [(4, words[1].clone())]);
        // a placeholder is on one line
        let page = "```sh\necho \"$(\nsort <in\nmycli ls\nmycli ls >out\n)\"\n```";
        assert_eq!(found(page), [(4, words[1].clone()), (5, words[1].clone())]);
        // a here-document starts after the quote that is open next to it
        let page = "```sh\ncat <<A | sed '\ns/a/b/\n'\nmycli bogus\nA\nmycli ls\necho 'x'\n```";
        assert_eq!(found(page), [(7, words[1].clone())]);
        // an apostrophe opens nothing that a later line closes, and neither does a quote that
        // no line of the command closes
        for page in [
            "```\ndon't use\nmycli dump\nit's old\nmycli ls\n```",
            "```sh\necho \"\nmycli dump\nmycli ls\n```",
            "```sh\n$ echo \"\n$ mycli dump \"\"\n$ mycli ls\n```",
        ] {
            let found = found(page).into_iter().map(|(_, word)| word);
            assert_eq!(found.collect::<Vec<_>>(), words, "{page}");
        }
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
        // the text between two redirections is not a placeholder's name
        assert_eq!(shown("mycli ls <in --json a>out"), ["ls --json a"]);
        assert_eq!(shown("mycli ls <in 2>log a"), ["ls a"]);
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
        assert_eq!(
            shown(
                "mycli ls out>log --json <in x\"2\">>log --file=<name> <a b> <c|-> a>b <-- C>… d>e f"
            ),
            ["ls out --json x2 --file=<name> <a b> <c|-> a <-- C>… d f"]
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
                        mycli prune\necho $((1 << 2))\nmycli doctor\n\
                        cat <<A>x; cat\nmycli bogus\nA\ncat <<\"B C\"|cat\nmycli bogus\nB C\n\
                        mycli root\necho '<<Z' \"<<Z\"\nmycli tasks\nZ\n: $(((1) << 2)); a#b # <<C\nmycli env\n2\nC\ncat <<A <<B\nA\nmycli bogus\nB\n\
                        git commit -m \"$(cat <<'M'\nmycli bogus\nM\n)\"\nmycli up\n```\n";
        assert_eq!(
            found(markdown),
            [
                (2, "set".to_string()),
                (3, "ls".to_string()),
                (7, "prune".to_string()),
                (9, "doctor".to_string()),
                (16, "root".to_string()),
                (18, "tasks".to_string()),
                (21, "env".to_string()),
                (32, "up".to_string())
            ]
        );
    }

    #[test]
    fn reads_what_the_page_renders() {
        let markdown = "> ```sh\n> mycli ls\n> ```\n\n> ```sh\n> mycli prune\n\n\
                        Run `mycli\nset x`, or \\` and `mycli get`.\n- a ` b\n- `mycli use`\n\n\
                        <!-- `mycli bogus`\n\n```sh\nmycli bogus\n```\n-->\n\
                        Not <!-- `mycli bogus` --> `mycli exec`\n```mycli root```\n\
                        # `mycli doctor` ` x\n`mycli env`\n\
                        A \\\\`mycli up` path\n1. ```sh\n   mycli run\n   ```\n- ```toml\n  mycli bogus\n  ```\n";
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
                (22, "env".to_string()),
                (23, "up".to_string()),
                (25, "run".to_string())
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

# Linting specs and docs

`usage lint` finds mistakes that a valid spec can still have, such as a flag declared twice or a
required argument after an optional one:

```sh
usage lint mycli.usage.kdl
```

It exits `1` when it finds an error. `--warnings-as-errors` makes warnings fail too, and
`--format json` prints the findings for a script to read. See the
[reference](/cli/reference/lint) for every option.

## Check the commands your docs show

A flag that is renamed or removed often stays behind in a guide. Pass your Markdown with `--docs`
to check each command it shows against the spec:

```sh
usage lint mycli.usage.kdl --docs docs --docs README.md
```

```text
error [unknown-doc-flag] at docs/deploy.md:12: `mycli deploy` has no flag --quick, shown as `mycli deploy --quick`

Found 1 error(s), 0 warning(s)
```

`--docs` takes a file, or a directory to search for `.md`, `.mdx`, and `.markdown` files. The
search skips `node_modules`, hidden directories, and symlinks; to check a symlink, name it. Docs are
checked only when you pass `--docs`.

If your CLI prints its own spec, check the docs against the version you just built:

```sh
mycli __usage_spec__ | usage lint - --docs docs
```

### What is checked

Commands are read from fenced blocks in a shell language or with no language, and from inline code.
In a block that shows a prompt such as `$` or `PS>`, only the lines after a prompt are read. The
text of a here-document and HTML comments are not read.

| code                  | reported when                                                    |
| --------------------- | ---------------------------------------------------------------- |
| `unknown-doc-command` | the CLI has no such subcommand                                   |
| `unknown-doc-flag`    | the command does not accept the flag                             |
| `unexpected-doc-arg`  | the command takes no more arguments                              |
| `no-doc-commands`     | the docs show none of the CLI's commands, so nothing was checked |

Values, missing arguments, and placeholders such as `<file>` are not checked. A flag is reported
even when the spec does not say what happens to
[unknown flags](/spec/reference/cmd#unknown-flags), because in a page it is far more often a flag
that was renamed. Set `unknown_flags "value"` on a command that forwards them. Commands the CLI
finds when it runs, through a [mount](/spec/reference/cmd#mounting-dynamic-commands) or
`external_subcommand`, are accepted without a check.

### Skip a command

Mark a command that is wrong on purpose, or a line your program prints, with
`<!-- cli: skip -->`. On a line of its own, it skips the block or heading that follows:

````md
<!-- cli: skip -->

```sh
mycli deploy --not-a-flag
```
````

Directly after inline code, with no space between, it skips that code:

```md
`mycli deploy --not-a-flag`<!-- cli: skip --> fails with an error.
```

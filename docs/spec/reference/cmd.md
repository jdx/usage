# `cmd`

A `cmd` declares a subcommand. Nest commands inside it, then add the arguments,
flags, aliases, and help that belong to that command. Top-level arguments and
flags belong to the root; only global flags are inherited by descendants.

```kdl
// aliases
cmd "config" help="Manage the CLI config" {
  alias "cfg" "cf" "cg"  // aliases for the command
  alias "conf" hide=#true // hide alias from docs and completions
}

cmd "config" hide=#true // hide command from docs and completions
cmd "config" subcommand_required=#true // subcommand is not optional
cmd "config" subcommand_help_heading="Actions" subcommand_value_name="ACTION"
cmd "config" next_line_help=#true // put descriptions below each entry
cmd "config" flatten_help=#true // expand visible subcommands into this page
cmd "config" display_order=10 // present before commands with a greater order
cmd "config" help_heading="Configuration" // group under this heading in its parent's help
cmd "config" term_width=100 max_term_width=120
cmd "config" surface="public" available_if="supported-platform"

// these are shown under -h
cmd "config" before_help="shown before the command"
cmd "config" help="short description"
cmd "config" after_help="shown after the command"

// these are shown under --help
// all help fields can be either inline params or separate nodes like
// below for the *_long_help fields. Typically when a lot of space is needed
// it's cleaner to use separate nodes.
cmd "config" {
  before_long_help "shown before the command"
  long_help "longer description"
  after_long_help "shown after the command"

  // used directly in generated markdown docs
  before_help_md "Markdown before the command"
  help_md "A **markdown** description"
  after_help_md "Markdown after the command"
}

cmd "list" {
  example #"""
    $ mycli list
    FRUIT  COLOR
    apple  red
    banana yellow
  """# header="Basic usage"
  example #"""
    $ mycli list --json
    [
      {"FRUIT": "apple", "COLOR": "red"},
      {"FRUIT": "banana", "COLOR": "yellow"}
    ]
  """# header="JSON output"
}

cmd "lint" {
  // Prose for one help section, named by the heading it introduces.
  heading "Ignore Files" help="Patterns are matched the way `.gitignore` matches them."
  flag "--ignore-path <PATH>" help="Ignore file to read" help_heading="Ignore Files"
}
```

A `heading` node gives prose to the section a `help_heading` creates, on a flag, a positional,
or a subcommand. It is rendered on the
long help page between the heading and its entries, and under the corresponding heading in
generated Markdown and manpages; short help omits it. A title naming no declared section
renders nowhere — including the default `Flags` and `Arguments` titles, which name the
entries that asked for no section of their own.

`term_width` fixes the width used to wrap help; zero disables wrapping.
`max_term_width` caps a detected terminal width when `term_width` is unset;
zero disables that cap.

Markdown documentation prefers the `*_md` form, then long help, then short
help. Flags and arguments also accept `help_md`.

`surface` and `available_if` are descriptive contract metadata shared with flags and arguments.
Several conditions use an `available_if "first" "second"` child node. They are emitted to JSON
and documentation models without hiding or disabling the command.

Commands can also declare their stdout formats, JSON Schemas, and exit statuses. See
[Command outputs and exit codes](./output.md).

## Deprecating a command

`deprecated="use build"` on a `cmd` says the command still works and should not be used
any more, with `deprecated_warn_at` and `deprecated_remove_at` naming releases as they do
on a [flag](/spec/reference/flag#deprecated).

```kdl
cmd "compile" deprecated="use build" deprecated_remove_at="3.0.0" {
    flag "--incremental"
}
```

Selecting it is what reports it, and every deprecated command on the path reports rather
than only the last one. See [Warnings](/spec/argv#warnings).

## Mounting dynamic commands

Use `mount` when a command's children are discovered at runtime. The named command
prints KDL, which Usage merges beneath the mount point. For example, a task runner
can expose each task and its arguments through a hidden spec command:

```kdl
cmd "mount-usage-tasks" hide=#true
cmd "run" {
	mount run="mycli mount-usage-tasks"
}
```

Calling `mycli mount-usage-tasks` would emit something like this:

```kdl
cmd "task1" {
  arg "<arg1>" help="task1 arg1"
  flag "--flag1" help="task1 flag1"
}
cmd "task2" {
  arg "<arg1>" help="task2 arg1"
  flag "--flag1" help="task2 flag1"
}
```

Now when using completion with usage, if the user types `mycli run <tab><tab>`, usage will then
call `mycli mount-usage-tasks` and merge the emitted usage into the `run` command and display the
task commands as if they were statically defined in the usage spec.

One difference from a static command: the mounting spec's top-level `complete` nodes do not
reach a mounted command's arguments. If `task1`'s `<arg1>` needs completions, the emitted `cmd`
declares them itself, with a `complete "arg1"` inside it or a `complete` inside the `arg`. See
[`complete`](./complete.md#inside-an-arg).

`mount run` is executed the same way as [`complete`'s `run`](./complete.md#which-shell-runs-run):
`sh -c`, falling back to `cmd /c` on Windows when there is no `sh` on `PATH`. A mount pointing at
a shebang script therefore needs a POSIX shell to be available; one that invokes a program
directly, like `mycli mount-usage-tasks` above, works either way.

Tests and deterministic generators can opt out of process execution with
`usage::parse::Parser::with_mount_outputs`. The supplied map is keyed by the exact
`run` declaration and must contain every mount the parse reaches; a missing entry
is an error rather than permission to fall back to the host shell.

### Mounting at the top level

A `mount` also works as a top-level node, for a CLI whose _own_ commands are
discovered rather than declared — one whose subcommands come from plugins, say:

```kdl
name "mycli"
bin "mycli"
cmd "install"
mount run="mycli plugin-commands"
```

An unresolved mount can declare a display-only synopsis for generated documentation:

```kdl
cmd "run" {
    mount run="mycli tasks --usage" synopsis="[TASK] [ARGS]…"
}
```

The generated usage line includes `run [TASK] [ARGS]…` without running discovery.
This metadata does not declare arguments or change parsing or completion. Without
`synopsis`, an unresolved mount adds no placeholder. Static subcommands use
`[SUBCOMMAND]` when optional and `<SUBCOMMAND>` when `subcommand_required` is true.

Producers must require a usage release that supports mount `synopsis` before
emitting it for external consumers. Serialization preserves explicitly declared
metadata; it does not negotiate a target consumer version or silently drop it.

Resolving a mount runs a process, so when the root's mount runs depends on what is
asking for it:

| asking                          | when it runs                                                                                                                                          |
| ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| a completion, or rendering help | up front — both need the whole command list, and `mycli <tab>` has no word to go on                                                                   |
| a parse                         | only when a word matches nothing already declared, so `mycli install` costs nothing extra and only `mycli something-from-a-plugin` pays for discovery |
| a parse, for a flag             | never                                                                                                                                                 |

Declaring the commands you know about therefore keeps ordinary invocations free,
while completions still see everything.

A `default_subcommand` outranks discovery, because it already says what an unmatched
word means and costs nothing to consult. Without that, a CLI that routes unknown
words to a task runner would spawn its discovery process once per task. A mount can
ask to win anyway:

```kdl
mount run="mycli plugin-commands" overrides_default=#true
```

That setting applies to completions as much as to parses, and deliberately: a
completion offering a command that running would hand to the default subcommand
instead is worse than not offering it. So a root mount under a `default_subcommand`
contributes nothing anywhere until it asks to outrank it.

### Global flags and mounted commands

A mounted command describes a different program, so the flags of the commands it is mounted under
are not part of it. Once a mounted command is reached, `global` flags declared above it are no
longer offered in completions, and a flag the mounted command declares itself takes precedence over
a global of the same name:

```kdl
flag "-E --env <ENV>" global=#true
cmd "run" {
	mount run="mycli mount-usage-tasks"
}
```

```kdl
// emitted by the mount
cmd "task1" {
  flag "--env <name>" {
    choices "dev" "stage" "prod"
  }
}
```

`mycli run task1 --<tab>` offers only `task1`'s own flags, and `mycli run task1 --env <tab>` offers
`dev stage prod` rather than the global's `<ENV>` value. Global flags are still recognized _before_
the mounted command (`mycli --env prod run task1`), where they also propagate to the mount command
itself.

## Environment variables a command reads

A command can read an environment variable that is not any flag's value: `shell` reads `SHELL`
to pick the program it opens, and `run` reads `TOOL_HOME` to find files another tool writes. An
`env` node declares it on the command that reads it:

```kdl
cmd "shell" help="Open a shell in the worktree" {
  env "SHELL" help="The program to open" default_note="bash"
}
cmd "run" {
  env "TOOL_HOME" help="Where the tool keeps its sessions" default_note="~/.tool"
}
```

Use `flag "--x <v>" env="X"` when the variable supplies a flag's value, and a
[`config`](./config.md) property for a setting of the whole program. An `env` node is for a
variable that belongs to one command and has no flag. It can also sit at the top level of the
spec, for a variable the program as a whole reads.

The declaration is documentation only. Usage never reads the variable or applies the default;
the program does. Declaring it puts the variable in the command's markdown page under
**Environment**, in the man page, and in `usage generate json`, and it counts as declared for
[`unknown_env`](./index.md#unknown-environment-variables). `usage lint` reports one without help
text (`missing-env-help`) and one declared twice on a command (`duplicate-env`).

| Property       | Meaning                                                                        |
| -------------- | ------------------------------------------------------------------------------ |
| `help`         | One-line description.                                                          |
| `long_help`    | Longer description, used in place of `help` on the command's page.             |
| `default_note` | What the command does when the variable is unset, as prose: `bash`.            |
| `deprecated`   | Mark it deprecated, with a message or `#true`.                                 |
| `hide`         | Leave it out of generated docs. It still counts as declared for `unknown_env`. |

Like [`effect`](/spec/#command-effects), an `env` node is not inherited by subcommands: it says
what this command reads.

## Unknown flags

A flag-like token that names no flag becomes a word, offered to the positionals like
any other — because a spec often parses a command line whose flags belong to
something else. A command that owns all of its flags can refuse them instead:

```kdl
unknown_flags "error"               // for the whole CLI
cmd "exec" unknown_flags="value"    // except here, which forwards a command line
```

The nearest command that states a preference wins, then the spec, then `value`.
Unlike [`effect`](/spec/#command-effects), this is inherited: it describes how a command line is
read rather than what a command does. See
[the argv grammar](../argv.md#unrecognized-flags) for the reasoning and the cost.

## External subcommands

An unmatched word that names no subcommand can be forwarded as an external
command plus the rest of argv. This is clap's `allow_external_subcommands`, not
`unknown_flags=value`: known subcommands still win, a `default_subcommand` still
catches first, and a flag-like token on the parent is still an unknown flag.

```kdl
unknown_flags "error"
external_subcommand #true            // the whole CLI
cmd "exec" external_subcommand=#true // or one command
```

`ex git --help` forwards `git --help`. `ex --wat` is still an error. Once the
unmatched word is taken, remaining tokens — including `--help` — are not parsed
as this command's flags.

See [the argv grammar](../argv.md#external-subcommands).

## Require an argument or show help

`arg_required_else_help` makes a bare invocation request the command's short help:

```kdl
arg_required_else_help #true             // for the whole CLI
cmd "run" arg_required_else_help=#true // or one command
```

The policy observes argv belonging to the selected command. A global flag before a
subcommand does not count as that subcommand's argument, and values supplied later by an
environment variable or default do not suppress help.

## Control built-in help and version entry points

Each synthesized entry can be removed independently:

```kdl
disable_help_flag #true
disable_help_subcommand #true
disable_version_flag #true
```

The same properties are accepted on a `cmd` node. A declared flag can then relocate the
behavior with `action="help"`, `help_short`, `help_long`, `help_all`, or `version`; its ordinary `help`
text is what the help page displays.

Rust-derived generated specs write the parser-supplied help and version spellings as explicit
flags with those actions and `builtin=#true`. This keeps generated metadata complete for
documentation and other consumers while keeping built-ins out of ordinary command synopses. If
a declared flag claims one spelling, only the surviving built-in spelling is written.

## Let a subcommand satisfy parent requirements

`subcommand_negates_reqs` makes required arguments, flags, groups, and conditional
requirements on a parent optional when a child is selected:

```kdl
subcommand_negates_reqs #true
arg "<input>"
cmd "inspect"
```

`ex inspect` is valid, while bare `ex` still requires `input`. Conflicts continue to apply,
and the selected child must still satisfy its own requirements.

## Make parent arguments conflict with subcommands

`args_conflicts_with_subcommands` makes arguments on a command and its child
subcommands mutually exclusive. Once that command binds a flag or positional, a
later child name is rejected; arguments after a selected child belong to the
child as usual:

```kdl
args_conflicts_with_subcommands #true
```

## Prefer a known subcommand to a variadic value

`subcommand_precedence_over_arg` lets a known child name end a variadic flag
or positional that would otherwise consume it.

```kdl
subcommand_precedence_over_arg #true
```

## Allow a missing optional positional

`allow_missing_positional` lets a later required positional claim the last
available word while an earlier optional positional remains empty. Without the
opt-in, positional binding remains strictly left to right.

```kdl
allow_missing_positional #true
arg "[optional]"
arg "<required>"
```

## Preserve delimiters in trailing values

`dont_delimit_trailing_values` keeps a positional token whole after `--`, or once a
`double_dash="automatic"` positional begins. The same argument still applies its
`delimiter` before that boundary:

```kdl
dont_delimit_trailing_values #true
arg "<values>..." delimiter=","
```

`ex a,b -- c,d` binds `a`, `b`, and `c,d`. The policy is inherited by
subcommands, matching clap's command-wide setting.

## Repeated scalar flags

Later occurrences of a single-valued flag replace earlier ones by default. Set
`args_override_self` to false on commands that require strict duplicate checking:

```kdl
args_override_self #false
cmd "publish" args_override_self=#false
```

Repeatable, variadic, and count flags continue collecting or counting regardless of this setting.

## Restart argument parsing

`restart_token` lets one command line contain several invocations of the same
command. Encountering the token clears the positional cursor, pending flag
value, and `--` separator state before parsing the next invocation:

```kdl
cmd "run" restart_token=":::" {
  arg "<task>"
  flag "--jobs <N>"
}
```

`mycli run lint ::: test` parses `lint` and then restarts at `test`. The parser
retains the last invocation's scalar bindings. This is a command-only property;
it is not accepted as a top-level node.

For new grammars that need every invocation rather than only the last one's values,
use a repeatable [clause](./clause.md). A clause is the value-preserving successor to
`restart_token`; the two cannot be declared together on one command.

## Command-local completions

A `complete` child applies only while parsing that command. It has the same
`run`, `type`, and `descriptions` properties as a
[top-level completer](./complete.md):

```kdl
cmd "deploy" {
  arg "<environment>"
  complete "environment" run="mycli environments"
}
```

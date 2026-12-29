//! Building usage-argv's tables from a [`Spec`].
//!
//! usage-argv reads `static` tables a derive macro emits. A corpus has a spec instead, so
//! this builds the same shapes at run time — both of them: the hot parse tables a binding
//! reads, and the cold metadata everything else does. One builder rather than two, because
//! the metadata borrows the parse-table entry it describes and the two must agree about which
//! flag is which.
//!
//! The tables are leaked. They must outlive the parse and be `'static`-shaped, and a test
//! process that builds a handful of small tables and exits is the one place where leaking is
//! the simplest correct answer. Generated code has no such problem: its tables really are
//! `static`.
//!
//! This is deliberately *not* a general-purpose bridge. It exists so the corpus can ask
//! usage-argv the questions it asks usage-lib; a program wanting a parser for a spec it read
//! at run time should use usage-lib, which is built for exactly that.
//!
//! # Every literal here is exhaustive, on purpose
//!
//! Nothing below ends in `..EMPTY`, so a new field in usage-argv's model breaks this file
//! until somebody says what the spec puts there. That is the point: this is a mirror, and a
//! mirror that quietly defaults a field describes a CLI that is not the one the spec declares.
//! `Spec::usage` arrived this way — the build broke, carrying it took one line, and doing so
//! turned up a rule the two implementations disagree about that nothing had recorded.

use usage::spec::cmd::{SpecExample, SpecHeading};
use usage::{
    Framing, Spec, SpecArg, SpecChoices, SpecCommand, SpecComplete, SpecExitCode, SpecFlag,
    SpecGroup, SpecOutput,
};
use usage_argv::spec::{
    AM_ALLOW_UNKNOWN_CHOICES, AM_HIDE, AM_HIDE_DEFAULT_VALUE, AM_HIDE_ENV, AM_HIDE_LONG_HELP,
    AM_HIDE_POSSIBLE_VALUES, AM_HIDE_SHORT_HELP, AM_IGNORE_CASE, AM_REQUIRED, AdmonitionKind,
    AdmonitionMeta, ArgExtra, ArgMeta, ArgMetaTable, CM_ARGS_OVERRIDE_SELF, CM_HIDE,
    ChoiceAliasMeta, ChoiceMeta, ClauseMeta, CommandExtra, CommandMeta, DefaultIf, Effect, Example,
    ExitCodeMeta, FM_ALLOW_UNKNOWN_CHOICES, FM_BUILTIN, FM_COUNT, FM_HIDE, FM_HIDE_DEFAULT_VALUE,
    FM_HIDE_ENV, FM_HIDE_LONG_HELP, FM_HIDE_POSSIBLE_VALUES, FM_HIDE_SHORT_HELP, FM_IGNORE_CASE,
    FM_REPEATABLE, FM_REQUIRED, FM_VALUE_OPTIONAL, FlagExtra, FlagMeta, FlagMetaTable,
    Framing as ArgvFraming, GroupMeta, HeadingMeta, OutputMeta, RequiredIfEq, RequiresIf,
};
use usage_argv::{
    ARG_ALLOW_NEGATIVE_NUMBERS, ARG_HAS_DELIMITER, ARG_HAS_VAR_MAX, ARG_REQUIRED, ARG_VAR, Arg,
    ArgTable, CMD_ALLOW_MISSING_POSITIONAL, CMD_ARG_REQUIRED_ELSE_HELP,
    CMD_ARGS_CONFLICTS_WITH_SUBCOMMANDS, CMD_DEFAULT_SUBCOMMAND_FLAGS,
    CMD_DEFAULT_SUBCOMMAND_ON_EMPTY, CMD_DISABLE_HELP_FLAG, CMD_DISABLE_HELP_SUBCOMMAND,
    CMD_DISABLE_VERSION_FLAG, CMD_DONT_DELIMIT_TRAILING_VALUES, CMD_EXTERNAL_SUBCOMMAND,
    CMD_SUBCOMMAND_NEGATES_REQS, CMD_SUBCOMMAND_PRECEDENCE_OVER_ARG, CMD_VERSION, Clause, Command,
    DoubleDash, FLAG_ALLOW_HYPHEN_VALUES, FLAG_ALLOW_NEGATIVE_NUMBERS, FLAG_BOOL_VALUE,
    FLAG_GLOBAL, FLAG_HAS_DELIMITER, FLAG_HAS_VAR_MAX, FLAG_REQUIRE_EQUALS, FLAG_TAKES_VALUE,
    FLAG_VALUE_OPTIONAL, FLAG_VARIADIC, Flag, FlagTable, StrSpan, StrTableBuilder,
    UnknownFlags as ArgvUnknownFlags,
};

/// A command's two tables, built together so the metadata can borrow the parse table.
pub struct Built {
    /// What a binding reads.
    pub cmd: &'static Command<'static>,
    /// What help, completions and spec emission read.
    pub meta: &'static CommandMeta<'static>,
}

/// The spec's spelling of the setting, in the parser's terms.
pub fn convert_unknown_flags(mode: usage::UnknownFlags) -> ArgvUnknownFlags {
    match mode {
        usage::UnknownFlags::Value => ArgvUnknownFlags::Value,
        usage::UnknownFlags::Error => ArgvUnknownFlags::Error,
    }
}

/// Build leaked tables mirroring a spec command.
///
/// `root_unknown_flags` is carried through as the spec states it — `None` where a command says
/// nothing — because the parser inherits it. The root takes the spec-level setting, since that
/// is the command a spec's own property describes.
///
/// `spec_completers` are the spec's top-level `complete` nodes, which every command sees: the
/// reference looks a completer up spec-level first and only then on the command
/// (`cli/src/cli/complete_word.rs`), so they are handed down the tree in that order rather than
/// folded onto the root. fnox is the fleet's proof that this matters — its `complete "key"` is
/// written once at the top level and means the `<KEY>` argument of a dozen subcommands.
pub fn build(
    cmd: &SpecCommand,
    root_unknown_flags: Option<ArgvUnknownFlags>,
    spec_completers: &[&SpecComplete],
) -> Built {
    let unknown_flags = cmd
        .unknown_flags
        .map(convert_unknown_flags)
        .or(root_unknown_flags);
    // Spec-level first, so that the first match wins in the reference's own order of preference.
    let completers: Vec<&SpecComplete> = spec_completers
        .iter()
        .copied()
        .chain(cmd.complete.values())
        .collect();

    let mut hot_strings = StrTableBuilder::new();
    let command_flags: Vec<Flag> = cmd
        .flags
        .iter()
        .map(|f| build_flag(f, &mut hot_strings))
        .collect();
    let args: Vec<Arg> = cmd
        .args
        .iter()
        .map(|a| build_arg(a, &mut hot_strings))
        .collect();
    let clause_args: Vec<Arg> = cmd
        .clause
        .as_ref()
        .map(|clause| {
            clause
                .args
                .iter()
                .map(|a| build_arg(a, &mut hot_strings))
                .collect()
        })
        .unwrap_or_default();
    let clause_flags: Vec<Flag> = cmd
        .clause
        .as_ref()
        .map(|clause| {
            clause
                .flags
                .iter()
                .map(|f| build_flag(f, &mut hot_strings))
                .collect()
        })
        .unwrap_or_default();
    let hot_blob: &'static str = leak(&hot_strings.finish());

    let cmd_flag_table: Option<&'static FlagTable<'static>> =
        (!command_flags.is_empty()).then(|| {
            &*Box::leak(Box::new(FlagTable {
                strings: hot_blob,
                bytes: hot_blob.as_bytes(),
                flags: Box::leak(command_flags.into_boxed_slice()),
            }))
        });
    let clause_flag_table: Option<&'static FlagTable<'static>> =
        (!clause_flags.is_empty()).then(|| {
            &*Box::leak(Box::new(FlagTable {
                strings: hot_blob,
                bytes: hot_blob.as_bytes(),
                flags: Box::leak(clause_flags.into_boxed_slice()),
            }))
        });
    let cmd_arg_table: Option<&'static ArgTable<'static>> = (!args.is_empty()).then(|| {
        &*Box::leak(Box::new(ArgTable {
            strings: hot_blob,
            bytes: hot_blob.as_bytes(),
            args: Box::leak(args.into_boxed_slice()),
        }))
    });
    let clause_arg_table: Option<&'static ArgTable<'static>> =
        (!clause_args.is_empty()).then(|| {
            &*Box::leak(Box::new(ArgTable {
                strings: hot_blob,
                bytes: hot_blob.as_bytes(),
                args: Box::leak(clause_args.into_boxed_slice()),
            }))
        });

    let mut flag_tables_vec: Vec<&'static FlagTable<'static>> = Vec::new();
    if let Some(t) = cmd_flag_table {
        flag_tables_vec.push(t);
    }
    if let Some(t) = clause_flag_table {
        flag_tables_vec.push(t);
    }
    let arg_tables_vec: Vec<&'static ArgTable<'static>> = cmd_arg_table.into_iter().collect();

    let clause = cmd.clause.as_ref().map(|clause| Clause {
        key: 0,
        name: leak(&clause.name),
        separator: clause
            .separator
            .as_ref()
            .map(|separator| leak(separator).as_bytes()),
        flag_tables: clause_flag_table
            .map(|t| &*Box::leak(vec![t].into_boxed_slice()))
            .unwrap_or(&[]),
        arg_tables: clause_arg_table
            .map(|t| &*Box::leak(vec![t].into_boxed_slice()))
            .unwrap_or(&[]),
    });
    let subs: Vec<Built> = cmd
        .subcommands
        .values()
        // A subcommand states its own or says nothing; there is no spec-level setting to hand
        // it, since the root has already taken that. The completers do carry down, because the
        // reference resolves them for whichever command is being completed.
        .map(|sub| build(sub, None, spec_completers))
        .collect();

    let aliases: Vec<&'static str> = cmd
        .aliases
        .iter()
        .chain(cmd.hidden_aliases.iter())
        .map(|a| leak(a))
        .collect();

    let mut cmd_bits: u16 = 0;
    if cmd.external_subcommand {
        cmd_bits |= CMD_EXTERNAL_SUBCOMMAND;
    }
    if cmd.arg_required_else_help {
        cmd_bits |= CMD_ARG_REQUIRED_ELSE_HELP;
    }
    if cmd.subcommand_negates_reqs {
        cmd_bits |= CMD_SUBCOMMAND_NEGATES_REQS;
    }
    if cmd.args_conflicts_with_subcommands {
        cmd_bits |= CMD_ARGS_CONFLICTS_WITH_SUBCOMMANDS;
    }
    if cmd.subcommand_precedence_over_arg {
        cmd_bits |= CMD_SUBCOMMAND_PRECEDENCE_OVER_ARG;
    }
    if cmd.allow_missing_positional {
        cmd_bits |= CMD_ALLOW_MISSING_POSITIONAL;
    }
    if cmd.dont_delimit_trailing_values {
        cmd_bits |= CMD_DONT_DELIMIT_TRAILING_VALUES;
    }
    if cmd.disable_help_flag {
        cmd_bits |= CMD_DISABLE_HELP_FLAG;
    }
    if cmd.disable_help_subcommand {
        cmd_bits |= CMD_DISABLE_HELP_SUBCOMMAND;
    }
    if cmd.disable_version_flag {
        cmd_bits |= CMD_DISABLE_VERSION_FLAG;
    }

    let table: &'static Command<'static> = Box::leak(Box::new(Command {
        name: leak(&cmd.name),
        aliases: Box::leak(aliases.into_boxed_slice()),
        flag_tables: Box::leak(flag_tables_vec.into_boxed_slice()),
        arg_tables: Box::leak(arg_tables_vec.into_boxed_slice()),
        clause: clause.map(|clause| &*Box::leak(Box::new(clause))),
        subcommands: Box::leak(
            subs.iter()
                .map(|s| s.cmd)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        ),
        // Filled in by the caller for the root, which is the only place a spec declares it.
        default_subcommand: None,
        bits: cmd_bits,
        unknown_flags,
        key: 0,
    }));

    let mut meta_strings = StrTableBuilder::new();
    let cmd_flag_metas: Vec<FlagMeta<'static>> = cmd
        .flags
        .iter()
        .map(|f| flag_meta(f, &completers, &mut meta_strings))
        .collect();
    let clause_flag_metas: Vec<FlagMeta<'static>> = cmd
        .clause
        .as_ref()
        .map(|clause| {
            clause
                .flags
                .iter()
                .map(|f| flag_meta(f, &completers, &mut meta_strings))
                .collect()
        })
        .unwrap_or_default();
    let cmd_arg_metas: Vec<ArgMeta<'static>> = cmd
        .args
        .iter()
        .map(|a| arg_meta(a, &completers, &mut meta_strings))
        .collect();
    let clause_arg_metas: Vec<ArgMeta<'static>> = cmd
        .clause
        .as_ref()
        .map(|clause| {
            clause
                .args
                .iter()
                .map(|a| arg_meta(a, &completers, &mut meta_strings))
                .collect()
        })
        .unwrap_or_default();
    let meta_blob: &'static str = leak(&meta_strings.finish());

    let cmd_flag_meta_table: Option<&'static FlagMetaTable<'static>> =
        cmd_flag_table.map(|flags| {
            &*Box::leak(Box::new(FlagMetaTable {
                strings: meta_blob,
                flags,
                metas: Box::leak(cmd_flag_metas.into_boxed_slice()),
            }))
        });
    let clause_flag_meta_table: Option<&'static FlagMetaTable<'static>> =
        clause_flag_table.map(|flags| {
            &*Box::leak(Box::new(FlagMetaTable {
                strings: meta_blob,
                flags,
                metas: Box::leak(clause_flag_metas.into_boxed_slice()),
            }))
        });
    let cmd_arg_meta_table: Option<&'static ArgMetaTable<'static>> = cmd_arg_table.map(|args| {
        &*Box::leak(Box::new(ArgMetaTable {
            strings: meta_blob,
            args,
            metas: Box::leak(cmd_arg_metas.into_boxed_slice()),
        }))
    });
    let clause_arg_meta_table: Option<&'static ArgMetaTable<'static>> =
        clause_arg_table.map(|args| {
            &*Box::leak(Box::new(ArgMetaTable {
                strings: meta_blob,
                args,
                metas: Box::leak(clause_arg_metas.into_boxed_slice()),
            }))
        });

    let mut flag_meta_tables_vec: Vec<&'static FlagMetaTable<'static>> = Vec::new();
    if let Some(t) = cmd_flag_meta_table {
        flag_meta_tables_vec.push(t);
    }
    if let Some(t) = clause_flag_meta_table {
        flag_meta_tables_vec.push(t);
    }
    let arg_meta_tables_vec: Vec<&'static ArgMetaTable<'static>> =
        cmd_arg_meta_table.into_iter().collect();

    let clause_meta = cmd.clause.as_ref().map(|clause| ClauseMeta {
        name: leak(&clause.name),
        separator: clause.separator.as_ref().map(|separator| leak(separator)),
        help: opt(&clause.help),
        long_help: opt(&clause.help_long),
        canonical_selector: |_| None,
        flag_meta_tables: clause_flag_meta_table
            .map(|t| &*Box::leak(vec![t].into_boxed_slice()))
            .unwrap_or(&[]),
        arg_meta_tables: clause_arg_meta_table
            .map(|t| &*Box::leak(vec![t].into_boxed_slice()))
            .unwrap_or(&[]),
    });

    let mut meta_bits: u8 = 0;
    if cmd.hide {
        meta_bits |= CM_HIDE;
    }
    if cmd.args_override_self {
        meta_bits |= CM_ARGS_OVERRIDE_SELF;
    }

    let meta: &'static CommandMeta<'static> = Box::leak(Box::new(CommandMeta {
        cmd: table,
        about: opt(&cmd.help),
        long_about: opt(&cmd.help_long),
        bits: meta_bits,
        groups: groups(&cmd.groups),
        flag_meta_tables: Box::leak(flag_meta_tables_vec.into_boxed_slice()),
        arg_meta_tables: Box::leak(arg_meta_tables_vec.into_boxed_slice()),
        // A spec read from KDL has already had its `use` nodes resolved, so there is no seam
        // left to record: these tables come from flags, not from the struct that declared them.
        flatten_groups: &[],
        subcommands: Box::leak(
            subs.iter()
                .map(|s| s.meta)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        ),
        extra: Some(Box::leak(Box::new(CommandExtra {
            deprecated: opt(&cmd.deprecated),
            deprecated_warn_at: opt(&cmd.deprecated_warn_at),
            deprecated_remove_at: opt(&cmd.deprecated_remove_at),
            hidden_aliases: Box::leak(
                cmd.hidden_aliases
                    .iter()
                    .map(|a| leak(a))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            display_order: cmd.display_order.map(saturate_u32),
            help_heading: opt(&cmd.help_heading),
            surface: opt(&cmd.surface),
            available_if: strs(&cmd.available_if),
            effect: cmd.effect.map(effect),
            // A command carries at most one mount in the tables; a spec may list several, and the
            // first is the one the tables can hold.
            mount: cmd.mounts.first().map(|m| leak(&m.run)),
            restart_token: opt(&cmd.restart_token),
            clause: clause_meta.map(|clause| &*Box::leak(Box::new(clause))),
            subcommand_required: cmd.subcommand_required,
            subcommand_help_heading: opt(&cmd.subcommand_help_heading),
            subcommand_value_name: opt(&cmd.subcommand_value_name),
            next_line_help: cmd.next_line_help,
            flatten_help: cmd.flatten_help,
            term_width: cmd.term_width.map(saturate_u16),
            max_term_width: cmd.max_term_width.map(saturate_u16),
            before_help: opt(&cmd.before_help),
            before_long_help: opt(&cmd.before_help_long),
            after_help: opt(&cmd.after_help),
            after_long_help: opt(&cmd.after_help_long),
            examples: examples(&cmd.examples),
            headings: headings(&cmd.headings),
            outputs: outputs(&cmd.outputs),
            select: opt(&cmd.select),
            exit_codes: exit_codes(&cmd.exit_codes),
        }))),
    }));

    Built { cmd: table, meta }
}

/// The whole spec, as usage-argv's cold model of one.
///
/// A KDL spec keeps root surrounding text and examples on `Spec`, while usage-argv keeps them
/// on the root command's metadata. Fold them onto that root metadata so they remain available
/// on the root help page without leaking into subcommand pages.
pub fn build_spec(spec: &Spec) -> &'static usage_argv::spec::Spec<'static> {
    // The third thing a spec writes at the top level and hangs off `Spec` rather than off the
    // root command. Unlike the other two it is not the root's to keep: `build` hands it down to
    // every command, because that is where the reference looks for it.
    let spec_completers: Vec<&SpecComplete> = spec.complete.values().collect();
    let root = build(
        &spec.cmd,
        spec.unknown_flags.map(convert_unknown_flags),
        &spec_completers,
    );
    // Whether the parser answers `--version` here, which the derive sets on the root of a CLI
    // that declares one. It has to be on the *table*, not only on the spec: a page offers
    // `--version` where the parser accepts it, and one that offered it otherwise would be
    // describing a flag that never binds.
    let mut root_bits = root.cmd.bits;
    if spec.version.is_some() {
        root_bits |= CMD_VERSION;
    }
    if spec.default_subcommand_flags {
        root_bits |= CMD_DEFAULT_SUBCOMMAND_FLAGS;
    }
    if spec.default_subcommand_on_empty {
        root_bits |= CMD_DEFAULT_SUBCOMMAND_ON_EMPTY;
    }
    let root_cmd: &'static Command<'static> = Box::leak(Box::new(Command {
        bits: root_bits,
        default_subcommand: spec
            .default_subcommand
            .as_deref()
            .map(|name| usage_argv::find_subcommand(root.cmd.subcommands, name)),
        ..*root.cmd
    }));
    let base_extra = root.meta.extra_or_empty();
    let mut root_examples = base_extra.examples.to_vec();
    root_examples.extend(spec.examples.iter().map(example));
    let root_meta: &'static CommandMeta<'static> = Box::leak(Box::new(CommandMeta {
        cmd: root_cmd,
        extra: Some(Box::leak(Box::new(CommandExtra {
            before_help: base_extra.before_help.or(opt(&spec.before_help)),
            before_long_help: base_extra.before_long_help.or(opt(&spec.before_help_long)),
            after_help: base_extra.after_help.or(opt(&spec.after_help)),
            after_long_help: base_extra.after_long_help.or(opt(&spec.after_help_long)),
            examples: Box::leak(root_examples.into_boxed_slice()),
            // The root's own declarations, not a concatenation the way examples are: a spec's
            // `output` block and its root command's are the same node in the same place, so
            // `Spec::parse` puts them on the spec and the root `CommandMeta` is where argv
            // writes them from.
            outputs: outputs(&spec.outputs),
            select: opt(&spec.select),
            exit_codes: exit_codes(&spec.exit_codes),
            ..*base_extra
        }))),
        ..*root.meta
    }));
    Box::leak(Box::new(usage_argv::spec::Spec {
        name: leak(&spec.name),
        bin: Some(leak(&spec.bin)),
        version: opt(&spec.version),
        long_version: opt(&spec.long_version),
        author: opt(&spec.author),
        license: opt(&spec.license),
        repository: opt(&spec.repository),
        source_code_link_template: opt(&spec.source_code_link_template),
        min_usage_version: opt(&spec.min_usage_version),
        about: opt(&spec.about),
        long_about: opt(&spec.about_long),
        logo: opt(&spec.logo),
        logo_style: opt(&spec.logo_style),
        default_subcommand: opt(&spec.default_subcommand),
        default_subcommand_help: spec.default_subcommand_help,
        multicall: spec.multicall,
        views: &[],
        // An exact synopsis the spec declares, which replaces the generated line on the root's
        // page. usage-lib's manpage renderer honours it and its help renderer does not, so a
        // spec that declares one is a case the two disagree about; `render/03-sections.json`
        // records it rather than this quietly declining to carry it.
        usage: (!spec.usage.trim().is_empty()).then(|| leak(spec.usage.trim())),
        help_template: opt(&spec.help_template),
        root: root_meta,
    }))
}

fn build_flag(f: &SpecFlag, strtab: &mut StrTableBuilder) -> Flag {
    // A short flag is one byte in the table, so a non-ASCII spelling has no representation there
    // at all: the line arrives as UTF-8, where such a character is two bytes or more, and
    // whatever single byte a cast produced would match nothing anybody could type. Refusing says
    // so; `'é' as u8` would have built a table describing a flag that cannot be reached.
    let shorts: Vec<u8> = f
        .short
        .iter()
        .map(|c| {
            assert!(
                c.is_ascii(),
                "a short flag must be ASCII for usage-argv's tables, and `-{c}` is not"
            );
            *c as u8
        })
        .collect();
    let name = if f.long.first().map(String::as_str) == Some(f.name.as_str()) || f.name.is_empty() {
        StrSpan::NONE
    } else {
        strtab.push(&f.name)
    };
    let longs = strtab.push_list(&f.long);
    let shorts_span = strtab.push_bytes(&shorts);
    // usage-lib stores the negation with its dashes; the table wants the bare name.
    let negate = strtab.push_opt(f.negate.as_deref().map(|n| n.trim_start_matches('-')));
    let value_terminator = strtab.push_opt(
        f.arg
            .as_ref()
            .and_then(|arg| arg.value_terminator.as_deref()),
    );
    let default_missing = strtab.push_opt(f.default_missing.as_deref());

    let variadic = f.arg.as_ref().is_some_and(|a| a.var);
    let var_max_opt = f
        .arg
        .as_ref()
        .filter(|a| a.var)
        .and_then(|a| a.var_max)
        .map(saturate_u32);
    let delimiter_opt = f
        .arg
        .as_ref()
        .and_then(|a| a.delimiter)
        .filter(char::is_ascii)
        .map(|d| d as u8);

    let mut bits: u16 = 0;
    if f.arg.is_some() {
        bits |= FLAG_TAKES_VALUE;
    }
    if variadic {
        bits |= FLAG_VARIADIC;
    }
    if f.allow_hyphen_values() {
        bits |= FLAG_ALLOW_HYPHEN_VALUES;
    }
    if f.arg.as_ref().is_some_and(|arg| arg.allow_negative_numbers) {
        bits |= FLAG_ALLOW_NEGATIVE_NUMBERS;
    }
    if f.require_equals {
        bits |= FLAG_REQUIRE_EQUALS;
    }
    if f.value_optional {
        bits |= FLAG_VALUE_OPTIONAL;
    }
    if f.bool_value {
        bits |= FLAG_BOOL_VALUE;
    }
    if f.global {
        bits |= FLAG_GLOBAL;
    }
    if var_max_opt.is_some() {
        bits |= FLAG_HAS_VAR_MAX;
    }
    if delimiter_opt.is_some() {
        bits |= FLAG_HAS_DELIMITER;
    }

    Flag {
        key: 0,
        // Dynamic portable specs have no Rust field type to identify. They never participate
        // in derive's typed ancestor mirroring, so zero deliberately declares no contract.
        binding_key: 0,
        name,
        longs,
        shorts: shorts_span,
        negate,
        value_terminator,
        default_missing,
        var_max: var_max_opt.unwrap_or(0),
        bits,
        delimiter: delimiter_opt.unwrap_or(0),
        action: match f.action {
            usage::SpecFlagAction::Set => usage_argv::ArgAction::Set,
            usage::SpecFlagAction::Help => usage_argv::ArgAction::Help,
            usage::SpecFlagAction::HelpShort => usage_argv::ArgAction::HelpShort,
            usage::SpecFlagAction::HelpLong => usage_argv::ArgAction::HelpLong,
            usage::SpecFlagAction::HelpAll => usage_argv::ArgAction::HelpAll,
            usage::SpecFlagAction::Version => usage_argv::ArgAction::Version,
        },
    }
}

fn build_arg(a: &SpecArg, strtab: &mut StrTableBuilder) -> Arg {
    let var_max_opt = a.var_max.filter(|_| a.var).map(saturate_u32);
    let delimiter_opt = a.delimiter.filter(char::is_ascii).map(|d| d as u8);
    let mut bits: u8 = 0;
    if a.required {
        bits |= ARG_REQUIRED;
    }
    if a.var {
        bits |= ARG_VAR;
    }
    if a.allow_negative_numbers {
        bits |= ARG_ALLOW_NEGATIVE_NUMBERS;
    }
    if var_max_opt.is_some() {
        bits |= ARG_HAS_VAR_MAX;
    }
    if delimiter_opt.is_some() {
        bits |= ARG_HAS_DELIMITER;
    }
    Arg {
        key: 0,
        name: if a.name.is_empty() {
            StrSpan::NONE
        } else {
            strtab.push(&a.name)
        },
        sigil: strtab.push_opt(a.sigil.as_deref()),
        value_terminator: strtab.push_opt(a.value_terminator.as_deref()),
        var_max: var_max_opt.unwrap_or(0),
        bits,
        delimiter: delimiter_opt.unwrap_or(0),
        double_dash: double_dash(&a.double_dash),
    }
}

fn flag_meta(
    f: &SpecFlag,
    completers: &[&SpecComplete],
    strtab: &mut StrTableBuilder,
) -> FlagMeta<'static> {
    let arg = f.arg.as_ref();
    let choices = arg.and_then(|a| a.choices.as_ref());
    let mut bits: u16 = 0;
    if f.builtin {
        bits |= FM_BUILTIN;
    }
    if choices.is_some_and(|c| c.ignore_case) {
        bits |= FM_IGNORE_CASE;
    }
    if choices.is_some_and(|c| !c.strict) {
        bits |= FM_ALLOW_UNKNOWN_CHOICES;
    }
    if f.required {
        bits |= FM_REQUIRED;
    }
    // The value's own bracket bit, which is not the flag's — usage-lib renders a flag from
    // two independent `required` bits and a spec can write either without the other. Folded
    // with the value's own default the way usage-lib folds a positional's, so
    // `arg "<n>" default="4"` inside a flag reads as optional; a default declared on the
    // *flag* is a different statement and stays in `default` below.
    if arg.is_some_and(|a| !a.required || !a.default.is_empty()) {
        bits |= FM_VALUE_OPTIONAL;
    }
    if f.hide {
        bits |= FM_HIDE;
    }
    if f.hide_default_value {
        bits |= FM_HIDE_DEFAULT_VALUE;
    }
    if f.hide_env {
        bits |= FM_HIDE_ENV;
    }
    if f.hide_possible_values {
        bits |= FM_HIDE_POSSIBLE_VALUES;
    }
    if f.hide_short_help {
        bits |= FM_HIDE_SHORT_HELP;
    }
    if f.hide_long_help {
        bits |= FM_HIDE_LONG_HELP;
    }
    if f.count {
        bits |= FM_COUNT;
    }
    if f.var {
        bits |= FM_REPEATABLE;
    }

    FlagMeta {
        help: strtab.push_opt(f.help.as_deref()),
        long_help: strtab.push_opt(f.help_long.as_deref()),
        value_name: strtab.push_opt(arg.map(|a| a.name.as_str())),
        env: strtab.push_opt(f.env.as_deref()),
        default: strtab.push_list(&f.default),
        help_heading: strtab.push_opt(f.help_heading.as_deref()),
        bits,
        extra: Some(Box::leak(Box::new(FlagExtra {
            complete: NO_COMPLETER,
            hidden_shorts: bytes(&f.hidden_short_aliases),
            hidden_longs: strs(&f.hidden_aliases),
            admonitions: admonitions(&f.admonitions),
            deprecated: opt(&f.deprecated),
            deprecated_warn_at: opt(&f.deprecated_warn_at),
            deprecated_remove_at: opt(&f.deprecated_remove_at),
            value_names: arg.map_or(&[], |a| strs(&a.value_names)),
            env_fallback: strs(&f.env_fallback),
            deprecated_env: strs(&f.deprecated_env),
            choices: visible_choices(choices),
            accepted_choices: accepted_choices(choices),
            choice_aliases: choice_aliases(choices),
            choice_details: choice_details(choices),
            validate: arg.and_then(|a| a.validate.as_deref()).map(leak),
            validate_error: arg.and_then(|a| a.validate_error.as_deref()).map(leak),
            hide_env_values: f.hide_env_values,
            // The separator as declared, a `char`: the metadata is the cold model and says what
            // the spec said, where the binding table beside it holds the byte binding counts by.
            delimiter: arg.and_then(|a| a.delimiter),
            var_min: f.var_min.map(saturate_u32),
            var_max: f.var_max.map(saturate_u32),
            value_var_min: arg.and_then(|a| a.var_min).map(saturate_u32),
            value_var_max: arg.and_then(|a| a.var_max).map(saturate_u32),
            overrides: strs(&f.overrides),
            conflicts: strs(&f.conflicts),
            requires: strs(&f.requires),
            requires_if: Box::leak(
                f.requires_if
                    .iter()
                    .map(|condition| RequiresIf {
                        value: leak(&condition.value),
                        requires: leak(&condition.requires),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            default_if: Box::leak(
                f.default_if
                    .iter()
                    .map(|condition| DefaultIf {
                        selector: leak(&condition.selector),
                        when: condition.when.as_deref().map(leak),
                        value: leak(&condition.value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            exclusive: f.exclusive,
            required_if: strs(&f.required_if),
            required_if_eq: Box::leak(
                f.required_if_eq
                    .iter()
                    .map(|condition| RequiredIfEq {
                        selector: leak(&condition.selector),
                        value: leak(&condition.value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            required_if_eq_all: Box::leak(
                f.required_if_eq_all
                    .iter()
                    .map(|condition| RequiredIfEq {
                        selector: leak(&condition.selector),
                        value: leak(&condition.value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            required_unless: strs(&f.required_unless),
            required_unless_all: strs(&f.required_unless_all),
            surface: opt(&f.surface),
            available_if: strs(&f.available_if),
            display_order: f.display_order.map(saturate_u32),
            effect: f.effect.map(effect),
            complete_type: complete_type(
                completers,
                &f.name,
                arg.map(|a| a.name.as_str()),
                arg.and_then(|a| a.complete.as_ref()),
            ),
        }))),
    }
}

fn arg_meta(
    a: &SpecArg,
    completers: &[&SpecComplete],
    strtab: &mut StrTableBuilder,
) -> ArgMeta<'static> {
    let choices = a.choices.as_ref();
    let mut bits: u16 = 0;
    if a.required {
        bits |= AM_REQUIRED;
    }
    if a.hide {
        bits |= AM_HIDE;
    }
    if a.hide_default_value {
        bits |= AM_HIDE_DEFAULT_VALUE;
    }
    if a.hide_env {
        bits |= AM_HIDE_ENV;
    }
    if a.hide_possible_values {
        bits |= AM_HIDE_POSSIBLE_VALUES;
    }
    if a.hide_short_help {
        bits |= AM_HIDE_SHORT_HELP;
    }
    if a.hide_long_help {
        bits |= AM_HIDE_LONG_HELP;
    }
    if choices.is_some_and(|c| c.ignore_case) {
        bits |= AM_IGNORE_CASE;
    }
    if choices.is_some_and(|c| !c.strict) {
        bits |= AM_ALLOW_UNKNOWN_CHOICES;
    }
    ArgMeta {
        help: strtab.push_opt(a.help.as_deref()),
        long_help: strtab.push_opt(a.help_long.as_deref()),
        env: strtab.push_opt(a.env.as_deref()),
        default: strtab.push_list(&a.default),
        help_heading: strtab.push_opt(a.help_heading.as_deref()),
        bits,
        extra: Some(Box::leak(Box::new(ArgExtra {
            value_names: strs(&a.value_names),
            admonitions: admonitions(&a.admonitions),
            env_fallback: strs(&a.env_fallback),
            deprecated_env: strs(&a.deprecated_env),
            accepted_choices: accepted_choices(choices),
            choices: visible_choices(choices),
            choice_aliases: choice_aliases(choices),
            choice_details: choice_details(choices),
            validate: a.validate.as_deref().map(leak),
            validate_error: a.validate_error.as_deref().map(leak),
            display_order: a.display_order.map(saturate_u32),
            hide_env_values: a.hide_env_values,
            conflicts: strs(&a.conflicts),
            requires: strs(&a.requires),
            required_if: strs(&a.required_if),
            required_if_eq: Box::leak(
                a.required_if_eq
                    .iter()
                    .map(|condition| RequiredIfEq {
                        selector: leak(&condition.selector),
                        value: leak(&condition.value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            required_if_eq_all: Box::leak(
                a.required_if_eq_all
                    .iter()
                    .map(|condition| RequiredIfEq {
                        selector: leak(&condition.selector),
                        value: leak(&condition.value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            required_unless: strs(&a.required_unless),
            required_unless_all: strs(&a.required_unless_all),
            delimiter: a.delimiter,
            var_min: a.var_min.map(saturate_u32),
            var_max: a.var_max.map(saturate_u32),
            surface: opt(&a.surface),
            available_if: strs(&a.available_if),
            complete_type: complete_type(completers, &a.name, None, a.complete.as_ref()),
            complete: NO_COMPLETER,
        }))),
    }
}

/// A spec cannot supply one.
///
/// `Completer` is a Rust function the binary calls to answer for a value. A spec says `run=`
/// instead, which is a shell command — the two are different mechanisms, and the emitted KDL
/// turns the former into the latter rather than the other way round. Written out rather than
/// left to `EMPTY` so that the exhaustiveness this file relies on stays real.
const NO_COMPLETER: Option<usage_argv::spec::Completer> = None;

/// The built-in completion class declared for a flag or argument, if any.
///
/// `complete` nodes name the thing they complete rather than living on it, so this is a lookup,
/// and it has to key the way the reference keys or the two disagree about a spec neither is free
/// to reinterpret. Two rules come from `cli/src/cli/complete_word.rs`:
///
/// - **The key is the value's name, lowercased.** A completer for a flag is found by the name of
///   the value it takes, never by the flag's own — the reference completes a flag by handing its
///   `SpecArg` to the same code that completes a positional. The flag's name is tried only for a
///   flag that takes no value, which is the fallback `Spec::to_kdl` writes back.
/// - **The comparison ignores case.** `SpecComplete::parse` lowercases the node's name, so a
///   declared `complete "key"` is stored as `key` and matched against `<KEY>` lowercased. fnox
///   writes exactly that, and comparing the name as written found nothing for any of it.
///
/// `completers` are already in the reference's order of preference — the spec's own nodes before
/// the command's — so the first match wins. They arrive as a slice of borrows rather than the
/// `IndexMap` they come from so that this crate need not depend on `indexmap` to name the type.
/// The type of the completer for an entry. One written inside the entry's own `arg` wins, the
/// way it does in the reference (`Spec::completer`); otherwise the first named one.
fn complete_type(
    completers: &[&SpecComplete],
    name: &str,
    value_name: Option<&str>,
    inline: Option<&SpecComplete>,
) -> Option<&'static str> {
    let key = value_name.unwrap_or(name).to_lowercase();
    let found = inline
        .or_else(|| completers.iter().copied().find(|c| c.name == key))
        .and_then(|c| c.type_.as_deref());
    found.map(leak)
}

fn double_dash(mode: &usage::SpecDoubleDashChoices) -> DoubleDash {
    match mode {
        usage::SpecDoubleDashChoices::Required => DoubleDash::Required,
        usage::SpecDoubleDashChoices::Preserve => DoubleDash::Preserve,
        usage::SpecDoubleDashChoices::Automatic => DoubleDash::Automatic,
        _ => DoubleDash::Optional,
    }
}

fn effect(effect: usage::SpecCommandEffect) -> Effect {
    match effect {
        usage::SpecCommandEffect::Read => Effect::Read,
        usage::SpecCommandEffect::Write => Effect::Write,
        usage::SpecCommandEffect::Destructive => Effect::Destructive,
    }
}

fn opt(s: &Option<String>) -> Option<&'static str> {
    s.as_deref().map(leak)
}

fn strs(list: &[String]) -> &'static [&'static str] {
    Box::leak(
        list.iter()
            .map(|s| leak(s))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn admonitions(list: &[usage::SpecAdmonition]) -> &'static [AdmonitionMeta<'static>] {
    Box::leak(
        list.iter()
            .map(|block| AdmonitionMeta {
                kind: match block.kind {
                    usage::SpecAdmonitionKind::Note => AdmonitionKind::Note,
                    usage::SpecAdmonitionKind::Warning => AdmonitionKind::Warning,
                },
                text: leak(&block.text),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn bytes(list: &[char]) -> &'static [u8] {
    Box::leak(
        list.iter()
            .map(|c| {
                assert!(c.is_ascii(), "a hidden short flag alias must be ASCII");
                *c as u8
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn accepted_choices(choices: Option<&SpecChoices>) -> &'static [&'static str] {
    let Some(choices) = choices else {
        return &[];
    };
    Box::leak(
        choices
            .choices
            .iter()
            .map(|value| leak(value))
            .chain(
                choices
                    .details
                    .iter()
                    .flat_map(|choice| choice.aliases.iter())
                    .map(|alias| leak(&alias.value)),
            )
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn visible_choices(choices: Option<&SpecChoices>) -> &'static [&'static str] {
    let Some(choices) = choices else {
        return &[];
    };
    Box::leak(
        choices
            .choices
            .iter()
            .filter(|value| {
                !choices
                    .details
                    .iter()
                    .any(|choice| choice.value == value.as_str() && choice.hide)
            })
            .chain(choices.details.iter().flat_map(|choice| {
                choice
                    .aliases
                    .iter()
                    .filter(|alias| !alias.hide)
                    .map(|alias| &alias.value)
            }))
            .map(|value| leak(value))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn choice_aliases(choices: Option<&SpecChoices>) -> &'static [(&'static str, &'static str)] {
    let Some(choices) = choices else {
        return &[];
    };
    Box::leak(
        choices
            .details
            .iter()
            .flat_map(|choice| {
                choice
                    .aliases
                    .iter()
                    .map(move |alias| (leak(&choice.value), leak(&alias.value)))
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn choice_details(choices: Option<&SpecChoices>) -> &'static [ChoiceMeta<'static>] {
    let Some(choices) = choices else {
        return &[];
    };
    Box::leak(
        choices
            .details
            .iter()
            .map(|choice| ChoiceMeta {
                value: leak(&choice.value),
                help: choice.help.as_deref().map(leak),
                hide: choice.hide,
                aliases: Box::leak(
                    choice
                        .aliases
                        .iter()
                        .map(|alias| ChoiceAliasMeta {
                            value: leak(&alias.value),
                            hide: alias.hide,
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                ),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn example(e: &SpecExample) -> Example<'static> {
    Example {
        code: leak(&e.code),
        header: opt(&e.header),
        help: opt(&e.help),
    }
}

/// The command's groups, as usage-argv's cold model of them.
///
/// Selectors are leaked one at a time rather than joined: a group names flags the way every
/// other relationship does, and the metadata holds them in that form.
fn groups(list: &[SpecGroup]) -> &'static [GroupMeta<'static>] {
    Box::leak(
        list.iter()
            .map(|g| GroupMeta {
                name: leak(&g.name),
                members: Box::leak(
                    g.members
                        .iter()
                        .map(|m| leak(m))
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                ),
                required: g.required,
                multiple: g.multiple,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

/// The command's outputs, as usage-argv's cold model of them.
///
/// The schema goes into `schema` rather than `schema_fn`: this direction starts from a
/// `String` that already exists, and a function pointer cannot be manufactured from one at
/// runtime. `schema_fn` is the derive's half, where the schema is a call on a Rust type.
fn outputs(list: &[SpecOutput]) -> &'static [OutputMeta<'static>] {
    Box::leak(
        list.iter()
            .map(|o| OutputMeta {
                name: leak(&o.name),
                media_type: opt(&o.media_type),
                framing: match o.framing {
                    Framing::Text => ArgvFraming::Text,
                    Framing::Json => ArgvFraming::Json,
                    Framing::Jsonl => ArgvFraming::Jsonl,
                },
                help: opt(&o.help),
                default: o.default,
                hide: o.hide,
                select: opt(&o.select),
                schema: opt(&o.schema),
                schema_fn: None,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn exit_codes(list: &[SpecExitCode]) -> &'static [ExitCodeMeta<'static>] {
    Box::leak(
        list.iter()
            .map(|e| ExitCodeMeta {
                code: e.code,
                help: leak(&e.help),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn headings(list: &[SpecHeading]) -> &'static [HeadingMeta<'static>] {
    Box::leak(
        list.iter()
            .map(|heading| HeadingMeta {
                title: leak(&heading.title),
                help: leak(&heading.help),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

fn examples(list: &[SpecExample]) -> &'static [Example<'static>] {
    Box::leak(
        list.iter()
            .map(example)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

/// A count or position from the spec, in the `u32` the tables hold it in.
///
/// Saturating rather than truncating: `4294967296 as u32` is zero, which would read as "stop
/// at once" rather than "no real limit", and would move a far-last `display_order` to the front.
fn saturate_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// A terminal width from the spec, in the `u16` the tables hold it in. Saturating for the
/// reason given on [`saturate_u32`]; zero keeps meaning "unlimited".
fn saturate_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

pub fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fields no page shows, which is why they need a test of their own.
    ///
    /// `corpus/render` catches a dropped field by the difference it makes to a rendered page,
    /// which is most of them and was how the missing examples surfaced. These two make no
    /// difference to any page — they are read by completions and by spec emission — so nothing
    /// would have noticed them going missing, and `min_usage_version` had.
    #[test]
    fn the_fields_that_do_not_reach_a_page_are_carried_too() {
        let spec: Spec = "name \"ex\"\nbin \"ex\"\nmin_usage_version \"2.1.0\"\n\
             flag \"--out <FILE>\"\narg \"<dir>\"\n\
             complete \"file\" type=\"path\"\ncomplete \"dir\" type=\"dir\"\n"
            .parse()
            .expect("valid spec");
        let built = build_spec(&spec);

        assert_eq!(built.min_usage_version, Some("2.1.0"));
        assert_eq!(built.root.flag_at(0).unwrap().complete_type(), Some("path"));
        assert_eq!(built.root.arg_at(0).unwrap().complete_type(), Some("dir"));
        // A Rust completer is a function the binary calls, which a spec's `run=` is not — so
        // this stays `None` however a spec is written, and says so rather than defaulting.
        assert!(built.root.flag_at(0).unwrap().complete().is_none());
    }

    #[test]
    fn rich_choices_separate_visible_and_accepted_values() {
        let spec: Spec = "name \"ex\"\nbin \"ex\"\n\
             flag \"--mode <MODE>\" {\n  arg \"<MODE>\" {\n    choices {\n\
               choice \"shown\" {\n      alias \"short\"\n      alias \"secret-short\" hide=#true\n    }\n\
               choice \"secret\" hide=#true\n    }\n  }\n}\n\
             "
            .parse()
            .expect("valid spec");
        let built = build_spec(&spec);

        assert_eq!(
            built.root.flag_at(0).unwrap().choices(),
            &["shown", "short"]
        );
        assert_eq!(
            built.root.flag_at(0).unwrap().accepted_choices(),
            &["shown", "secret", "short", "secret-short"]
        );
        let emitted: Spec = built.to_kdl().parse().expect("emitted choices stay valid");
        let choices = emitted.cmd.flags[0]
            .arg
            .as_ref()
            .and_then(|arg| arg.choices.as_ref())
            .expect("flag choices");
        assert_eq!(choices.values(), vec!["shown", "short"]);
        assert_eq!(choices.choices, ["shown", "secret"]);
        assert_eq!(choices.details[0].aliases[0].value, "short");
        assert!(!choices.details[0].aliases[0].hide);
        assert_eq!(choices.details[0].aliases[1].value, "secret-short");
        assert!(choices.details[0].aliases[1].hide);
        assert!(choices.details[1].hide);
    }

    /// A completer is keyed by the *value's* name, lowercased, on whichever command asks.
    ///
    /// All three parts are the reference's, and getting any of them wrong resolves nothing for
    /// fnox, whose `complete "key"` is written once at the top level and means the `<KEY>` of a
    /// subcommand. Written as a unit test because `complete_type` reaches no page: the rendering
    /// corpus catches a dropped field by the difference it makes to rendered text, and this
    /// field makes none.
    #[test]
    fn a_completer_is_keyed_the_way_the_reference_keys_it() {
        let spec: Spec = "name \"ex\"\nbin \"ex\"\n\
             flag \"--out <FILE>\"\n\
             cmd \"get\" {\n  arg \"<KEY>\"\n  flag \"--to <DEST>\"\n}\n\
             complete \"key\" type=\"file\"\ncomplete \"file\" type=\"path\"\n\
             complete \"out\" type=\"dir\"\n"
            .parse()
            .expect("valid spec");
        let built = build_spec(&spec);
        let get = built.root.subcommands[0];

        // The value's name, not the flag's: the reference completes a flag by handing its value
        // to the code that completes a positional, so `complete "out"` answers for nothing.
        assert_eq!(built.root.flag_at(0).unwrap().complete_type(), Some("path"));
        // `<KEY>` against a node stored as `key`, on a subcommand, from the top level.
        assert_eq!(get.arg_at(0).unwrap().complete_type(), Some("file"));
        // And nothing invented for a value no node names.
        assert_eq!(get.flag_at(0).unwrap().complete_type(), None);
    }

    /// The spec's own nodes are consulted before the command's, which is the reference's order
    /// (`cli/src/cli/complete_word.rs`) and not the intuitive one.
    #[test]
    fn a_spec_level_completer_wins_over_a_commands_own() {
        let spec: Spec = "name \"ex\"\nbin \"ex\"\n\
             cmd \"get\" {\n  arg \"<KEY>\"\n  complete \"key\" type=\"dir\"\n}\n\
             complete \"key\" type=\"file\"\n"
            .parse()
            .expect("valid spec");
        let built = build_spec(&spec);
        assert_eq!(
            built.root.subcommands[0].arg_at(0).unwrap().complete_type(),
            Some("file")
        );
    }

    /// usage-argv holds a short flag as one byte, so a spec declaring one it cannot hold is
    /// refused rather than mirrored into a table describing a flag nobody can type.
    #[test]
    #[should_panic(expected = "a short flag must be ASCII")]
    fn a_non_ascii_short_flag_is_refused_rather_than_truncated() {
        let spec: Spec = "name \"ex\"\nbin \"ex\"\nflag \"-é --etage\"\n"
            .parse()
            .expect("valid spec");
        build_spec(&spec);
    }

    /// A spec's integers are parsed as `usize`, so a value past what the tables' `u32` and
    /// `u16` hold is reachable. It saturates: `4294967296 as u32` is zero, which would read as
    /// "no values allowed" and move a far-last `display_order` to the front.
    #[cfg(target_pointer_width = "64")]
    #[test]
    fn oversized_counts_and_widths_saturate_rather_than_wrap() {
        let spec: Spec = "name \"ex\"\nbin \"ex\"\n\
             flag \"--ordered\" display_order=4294967296\n\
             flag \"--repeated <X>\" var=#true var_max=4294967296\n\
             flag \"--spread <X>\" {\n  arg \"<X>\" var=#true var_max=4294967296\n}\n\
             arg \"<rest>...\" var_max=4294967296\n\
             cmd \"sub\" display_order=4294967296 term_width=70000 max_term_width=65536\n"
            .parse()
            .expect("valid spec");
        let built = build_spec(&spec);
        let root = built.root;

        assert_eq!(root.flag_at(0).unwrap().display_order(), Some(u32::MAX));
        assert_eq!(root.flag_at(1).unwrap().var_max(), Some(u32::MAX));
        assert_eq!(root.flag_at(2).unwrap().value_var_max(), Some(u32::MAX));
        assert_eq!(root.flag_at(2).unwrap().flag().var_max(), Some(u32::MAX));
        assert_eq!(root.arg_at(0).unwrap().var_max(), Some(u32::MAX));
        let sub = &root.subcommands[0];
        assert_eq!(sub.display_order(), Some(u32::MAX));
        assert_eq!(sub.term_width(), Some(u16::MAX));
        assert_eq!(sub.max_term_width(), Some(u16::MAX));
    }
}

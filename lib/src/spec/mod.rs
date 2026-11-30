pub mod admonition;
pub mod arg;
pub mod builder;
pub mod choices;
pub mod clause;
pub mod cmd;
pub mod complete;
pub mod config;
pub mod config_type;
mod context;
pub mod data_types;
pub mod effect;
pub mod env;
pub mod exit_code;
pub mod flag;
pub mod flagset;
pub mod group;
pub mod helpers;
pub mod mount;
pub mod output;
pub mod unknown_env;
pub mod unknown_flags;
pub mod view;

use crate::kdl;
use indexmap::IndexMap;
use kdl::{KdlDocument, KdlEntry, KdlNode};
use log::{debug, warn};
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::iter::once;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::LazyLock;

use crate::error::UsageErr;
use crate::spec::cmd::{SpecCommand, SpecExample, SpecHeading};
use crate::spec::config::SpecConfig;
use crate::spec::context::ParsingContext;
use crate::spec::exit_code::SpecExitCode;
use crate::spec::flagset::{SpecFlagSet, SpecUse};
use crate::spec::helpers::{NodeHelper, string_entry};
use crate::spec::output::SpecOutput;
use crate::{SpecArg, SpecComplete, SpecFlag};
use view::SpecView;

#[derive(Debug, Default, Clone, Serialize)]
#[non_exhaustive]
pub struct Spec {
    pub name: String,
    pub bin: String,
    pub cmd: SpecCommand,
    pub config: SpecConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_version: Option<String>,
    pub usage: String,
    pub complete: IndexMap<String, SpecComplete>,
    /// Named executable surfaces promoted from commands in this canonical spec.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub views: IndexMap<String, SpecView>,
    /// Reusable flag declarations, by name.
    ///
    /// Not serialized, and not re-emitted: a `use` is resolved while the file is read, so by
    /// the time anything reads this spec the flags are on the commands that use them and these
    /// entries only record where they came from.
    #[serde(skip)]
    pub flagsets: IndexMap<String, SpecFlagSet>,
    /// Every file this spec was read from: its own path, each `include`, and external output
    /// schema files, recursively.
    ///
    /// What a build script has to watch. A generator that watches only the file it was pointed at
    /// rebuilds nothing when an included KDL or JSON schema changes.
    ///
    /// Not serialized: it is where the spec came from rather than part of what it says, and `usage g
    /// json` describes the latter.
    #[serde(skip)]
    pub sources: Vec<PathBuf>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_code_link_template: Option<String>,
    /// Where the CLI's source lives, e.g. `https://github.com/jdx/mise`.
    ///
    /// Distinct from [`Self::source_code_link_template`], which is a per-command
    /// deep link with a `{{path}}` placeholder and is only usable for building
    /// "view source" links in generated docs. Scraping a repository out of it
    /// works for one forge and one URL layout and fails everywhere else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about_long: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about_md: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// Art printed on the program's own help page, as the author wrote it.
    ///
    /// Where it lands is decided by how wide the terminal is, not by the spec: beside the page
    /// when there is room for it there, above the page when there is not, and not at all on a
    /// terminal too narrow for even that. See `crate::docs::logo`.
    ///
    /// The root page only. A logo is what a program is, and reprinting it on forty subcommand
    /// pages would make it furniture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    /// How [`Self::logo`] is coloured, from the `help_template` style vocabulary.
    ///
    /// One specification for the whole logo, `+`-combined as everywhere else —
    /// `style="cyan+bold"`. Art that wants more colours than that carries its own escapes,
    /// which a plain page strips like any other authored escape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_style: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_help: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_help: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_help_long: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_help_long: Option<String>,
    /// How every page in this CLI is laid out, as named sections.
    ///
    /// One template for the whole tree, holding the pre-rendered sections an author may reorder,
    /// omit, wrap or colour. Nothing else is substituted: the closed section and style
    /// vocabularies let an interpreter, a compiled parser and generated Go agree without
    /// exposing the metadata behind a section.
    ///
    /// A placeholder naming no section is refused when the spec is read, so a page is never
    /// rendered from a template one of whose sections cannot be filled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_template: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_help: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usage_version: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<SpecExample>,
    /// CLI-wide outputs, inherited by every command that does not say otherwise.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<SpecOutput>,
    /// The CLI-wide flag whose value picks among [`Self::outputs`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<String>,
    /// CLI-wide exit codes, refined per command rather than replaced.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exit_codes: Vec<SpecExitCode>,
    /// Default subcommand to use when first non-flag argument is not a known subcommand.
    /// This enables "naked" command syntax like `mise foo` instead of `mise run foo`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_subcommand: Option<String>,
    /// Opt in to routing flags of the default command before its first positional.
    #[serde(skip_serializing_if = "is_false")]
    pub default_subcommand_flags: bool,
    #[serde(skip)]
    pub default_subcommand_flags_set: bool,
    /// Opt in to selecting the default subcommand for empty successful input.
    #[serde(skip_serializing_if = "is_false")]
    pub default_subcommand_on_empty: bool,
    #[serde(skip)]
    pub default_subcommand_on_empty_set: bool,
    /// Opt in to appending the default command's help page after the root page.
    #[serde(skip_serializing_if = "is_false")]
    pub default_subcommand_help: bool,
    #[serde(skip)]
    pub default_subcommand_help_set: bool,
    /// Whether argv[0]'s basename selects a subcommand (busybox-style applets).
    ///
    /// clap's `multicall`. The dispatcher names ([`Self::name`] and [`Self::bin`])
    /// are skipped; any other basename is parsed as the first word, so a symlink
    /// `ls -> busybox` runs the `ls` applet. Path components and a trailing `.exe`
    /// are stripped.
    #[serde(default, skip_serializing_if = "is_false")]
    pub multicall: bool,
    /// Whether the source explicitly declared [`Self::multicall`].
    ///
    /// This distinguishes an omitted node from `multicall #false` while includes
    /// are merged. It is parsing bookkeeping rather than part of the JSON model.
    #[doc(hidden)]
    #[serde(skip)]
    pub multicall_set: bool,
    /// What to do with a flag-like token that names no declared flag, for the whole
    /// CLI. A command may override it; see [`SpecCommand::unknown_flags`].
    pub unknown_flags: Option<crate::spec::unknown_flags::UnknownFlags>,
    /// Refuse environment variables under a prefix that nothing in the spec declares. See
    /// [`SpecUnknownEnv`](crate::spec::unknown_env::SpecUnknownEnv).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown_env: Option<crate::spec::unknown_env::SpecUnknownEnv>,
}

impl Spec {
    /// Recompute everything a command's position in this tree decides, after building one by
    /// hand: each command's path, its usage line, and the memoized subcommand lookup.
    ///
    /// A `SpecCommand` inserted into `subcommands` carries the path it had wherever it came
    /// from — a spec of its own, most likely, where it was the root and its path was empty. Its
    /// help page would say so. So would its parent's, which gains a `<SUBCOMMAND>` placeholder
    /// the first time it acquires a child. Call this after grafting, and the tree is
    /// indistinguishable from one that declared the same commands in KDL.
    ///
    /// The alternative — writing the tree out and parsing it back, which is how this was reached
    /// before — costs a KDL round trip of the whole spec. For a large one that is a quarter of a
    /// second to fix up strings.
    pub fn restamp(&mut self) {
        restamp_paths(&mut self.cmd, &[], true);
    }

    /// Resolve every mount from supplied command outputs without spawning processes.
    ///
    /// This is intended for deterministic generators and conformance harnesses. The
    /// map is keyed by each mount's exact `run` declaration. Missing entries are an
    /// error, so injecting a partial view cannot silently execute the remainder.
    pub fn resolve_mount_outputs(
        &mut self,
        outputs: &HashMap<String, String>,
    ) -> Result<(), UsageErr> {
        self.resolve_mount_outputs_at_root(outputs, true)
    }

    pub(crate) fn resolve_mount_outputs_at_root(
        &mut self,
        outputs: &HashMap<String, String>,
        apply_default_subcommand: bool,
    ) -> Result<(), UsageErr> {
        fn resolve(
            cmd: &mut SpecCommand,
            outputs: &HashMap<String, String>,
            skip_mounts: bool,
        ) -> Result<(), UsageErr> {
            if !skip_mounts && !cmd.mounts.is_empty() {
                cmd.mount(&[], Some(outputs))?;
                cmd.mounts.clear();
            }
            for subcommand in cmd.subcommands.values_mut() {
                resolve(subcommand, outputs, false)?;
            }
            Ok(())
        }

        let default_outranks_root_mounts = apply_default_subcommand
            && self.default_subcommand.is_some()
            && !self.cmd.mounts.iter().any(|mount| mount.overrides_default);
        resolve(&mut self.cmd, outputs, default_outranks_root_mounts)?;
        self.restamp();
        self.cmd
            .validate_clause_flag_spellings()
            .map_err(UsageErr::InvalidSpec)
    }

    /// Parse a spec from a file.
    ///
    /// Automatically detects whether the file is:
    /// - A `.kdl` or `.usage.kdl` file containing a raw spec
    /// - A script file with embedded `#USAGE` comments
    ///
    /// If `bin` is not specified in the spec, it defaults to the filename.
    #[must_use = "parsing result should be used"]
    pub fn parse_file(file: &Path) -> Result<Spec, UsageErr> {
        Self::parse_file_with_metadata_inference(file, true, true)
    }

    fn parse_file_with_metadata_inference(
        file: &Path,
        infer_metadata_from_filename: bool,
        resolve_outputs: bool,
    ) -> Result<Spec, UsageErr> {
        Self::parse_file_with_metadata_inference_and_env(
            file,
            infer_metadata_from_filename,
            resolve_outputs,
            None,
        )
    }

    fn parse_file_with_metadata_inference_and_env(
        file: &Path,
        infer_metadata_from_filename: bool,
        resolve_outputs: bool,
        include_env: Option<&HashMap<String, String>>,
    ) -> Result<Spec, UsageErr> {
        let spec = split_script(file)?;
        let mut ctx = ParsingContext::new(file, &spec);
        if let Some(env) = include_env {
            ctx = ctx.with_include_env(env);
        }
        let mut schema = Self::parse_with_output_resolution(&ctx, &spec, resolve_outputs)?;
        if infer_metadata_from_filename && schema.bin.is_empty() {
            schema.bin = file
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| UsageErr::InvalidPath(file.display().to_string()))?
                .to_string();
        }
        if schema.name.is_empty() {
            schema.name.clone_from(&schema.bin);
        }
        Ok(schema)
    }
    /// Parse a spec from a script file's embedded USAGE comments.
    ///
    /// Extracts the spec from comment lines marked with `#USAGE`, `//USAGE`,
    /// `::USAGE`, or their `[USAGE]` variants.
    /// If `bin` is not specified in the spec, it defaults to the filename.
    #[must_use = "parsing result should be used"]
    pub fn parse_script(file: &Path) -> Result<Spec, UsageErr> {
        let mut spec = Self::parse_script_with_path(&read_to_string(file)?, file)?;
        if spec.bin.is_empty() {
            spec.bin = file
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| UsageErr::InvalidPath(file.display().to_string()))?
                .to_string();
        }
        if spec.name.is_empty() {
            spec.name.clone_from(&spec.bin);
        }
        Ok(spec)
    }

    /// Parse a spec from a script string's embedded USAGE comments.
    ///
    /// Extracts the spec from comment lines marked with `#USAGE`, `//USAGE`,
    /// `::USAGE`, or their `[USAGE]` variants. Unlike [`Self::parse_script`],
    /// this function cannot infer `bin` or `name` from a filename. Relative
    /// `include` paths are rejected because there is no source path to resolve
    /// them against; absolute `include` paths remain supported.
    #[must_use = "parsing result should be used"]
    pub fn parse_script_str(input: &str) -> Result<Spec, UsageErr> {
        Self::parse_script_with_path(input, Path::new(""))
    }

    /// Parse spec text that came from `file`, without reading the file itself.
    ///
    /// For a caller that already holds the spec — because it extracted the spec lines from a
    /// larger file, or rendered them from a template — but knows which file they came from.
    /// The path is what relative `include` paths resolve against, and what diagnostics name,
    /// so the same text parsed through [`FromStr`] differs from this only in that its
    /// includes have nothing to be relative to.
    #[must_use = "parsing result should be used"]
    pub fn parse_str_with_path(input: &str, file: &Path) -> Result<Spec, UsageErr> {
        Self::parse(&ParsingContext::new(file, input), input)
    }

    /// Parse spec text from `file`, expanding environment variables in `include` paths.
    ///
    /// Expansion is deliberately limited to an `include` node's `file` property. It accepts
    /// `$NAME`, `${NAME}`, and `$$`; an undefined variable is an error. Other spec strings are
    /// left byte-for-byte unchanged. Included files inherit the same environment for nested
    /// includes.
    #[must_use = "parsing result should be used"]
    pub fn parse_str_with_path_and_env(
        input: &str,
        file: &Path,
        env: &HashMap<String, String>,
    ) -> Result<Spec, UsageErr> {
        let ctx = ParsingContext::new(file, input).with_include_env(env);
        Self::parse(&ctx, input)
    }

    fn parse_script_with_path(input: &str, file: &Path) -> Result<Spec, UsageErr> {
        let raw = extract_usage_from_comments(input);
        let ctx = ParsingContext::new(file, &raw);
        Self::parse(&ctx, &raw)
    }

    #[deprecated]
    pub fn parse_spec(input: &str) -> Result<Spec, UsageErr> {
        Self::parse(&Default::default(), input)
    }

    pub fn is_empty(&self) -> bool {
        self.name.is_empty()
            && self.bin.is_empty()
            && self.usage.is_empty()
            && self.cmd.is_empty()
            && self.config.is_empty()
            && self.complete.is_empty()
            && self.views.is_empty()
            && self.examples.is_empty()
    }

    /// The completer for `arg`, a positional or a flag's value, as seen from `cmd`.
    ///
    /// A `complete` written inside the `arg` node wins, since it is attached to the argument
    /// itself. Otherwise a `complete` naming the argument is looked up by its lowercased name,
    /// at the top level of the spec first and then on `cmd`.
    ///
    /// A command brought in by a `mount` skips the top level. Its arguments were named by the
    /// program that printed the mounted spec, so a `<tool>` there means whatever that program
    /// means by it, not what this spec's `complete "tool"` completes. Only completers written
    /// in the mounted command itself, or in its `arg` nodes, apply.
    pub fn completer<'a>(
        &'a self,
        cmd: &'a SpecCommand,
        arg: &'a SpecArg,
    ) -> Option<&'a SpecComplete> {
        arg.complete.as_ref().or_else(|| {
            let name = arg.name.to_lowercase();
            if cmd.mounted {
                return cmd.complete.get(&name);
            }
            self.complete.get(&name).or_else(|| cmd.complete.get(&name))
        })
    }

    /// Materialize one declared executable view.
    ///
    /// This is a cold-path operation for documentation and completion generation. The canonical
    /// spec remains unchanged; the returned spec promotes the view's command to the root and
    /// carries only the root globals the view declares.
    pub fn for_view(&self, id: &str) -> Result<Spec, UsageErr> {
        let view = self
            .views
            .get(id)
            .ok_or_else(|| UsageErr::InvalidView(format!("spec declares no view named `{id}`")))?;
        let mut command = &self.cmd;
        for segment in view.root.split_whitespace() {
            command = command.subcommands.get(segment).ok_or_else(|| {
                UsageErr::InvalidView(format!(
                    "view `{id}` promotes `{}`, but `{segment}` is not a command on that path",
                    view.root
                ))
            })?;
        }
        let mut promoted = command.clone();
        let matches_selector = |flag: &SpecFlag, selector: &str| {
            selector
                .strip_prefix("--")
                .is_some_and(|name| flag.long.iter().any(|long| long == name))
                || selector
                    .strip_prefix('-')
                    .filter(|short| short.len() == 1)
                    .and_then(|short| short.chars().next())
                    .is_some_and(|short| flag.short.contains(&short))
        };
        let carries = |flag: &SpecFlag| {
            if !flag.global {
                return false;
            }
            view.all_globals
                || view
                    .globals
                    .iter()
                    .any(|selector| matches_selector(flag, selector))
        };
        for selector in &view.globals {
            if !self
                .cmd
                .flags
                .iter()
                .any(|flag| flag.global && matches_selector(flag, selector))
            {
                return Err(UsageErr::InvalidView(format!(
                    "view `{id}` carries `{selector}`, but it is not a root global flag"
                )));
            }
        }
        let globals: Vec<SpecFlag> = self
            .cmd
            .flags
            .iter()
            // A view is another executable surface of this package. Keep the host's
            // version actions in addition to the globals explicitly carried by the view.
            .filter(|flag| carries(flag) || flag.action == crate::SpecFlagAction::Version)
            .cloned()
            .collect();
        // A promoted command may redeclare a global spelling. The nearer declaration owns it,
        // matching ordinary parsing, so do not create a duplicate root flag.
        let mut globals: Vec<SpecFlag> = globals
            .into_iter()
            .filter(|global| {
                !promoted
                    .flags
                    .iter()
                    .any(|local| spec_flag_forms_overlap(global, local))
            })
            .collect();
        // Root completers belong to the host's fields, not to every executable view. Carry the
        // ones for selected globals, then let the promoted command's own completers win on a
        // shared name. A promoted command is the new root, so its command-scoped entries become
        // the materialized spec's root entries rather than remaining in both places.
        //
        // A mounted command reads only its own completers (see `Spec::completer`), so a promoted
        // one keeps its entries on itself rather than at the top level, where its lookup would
        // never reach them. A carried global's completer goes on that flag's own argument
        // instead: put in the command's map, it would also answer any of the mounted command's
        // arguments that shares the name.
        let mut complete = IndexMap::new();
        for flag in &mut globals {
            if let Some(arg) = &mut flag.arg {
                let name = arg.name.to_lowercase();
                if let Some(completer) = self.complete.get(&name) {
                    if !promoted.mounted {
                        complete.insert(name, completer.clone());
                    } else if arg.complete.is_none() && !promoted.complete.contains_key(&name) {
                        arg.complete = Some(completer.clone());
                    }
                }
            }
        }
        if !promoted.mounted {
            complete.extend(std::mem::take(&mut promoted.complete));
        }
        // Root groups are relationships between the root fields, so project them along with
        // the carried globals. A group reduced to one required member is ordinary requiredness;
        // keeping it as a one-member group would emit KDL the spec reader deliberately refuses.
        let mut carried_groups = Vec::new();
        for group in &self.cmd.groups {
            let members: Vec<String> = group
                .members
                .iter()
                .filter(|selector| {
                    globals
                        .iter()
                        .any(|flag| flag_matches_selector(flag, selector))
                })
                .cloned()
                .collect();
            match members.as_slice() {
                [only] if group.required => {
                    if let Some(flag) = globals
                        .iter_mut()
                        .find(|flag| flag_matches_selector(flag, only))
                    {
                        flag.required = true;
                    }
                }
                [_, _, ..] => {
                    let mut projected = group.clone();
                    projected.members = members;
                    carried_groups.push(projected);
                }
                _ => {}
            }
        }
        promoted.flags.splice(0..0, globals);
        promoted.groups.splice(0..0, carried_groups);
        promoted.name.clone_from(&view.bin);
        promoted.full_cmd.clear();
        promoted.aliases.clear();
        promoted.hidden_aliases.clear();
        // A view is another executable surface of the host package. Keep the host policy that
        // governs its synthesized version entry along with the host version strings retained on
        // `spec`; otherwise materializing a promoted command silently re-enables `--version`.
        promoted.disable_version_flag = self.cmd.disable_version_flag;
        set_subcommand_ancestors(&mut promoted, &[]);
        promoted.usage = promoted.usage();

        let mut spec = self.clone();
        // The view is one executable of a package whose other commands still read their own
        // variables, so the names they declare are not typos here either. Folded into `allow`
        // because the promoted tree no longer holds them.
        if let Some(unknown_env) = &mut spec.unknown_env {
            let declared = crate::spec::unknown_env::declared_env_names(self);
            unknown_env
                .allow
                .extend(declared.into_iter().map(str::to_string));
        }
        spec.name.clone_from(&view.name);
        spec.bin.clone_from(&view.bin);
        spec.about = promoted.help.clone();
        spec.about_long = promoted.help_long.clone();
        spec.about_md = promoted.help_md.clone();
        spec.before_help = promoted.before_help.clone();
        spec.before_help_long = promoted.before_help_long.clone();
        spec.after_help = promoted.after_help.clone();
        spec.after_help_long = promoted.after_help_long.clone();
        spec.examples.clone_from(&promoted.examples);
        spec.usage = promoted.usage.clone();
        spec.complete = complete;
        spec.cmd = promoted;
        spec.default_subcommand = None;
        spec.default_subcommand_flags = false;
        spec.default_subcommand_flags_set = false;
        spec.default_subcommand_on_empty = false;
        spec.default_subcommand_on_empty_set = false;
        spec.default_subcommand_help = false;
        spec.default_subcommand_help_set = false;
        spec.multicall = false;
        spec.multicall_set = false;
        spec.views.clear();
        Ok(spec)
    }

    /// The stable identifier of the executable view selected by a program name.
    pub fn view_for_program(&self, program: &str) -> Option<&str> {
        let basename = crate::parse::multicall_basename(program);
        if basename == crate::parse::multicall_basename(&self.name)
            || (!self.bin.is_empty() && basename == crate::parse::multicall_basename(&self.bin))
        {
            return None;
        }
        self.views.values().find_map(|view| {
            (basename == crate::parse::multicall_basename(&view.bin)
                || basename == crate::parse::multicall_basename(&view.id))
            .then_some(view.id.as_str())
        })
    }

    pub(crate) fn parse(ctx: &ParsingContext, input: &str) -> Result<Spec, UsageErr> {
        Self::parse_with_output_resolution(ctx, input, true)
    }

    fn parse_with_output_resolution(
        ctx: &ParsingContext,
        input: &str,
        resolve_outputs: bool,
    ) -> Result<Spec, UsageErr> {
        let kdl: KdlDocument = input.parse().map_err(|err: kdl::KdlError| {
            UsageErr::KdlError(err.with_source_name(ctx.file.to_string_lossy()))
        })?;
        let mut schema = Self {
            ..Default::default()
        };
        // The file being read, before anything in it can fail: a build script that watches this list
        // should watch a spec that does not parse too, or the next build is a stale success.
        if !ctx.file.as_os_str().is_empty() {
            schema.sources.push(ctx.file.clone());
        }
        for node in kdl.nodes().iter().map(|n| NodeHelper::new(ctx, n)) {
            match node.name() {
                "name" => schema.name = node.arg(0)?.ensure_string()?,
                "bin" => {
                    schema.bin = node.arg(0)?.ensure_string()?;
                    if schema.name.is_empty() {
                        schema.name.clone_from(&schema.bin);
                    }
                }
                "version" => schema.version = Some(node.arg(0)?.ensure_string()?),
                "long_version" => schema.long_version = Some(node.arg(0)?.ensure_string()?),
                "author" => schema.author = Some(node.arg(0)?.ensure_string()?),
                "source_code_link_template" => {
                    schema.source_code_link_template = Some(node.arg(0)?.ensure_string()?)
                }
                "repository" => schema.repository = Some(node.arg(0)?.ensure_string()?),
                "about" => schema.about = Some(node.arg(0)?.ensure_string()?),
                "long_about" => schema.about_long = Some(node.arg(0)?.ensure_string()?),
                "about_long" => schema.about_long = Some(node.arg(0)?.ensure_string()?),
                "about_md" => schema.about_md = Some(node.arg(0)?.ensure_string()?),
                "surface" => schema.cmd.surface = Some(node.arg(0)?.ensure_string()?),
                "available_if" => {
                    schema.cmd.available_if = node
                        .ensure_arg_len(1..)?
                        .args()
                        .map(|entry| entry.ensure_string())
                        .collect::<Result<Vec<_>, _>>()?;
                }
                "license" => schema.license = Some(node.arg(0)?.ensure_string()?),
                "logo" => {
                    schema.logo = Some(node.ensure_arg_len(1..=1)?.arg(0)?.ensure_string()?);
                    for (key, value) in node.props() {
                        match key {
                            // Checked here rather than at render time, for the reason the
                            // template's styles are: an unknown name would otherwise reach a
                            // reader as an unstyled logo and nothing to say why.
                            "style" => {
                                let style = value.ensure_string()?;
                                if let Err(problem) = crate::help_template::check_style(&style) {
                                    bail_parse!(ctx, value.entry.span(), "{problem}");
                                }
                                schema.logo_style = Some(style);
                            }
                            key => {
                                bail_parse!(ctx, value.entry.span(), "unsupported logo key {key}")
                            }
                        }
                    }
                }
                "before_help" => schema.before_help = Some(node.arg(0)?.ensure_string()?),
                "after_help" => schema.after_help = Some(node.arg(0)?.ensure_string()?),
                "before_long_help" | "before_help_long" => {
                    schema.before_help_long = Some(node.arg(0)?.ensure_string()?)
                }
                "after_long_help" | "after_help_long" => {
                    schema.after_help_long = Some(node.arg(0)?.ensure_string()?)
                }
                "usage" => schema.usage = node.arg(0)?.ensure_string()?,
                // Refused here rather than at render time, and for the reason every other
                // unsupported word is: a page laid out by a template is read by people, and a
                // placeholder naming no section would reach them as the braces somebody typed.
                "help_template" => {
                    let template = node.arg(0)?.ensure_string()?;
                    if let Err(problem) = crate::help_template::check(&template) {
                        bail_parse!(ctx, node.span(), "{problem}");
                    }
                    // Whitespace-only is no layout: store it as unset so a round trip does
                    // not emit a node that would then render three different empty pages.
                    schema.help_template =
                        crate::help_template::is_set(&template).then_some(template);
                }
                "arg" => {
                    let arg = SpecArg::parse(ctx, &node)?;
                    // The same rule the `cmd` block applies: a delimiter with nowhere to
                    // put what it splits drops everything after the first separator.
                    if arg.delimiter.is_some() && !arg.var {
                        bail_parse!(
                            ctx,
                            node.node.name().span(),
                            "argument <{}> has a delimiter and holds one value; add \
                             `var=#true` for the values it splits into",
                            arg.name
                        );
                    }
                    schema.cmd.args.push(arg);
                }
                "clause" => {
                    if schema.cmd.clause.is_some() {
                        bail_parse!(ctx, node.span(), "a command may declare at most one clause");
                    }
                    schema.cmd.clause = Some(crate::SpecClause::parse(ctx, &node)?);
                }
                "flag" => schema.cmd.flags.push(SpecFlag::parse(ctx, &node)?),
                // The root command's groups, as its flags and arguments are: a spec
                // whose top level declares flags can group them there too.
                "group" => schema.cmd.groups.push(crate::SpecGroup::parse(ctx, &node)?),
                // The root is a command like any other, so it can discover its own
                // subcommands by running something. A CLI whose top-level commands
                // come from plugins has no other way to say so.
                "mount" => schema.cmd.mounts.push(crate::SpecMount::parse(ctx, &node)?),
                "cmd" => {
                    let node: SpecCommand = SpecCommand::parse(ctx, &node)?;
                    schema.cmd.subcommands.insert(node.name.to_string(), node);
                }
                "flagset" => {
                    let set = SpecFlagSet::parse(ctx, &node)?;
                    if schema.flagsets.insert(set.name.clone(), set).is_some() {
                        bail_parse!(ctx, node.span(), "a flagset may be declared only once");
                    }
                }
                // The root is a command like any other: if its own flags repeat a set, it
                // says so the same way a subcommand does.
                "use" => {
                    let at = schema.cmd.flags.len();
                    schema.cmd.uses.push(SpecUse::parse(ctx, &node, at)?);
                }
                "config" => schema.config = SpecConfig::parse(ctx, &node)?,
                "complete" => {
                    let complete = SpecComplete::parse(ctx, &node)?;
                    schema.complete.insert(complete.name.clone(), complete);
                }
                "view" => {
                    let view = SpecView::parse(ctx, &node)?;
                    if schema.views.insert(view.id.clone(), view).is_some() {
                        bail_parse!(
                            ctx,
                            node.span(),
                            "a view identifier may be declared only once"
                        );
                    }
                }
                "disable_help" => schema.disable_help = Some(node.arg(0)?.ensure_bool()?),
                "min_usage_version" => {
                    let v = node.arg(0)?.ensure_string()?;
                    check_usage_version(&v);
                    schema.min_usage_version = Some(v);
                }
                "unknown_flags" => {
                    let raw = node.arg(0)?.ensure_string()?;
                    match raw.parse() {
                        Ok(mode) => schema.unknown_flags = Some(mode),
                        Err(_) => bail_parse!(
                            ctx,
                            node.span(),
                            "unsupported unknown_flags {raw}, expected one of: {}",
                            crate::spec::unknown_flags::UNKNOWN_FLAGS_VALUES
                        ),
                    }
                }
                "unknown_env" => {
                    // The same rule as the `include` arm, so the order of an include and a
                    // declaration cannot decide whether a spec loads: one policy, which may
                    // arrive more than once but never differently.
                    let decl = crate::spec::unknown_env::SpecUnknownEnv::parse(ctx, &node)?;
                    if schema
                        .unknown_env
                        .as_ref()
                        .is_some_and(|own| !own.same_policy(&decl))
                    {
                        bail_parse!(ctx, node.span(), "unknown_env may be declared only once");
                    }
                    schema.unknown_env = Some(decl);
                }
                "default_subcommand" => {
                    schema.default_subcommand = Some(node.arg(0)?.ensure_string()?)
                }
                "default_subcommand_flags" => {
                    schema.default_subcommand_flags = node.arg(0)?.ensure_bool()?;
                    schema.default_subcommand_flags_set = true;
                }
                "default_subcommand_on_empty" => {
                    schema.default_subcommand_on_empty = node.arg(0)?.ensure_bool()?;
                    schema.default_subcommand_on_empty_set = true;
                }
                "default_subcommand_help" => {
                    schema.default_subcommand_help = node.arg(0)?.ensure_bool()?;
                    schema.default_subcommand_help_set = true;
                }
                "multicall" => {
                    schema.multicall = node.arg(0)?.ensure_bool()?;
                    schema.multicall_set = true;
                }
                "external_subcommand" => {
                    schema.cmd.external_subcommand = node.arg(0)?.ensure_bool()?;
                }
                "arg_required_else_help" => {
                    schema.cmd.arg_required_else_help = node.arg(0)?.ensure_bool()?;
                }
                "disable_help_flag" => {
                    schema.cmd.disable_help_flag = node.arg(0)?.ensure_bool()?;
                }
                "disable_help_subcommand" => {
                    schema.cmd.disable_help_subcommand = node.arg(0)?.ensure_bool()?;
                }
                "disable_version_flag" => {
                    schema.cmd.disable_version_flag = node.arg(0)?.ensure_bool()?;
                }
                "dont_delimit_trailing_values" => {
                    schema.cmd.dont_delimit_trailing_values = node.arg(0)?.ensure_bool()?;
                }
                "args_override_self" => {
                    schema.cmd.args_override_self = node.arg(0)?.ensure_bool()?;
                }
                "subcommand_negates_reqs" => {
                    schema.cmd.subcommand_negates_reqs = node.arg(0)?.ensure_bool()?;
                }
                "args_conflicts_with_subcommands" => {
                    schema.cmd.args_conflicts_with_subcommands = node.arg(0)?.ensure_bool()?;
                }
                "subcommand_precedence_over_arg" => {
                    schema.cmd.subcommand_precedence_over_arg = node.arg(0)?.ensure_bool()?;
                }
                "allow_missing_positional" => {
                    schema.cmd.allow_missing_positional = node.arg(0)?.ensure_bool()?;
                }
                "deprecated" => schema.cmd.deprecated = Some(node.arg(0)?.ensure_string()?),
                "deprecated_warn_at" => {
                    schema.cmd.deprecated_warn_at = Some(node.arg(0)?.ensure_string()?);
                }
                "deprecated_remove_at" => {
                    schema.cmd.deprecated_remove_at = Some(node.arg(0)?.ensure_string()?);
                }
                "subcommand_required" => {
                    schema.cmd.subcommand_required = node.arg(0)?.ensure_bool()?;
                }
                "subcommand_help_heading" => {
                    schema.cmd.subcommand_help_heading = Some(node.arg(0)?.ensure_string()?);
                }
                "subcommand_value_name" => {
                    schema.cmd.subcommand_value_name = Some(node.arg(0)?.ensure_string()?);
                }
                "next_line_help" => {
                    schema.cmd.next_line_help = node.arg(0)?.ensure_bool()?;
                }
                "flatten_help" => {
                    schema.cmd.flatten_help = node.arg(0)?.ensure_bool()?;
                }
                "term_width" => {
                    schema.cmd.term_width = Some(node.arg(0)?.ensure_usize()?);
                }
                "max_term_width" => {
                    schema.cmd.max_term_width = Some(node.arg(0)?.ensure_usize()?);
                }
                "example" => {
                    let code = node.ensure_arg_len(1..=1)?.arg(0)?.ensure_string()?;
                    let mut example = SpecExample::new(code.trim().to_string());
                    for (k, v) in node.props() {
                        match k {
                            "header" => example.header = Some(v.ensure_string()?),
                            "help" => example.help = Some(v.ensure_string()?),
                            "lang" => example.lang = v.ensure_string()?,
                            k => bail_parse!(ctx, v.entry.span(), "unsupported example key {k}"),
                        }
                    }
                    schema.examples.push(example);
                }
                "heading" => {
                    let title = node.ensure_arg_len(1..=1)?.arg(0)?.ensure_string()?;
                    let mut help = None;
                    for (k, v) in node.props() {
                        match k {
                            "help" => help = Some(v.ensure_string()?),
                            k => bail_parse!(ctx, v.entry.span(), "unsupported heading key {k}"),
                        }
                    }
                    let Some(help) = help else {
                        bail_parse!(ctx, node.node.span(), "heading {title} needs help text");
                    };
                    schema.cmd.headings.push(SpecHeading::new(title, help));
                }
                "output" => schema.outputs.push(SpecOutput::parse(ctx, &node)?),
                "exit_code" => schema.exit_codes.push(SpecExitCode::parse(ctx, &node)?),
                "env" => schema.cmd.envs.push(env::SpecEnv::parse(ctx, &node)?),
                "select" => {
                    schema.select = Some(node.ensure_arg_len(1..=1)?.arg(0)?.ensure_string()?);
                }
                "include" => {
                    let file = node
                        .props()
                        .get("file")
                        .map(|v| v.ensure_string())
                        .transpose()?
                        .ok_or_else(|| ctx.build_err("missing file".into(), node.span()))?;
                    let file = match &ctx.include_env {
                        Some(env) => expand_include_env(&file, env)
                            .map_err(|msg| ctx.build_err(msg, node.span()))?,
                        None => file,
                    };
                    let file = Path::new(&file);
                    let file = match file.is_relative() {
                        true => ctx
                            .file
                            .parent()
                            .ok_or_else(|| {
                                let msg = if ctx.file.as_os_str().is_empty() {
                                    "relative includes require a source file".to_string()
                                } else {
                                    format!("cannot get parent of {}", ctx.file.display())
                                };
                                ctx.build_err(msg, node.span())
                            })?
                            .join(file),
                        false => file.to_path_buf(),
                    };
                    // Library bookkeeping, not something the user asked to see: an embedder
                    // whose logger shows info by default printed this line on every run, once
                    // per include, for a spec it parses on behalf of a command that never
                    // mentioned includes. The rest of the parser logs at trace for this reason.
                    debug!("include: {}", file.display());
                    let other = Self::parse_file_with_metadata_inference_and_env(
                        &file,
                        false,
                        false,
                        ctx.include_env.as_ref(),
                    )?;
                    // Two *declarations* of one name are refused, the same as two in a single
                    // file. Letting the incoming set win would make which declaration a
                    // `use` gets depend on whether the `include` stands above or below it —
                    // and only in that direction, since a `flagset` written after an
                    // `include` already fails here.
                    //
                    // Which declaration, not which name: a file of shared sets is included
                    // by every file whose `use` nodes name them, since each file resolves
                    // its own. A spec that includes two of those files sees the shared set
                    // arrive twice, and that is one declaration by two routes.
                    let clash = other.flagsets.values().find(|incoming| {
                        schema
                            .flagsets
                            .get(&incoming.name)
                            .is_some_and(|own| own.declared_in != incoming.declared_in)
                    });
                    if let Some(incoming) = clash {
                        let name = &incoming.name;
                        let owner = schema.flagsets[name].declared_in.clone();
                        let owner = match owner.as_os_str().is_empty() {
                            true => "this spec".to_string(),
                            false => owner.display().to_string(),
                        };
                        bail_parse!(
                            ctx,
                            node.span(),
                            "a flagset may be declared only once: \"{name}\" is declared in \
                             {} and in {owner}",
                            incoming.declared_in.display()
                        );
                    }
                    // One prefix and one allow list for the program, as in a single file. The
                    // same declaration arriving by two routes is still one declaration.
                    if let (Some(own), Some(incoming)) = (&schema.unknown_env, &other.unknown_env)
                        && !own.same_policy(incoming)
                    {
                        bail_parse!(ctx, node.span(), "unknown_env may be declared only once");
                    }
                    schema.merge(other);
                }
                k => bail_parse!(ctx, node.node.name().span(), "unsupported spec key {k}"),
            }
        }
        schema.cmd.name = if schema.bin.is_empty() {
            schema.name.clone()
        } else {
            schema.bin.clone()
        };
        if let Some(clause) = &schema.cmd.clause {
            if !schema.cmd.args.is_empty() {
                bail_parse!(
                    ctx,
                    kdl.span(),
                    "a command cannot declare both top-level arguments and a clause"
                );
            }
            if schema.cmd.restart_token.is_some() {
                bail_parse!(
                    ctx,
                    kdl.span(),
                    "a command cannot declare both restart_token and a clause"
                );
            }
            if clause.args.iter().any(|arg| arg.sigil.is_some()) {
                bail_parse!(
                    ctx,
                    kdl.span(),
                    "sigil arguments are not supported inside clauses"
                );
            }
            if let Some(spelling) = clause.conflicting_flag_spelling(&schema.cmd.flags) {
                bail_parse!(
                    ctx,
                    kdl.span(),
                    "clause flag spelling {spelling:?} conflicts with another flag on this command"
                );
            }
        }
        // Before ancestors are stamped, because expanding a flagset or narrowing a selector can
        // add a flag to a command and the usage strings are computed from the flag list.
        flagset::expand(ctx, &mut schema.cmd, &mut schema.flagsets)?;
        schema
            .cmd
            .validate_clause_flag_spellings()
            .map_err(|message| ctx.build_err(message, (0, ctx.spec.len()).into()))?;
        if resolve_outputs {
            output::resolve_selectors(&mut schema)?;
        }
        schema
            .cmd
            .validate_sigil_prefixes()
            .map_err(|message| ctx.build_err(message, (0, ctx.spec.len()).into()))?;
        schema.sources.extend(ctx.sources());
        set_subcommand_ancestors(&mut schema.cmd, &[]);
        Ok(schema)
    }

    pub fn merge(&mut self, other: Spec) {
        macro_rules! merge_str {
            ($field:ident) => {
                if !other.$field.is_empty() {
                    self.$field = other.$field;
                }
            };
        }
        macro_rules! merge_opt {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        macro_rules! merge_extend {
            ($field:ident) => {
                if !other.$field.is_empty() {
                    self.$field.extend(other.$field);
                }
            };
        }

        merge_str!(name);
        merge_str!(bin);
        merge_str!(usage);
        merge_opt!(about);
        merge_opt!(source_code_link_template);
        merge_opt!(repository);
        merge_opt!(version);
        merge_opt!(long_version);
        merge_opt!(author);
        merge_opt!(about_long);
        merge_opt!(about_md);
        merge_opt!(license);
        merge_opt!(logo);
        merge_opt!(logo_style);
        merge_opt!(before_help);
        merge_opt!(after_help);
        merge_opt!(before_help_long);
        merge_opt!(after_help_long);
        merge_opt!(help_template);
        merge_opt!(disable_help);
        merge_opt!(min_usage_version);
        merge_opt!(default_subcommand);
        if other.default_subcommand_flags_set {
            self.default_subcommand_flags = other.default_subcommand_flags;
            self.default_subcommand_flags_set = true;
        }
        if other.default_subcommand_on_empty_set {
            self.default_subcommand_on_empty = other.default_subcommand_on_empty;
            self.default_subcommand_on_empty_set = true;
        }
        if other.default_subcommand_help_set {
            self.default_subcommand_help = other.default_subcommand_help;
            self.default_subcommand_help_set = true;
        }
        if other.multicall_set {
            self.multicall = other.multicall;
            self.multicall_set = true;
        }
        merge_opt!(unknown_flags);
        merge_opt!(unknown_env);
        merge_extend!(complete);
        merge_extend!(views);
        // An included file's sets are visible to the file that includes it, which is how a
        // spec keeps its shared declarations in a file of their own. Its own `use` nodes are
        // already resolved by the time it gets here, so nothing is expanded twice. Two files
        // declaring one name never reach this extend: the `include` refuses them, rather
        // than one silently taking the other's name. What does reach it is the same shared
        // file arriving by two routes, which overwrites an entry with itself.
        merge_extend!(flagsets);
        merge_extend!(examples);
        merge_extend!(outputs);
        merge_extend!(exit_codes);
        merge_opt!(select);
        // An included spec brings the files *it* read, which is how a nested include is watched.
        merge_extend!(sources);

        if !other.config.is_empty() {
            self.config.merge(&other.config);
        }
        self.cmd.merge(other.cmd);
    }
}

pub(crate) fn spec_flag_forms_overlap(a: &SpecFlag, b: &SpecFlag) -> bool {
    fn long_forms(flag: &SpecFlag) -> impl Iterator<Item = &str> {
        flag.long
            .iter()
            .chain(&flag.hidden_aliases)
            .map(String::as_str)
            .chain(
                flag.negate
                    .as_deref()
                    .map(|name| name.strip_prefix("--").unwrap_or(name)),
            )
    }
    fn short_forms(flag: &SpecFlag) -> impl Iterator<Item = &char> {
        flag.short.iter().chain(&flag.hidden_short_aliases)
    }

    long_forms(a).any(|name| long_forms(b).any(|other| other == name))
        || short_forms(a).any(|name| short_forms(b).any(|other| other == name))
}

fn flag_matches_selector(flag: &SpecFlag, selector: &str) -> bool {
    selector.strip_prefix("--").is_some_and(|name| {
        flag.long
            .iter()
            .chain(&flag.hidden_aliases)
            .any(|long| long == name)
            || flag
                .negate
                .as_deref()
                .is_some_and(|negate| negate.strip_prefix("--").unwrap_or(negate) == name)
    }) || selector
        .strip_prefix('-')
        .filter(|short| short.len() == 1)
        .and_then(|short| short.chars().next())
        .is_some_and(|short| {
            flag.short
                .iter()
                .chain(&flag.hidden_short_aliases)
                .any(|candidate| *candidate == short)
        })
}

fn check_usage_version(version: &str) {
    let cur = semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
    match parse_usage_version(version) {
        Ok(v) => {
            if cur < v {
                warn!(
                    "This usage spec requires at least version {version}, but you are using version {cur} of usage"
                );
            }
        }
        Err(_) => warn!("Invalid version: {version}"),
    }
}

/// Parse the relaxed SemVer spelling accepted by `min_usage_version`.
///
/// Specs have historically used versions such as `4.0`, while the SemVer crate correctly
/// requires all three numeric components. Fill in omitted components before parsing without
/// accepting any other non-SemVer syntax.
fn parse_usage_version(version: &str) -> Result<semver::Version, semver::Error> {
    let core_end = version.find(['-', '+']).unwrap_or(version.len());
    let (core, suffix) = version.split_at(core_end);
    let missing = match core.matches('.').count() {
        0 => ".0.0",
        1 => ".0",
        _ => "",
    };

    semver::Version::parse(&format!("{core}{missing}{suffix}"))
}

/// Read a file, keeping its path in the error.
///
/// `std::fs::read_to_string` reports "No such file or directory" and nothing about which
/// file, and these paths come from a command line.
fn read_to_string(file: &Path) -> Result<String, UsageErr> {
    std::fs::read_to_string(file).map_err(|err| UsageErr::FileError(err, file.to_path_buf()))
}

/// A comment line that opens or continues an embedded spec: `#USAGE`, `//USAGE`, `::USAGE`,
/// or their `[USAGE]` spellings.
static USAGE_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:#|//|::)(?:USAGE| ?\[USAGE\])(.*)$").unwrap());
/// The same, without capturing the rest of the line: used only to answer whether a script
/// carries an embedded spec at all.
static HAS_USAGE_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:#|//|::)(?:USAGE| ?\[USAGE\])").unwrap());
/// A comment line with nothing on it, which continues a spec rather than ending it.
static BLANK_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:#|//|::)\s*$").unwrap());

fn split_script(file: &Path) -> Result<String, UsageErr> {
    let full = read_to_string(file)?;
    // If file has a shebang and USAGE comments, extract the spec from comments
    if full.starts_with("#!") && full.lines().any(|l| HAS_USAGE_COMMENT.is_match(l)) {
        return Ok(extract_usage_from_comments(&full));
    }
    // Otherwise treat the whole file as a KDL spec (e.g., .usage.kdl files)
    Ok(full)
}

fn extract_usage_from_comments(full: &str) -> String {
    let mut usage = vec![];
    let mut found = false;
    for line in full.lines() {
        if let Some(captures) = USAGE_COMMENT.captures(line) {
            found = true;
            let content = captures.get(1).map_or("", |m| m.as_str());
            usage.push(content.trim());
        } else if found {
            // Allow blank comment lines to continue parsing
            if BLANK_COMMENT.is_match(line) {
                continue;
            }
            // if there is a non-blank non-USAGE line, stop reading
            break;
        }
    }
    usage.join("\n")
}

fn set_subcommand_ancestors(cmd: &mut SpecCommand, ancestors: &[String]) {
    restamp_paths(cmd, ancestors, false);
}

/// Recompute what a command's position in the tree decides: its path, its usage line, and the
/// lookup that answers to its subcommands' names and aliases.
///
/// A command does not know where it sits — `full_cmd` is stamped onto it by whoever assembled
/// the tree, `usage` is rendered from that path, and `find_subcommand` memoizes what it found.
/// Move a command, or graft one in, and all three describe where it used to be. This is the pass
/// that fixes them, and the only one: a tree built by hand is otherwise as stale as one built by
/// hand always was, which is why building one used to mean writing it out as KDL and parsing it
/// back.
///
/// `force` says whether a usage line that is already there is trusted. Parsing writes them as it
/// goes and only wants the blanks filled; a graft brings a subtree whose lines are all correct
/// for the spec it came from and all wrong here.
fn restamp_paths(cmd: &mut SpecCommand, ancestors: &[String], force: bool) {
    for subcmd in cmd.subcommands.values_mut() {
        subcmd.full_cmd = ancestors
            .iter()
            .cloned()
            .chain(once(subcmd.name.clone()))
            .collect();
        let child_ancestors = subcmd.full_cmd.clone();
        restamp_paths(subcmd, &child_ancestors, force);
    }
    if force {
        // The lookup memoizes names *and* aliases, so a grafted sibling is missing from it and a
        // removed one is still in it. Dropping it costs the next lookup and nothing else.
        cmd.reset_subcommand_lookup();
        cmd.usage = cmd.usage();
    } else if cmd.usage.is_empty() {
        cmd.usage = cmd.usage();
    }
}

impl Display for Spec {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut doc = KdlDocument::new();
        let nodes = &mut doc.nodes_mut();
        if !self.name.is_empty() {
            let mut node = KdlNode::new("name");
            node.push(string_entry(None, &self.name));
            nodes.push(node);
        }
        if !self.bin.is_empty() {
            let mut node = KdlNode::new("bin");
            node.push(string_entry(None, &self.bin));
            nodes.push(node);
        }
        if let Some(version) = &self.version {
            let mut node = KdlNode::new("version");
            node.push(string_entry(None, version));
            nodes.push(node);
        }
        if let Some(version) = &self.long_version {
            let mut node = KdlNode::new("long_version");
            node.push(string_entry(None, version));
            nodes.push(node);
        }
        if let Some(author) = &self.author {
            let mut node = KdlNode::new("author");
            node.push(string_entry(None, author));
            nodes.push(node);
        }
        if let Some(about) = &self.about {
            let mut node = KdlNode::new("about");
            node.push(string_entry(None, about));
            nodes.push(node);
        }
        if let Some(source_code_link_template) = &self.source_code_link_template {
            let mut node = KdlNode::new("source_code_link_template");
            node.push(string_entry(None, source_code_link_template));
            nodes.push(node);
        }
        if let Some(repository) = &self.repository {
            let mut node = KdlNode::new("repository");
            node.push(string_entry(None, repository));
            nodes.push(node);
        }
        if let Some(about_md) = &self.about_md {
            let mut node = KdlNode::new("about_md");
            node.push(string_entry(None, about_md));
            nodes.push(node);
        }
        if let Some(long_about) = &self.about_long {
            let mut node = KdlNode::new("long_about");
            node.push(string_entry(None, long_about));
            nodes.push(node);
        }
        if let Some(license) = &self.license {
            let mut node = KdlNode::new("license");
            node.push(string_entry(None, license));
            nodes.push(node);
        }
        if let Some(logo) = &self.logo {
            let mut node = KdlNode::new("logo");
            node.push(string_entry(None, logo));
            if let Some(style) = &self.logo_style {
                node.push(string_entry(Some("style"), style));
            }
            nodes.push(node);
        }
        if let Some(before_help) = &self.before_help {
            let mut node = KdlNode::new("before_help");
            node.push(string_entry(None, before_help));
            nodes.push(node);
        }
        if let Some(after_help) = &self.after_help {
            let mut node = KdlNode::new("after_help");
            node.push(string_entry(None, after_help));
            nodes.push(node);
        }
        if let Some(before_help_long) = &self.before_help_long {
            let mut node = KdlNode::new("before_long_help");
            node.push(string_entry(None, before_help_long));
            nodes.push(node);
        }
        if let Some(after_help_long) = &self.after_help_long {
            let mut node = KdlNode::new("after_long_help");
            node.push(string_entry(None, after_help_long));
            nodes.push(node);
        }
        if let Some(help_template) = &self.help_template {
            let mut node = KdlNode::new("help_template");
            node.push(string_entry(None, help_template));
            nodes.push(node);
        }
        if let Some(disable_help) = self.disable_help {
            let mut node = KdlNode::new("disable_help");
            node.push(KdlEntry::new(disable_help));
            nodes.push(node);
        }
        if let Some(min_usage_version) = &self.min_usage_version {
            let mut node = KdlNode::new("min_usage_version");
            node.push(string_entry(None, min_usage_version));
            nodes.push(node);
        }
        if let Some(unknown_flags) = &self.unknown_flags {
            let mut node = KdlNode::new("unknown_flags");
            node.push(string_entry(None, unknown_flags.as_str()));
            nodes.push(node);
        }
        if let Some(unknown_env) = &self.unknown_env {
            nodes.push(unknown_env.into());
        }
        if let Some(default_subcommand) = &self.default_subcommand {
            let mut node = KdlNode::new("default_subcommand");
            node.push(string_entry(None, default_subcommand));
            nodes.push(node);
        }
        if self.default_subcommand_flags_set || self.default_subcommand_flags {
            let mut node = KdlNode::new("default_subcommand_flags");
            node.push(KdlEntry::new(self.default_subcommand_flags));
            nodes.push(node);
        }
        if self.default_subcommand_on_empty_set || self.default_subcommand_on_empty {
            let mut node = KdlNode::new("default_subcommand_on_empty");
            node.push(KdlEntry::new(self.default_subcommand_on_empty));
            nodes.push(node);
        }
        if self.default_subcommand_help_set || self.default_subcommand_help {
            let mut node = KdlNode::new("default_subcommand_help");
            node.push(KdlEntry::new(self.default_subcommand_help));
            nodes.push(node);
        }
        if self.multicall_set {
            let mut node = KdlNode::new("multicall");
            node.push(KdlEntry::new(self.multicall));
            nodes.push(node);
        }
        if self.cmd.external_subcommand {
            let mut node = KdlNode::new("external_subcommand");
            node.push(KdlEntry::new(true));
            nodes.push(node);
        }
        if self.cmd.arg_required_else_help {
            let mut node = KdlNode::new("arg_required_else_help");
            node.push(KdlEntry::new(true));
            nodes.push(node);
        }
        if self.cmd.disable_help_flag {
            let mut node = KdlNode::new("disable_help_flag");
            node.push(KdlEntry::new(true));
            nodes.push(node);
        }
        if self.cmd.disable_help_subcommand {
            let mut node = KdlNode::new("disable_help_subcommand");
            node.push(KdlEntry::new(true));
            nodes.push(node);
        }
        if self.cmd.disable_version_flag {
            let mut node = KdlNode::new("disable_version_flag");
            node.push(KdlEntry::new(true));
            nodes.push(node);
        }
        if self.cmd.dont_delimit_trailing_values {
            let mut node = KdlNode::new("dont_delimit_trailing_values");
            node.push(true);
            nodes.push(node);
        }
        if !self.cmd.args_override_self {
            let mut node = KdlNode::new("args_override_self");
            node.push(false);
            nodes.push(node);
        }
        if self.cmd.subcommand_negates_reqs {
            let mut node = KdlNode::new("subcommand_negates_reqs");
            node.push(true);
            nodes.push(node);
        }
        if self.cmd.args_conflicts_with_subcommands {
            let mut node = KdlNode::new("args_conflicts_with_subcommands");
            node.push(true);
            nodes.push(node);
        }
        if self.cmd.subcommand_precedence_over_arg {
            let mut node = KdlNode::new("subcommand_precedence_over_arg");
            node.push(true);
            nodes.push(node);
        }
        if self.cmd.allow_missing_positional {
            let mut node = KdlNode::new("allow_missing_positional");
            node.push(true);
            nodes.push(node);
        }
        if let Some(message) = &self.cmd.deprecated {
            let mut node = KdlNode::new("deprecated");
            node.push(string_entry(None, message));
            nodes.push(node);
        }
        if let Some(surface) = &self.cmd.surface {
            let mut node = KdlNode::new("surface");
            node.push(string_entry(None, surface));
            nodes.push(node);
        }
        if !self.cmd.available_if.is_empty() {
            let mut node = KdlNode::new("available_if");
            for condition in &self.cmd.available_if {
                node.push(string_entry(None, condition));
            }
            nodes.push(node);
        }
        if let Some(at) = &self.cmd.deprecated_warn_at {
            let mut node = KdlNode::new("deprecated_warn_at");
            node.push(string_entry(None, at));
            nodes.push(node);
        }
        if let Some(at) = &self.cmd.deprecated_remove_at {
            let mut node = KdlNode::new("deprecated_remove_at");
            node.push(string_entry(None, at));
            nodes.push(node);
        }
        if self.cmd.subcommand_required && !self.cmd.subcommands.is_empty() {
            let mut node = KdlNode::new("subcommand_required");
            node.push(true);
            nodes.push(node);
        }
        if let Some(heading) = &self.cmd.subcommand_help_heading {
            let mut node = KdlNode::new("subcommand_help_heading");
            node.push(string_entry(None, heading));
            nodes.push(node);
        }
        if let Some(name) = &self.cmd.subcommand_value_name {
            let mut node = KdlNode::new("subcommand_value_name");
            node.push(string_entry(None, name));
            nodes.push(node);
        }
        if self.cmd.next_line_help {
            let mut node = KdlNode::new("next_line_help");
            node.push(true);
            nodes.push(node);
        }
        if self.cmd.flatten_help {
            let mut node = KdlNode::new("flatten_help");
            node.push(true);
            nodes.push(node);
        }
        if let Some(width) = self.cmd.term_width {
            let mut node = KdlNode::new("term_width");
            node.push(width as i128);
            nodes.push(node);
        }
        if let Some(width) = self.cmd.max_term_width {
            let mut node = KdlNode::new("max_term_width");
            node.push(width as i128);
            nodes.push(node);
        }
        if !self.usage.is_empty() {
            let mut node = KdlNode::new("usage");
            node.push(string_entry(None, &self.usage));
            nodes.push(node);
        }
        for flag in self.cmd.flags.iter() {
            nodes.push(flag.into());
        }
        for arg in self.cmd.args.iter() {
            nodes.push(arg.into());
        }
        if let Some(clause) = &self.cmd.clause {
            nodes.push(clause.into());
        }
        // Written here rather than by SpecCommand, because the root's own nodes
        // live at the top level of the document instead of inside a `cmd` block.
        for mount in self.cmd.mounts.iter() {
            nodes.push(mount.into());
        }
        for group in self.cmd.groups.iter() {
            nodes.push(group.into());
        }
        for example in self.examples.iter() {
            nodes.push(example.into());
        }
        for heading in self.cmd.headings.iter() {
            nodes.push(heading.into());
        }
        for output in self.outputs.iter() {
            nodes.push(output.into());
        }
        if let Some(select) = &self.select {
            let mut node = KdlNode::new("select");
            node.push(string_entry(None, select));
            nodes.push(node);
        }
        for exit_code in self.exit_codes.iter() {
            nodes.push(exit_code.into());
        }
        for env in self.cmd.envs.iter() {
            nodes.push(env.into());
        }
        for complete in self.complete.values() {
            nodes.push(complete.into());
        }
        for complete in self.cmd.complete.values() {
            nodes.push(complete.into());
        }
        for view in self.views.values() {
            let rendered: KdlDocument = view
                .to_string()
                .parse()
                .expect("a view always renders valid KDL");
            nodes.extend(rendered.nodes().iter().cloned());
        }
        for cmd in self.cmd.subcommands.values() {
            nodes.push(cmd.into())
        }
        if !self.config.is_empty() {
            nodes.push((&self.config).into());
        }
        doc.autoformat_config(&kdl::FormatConfig::default());
        write!(f, "{doc}")
    }
}

fn expand_include_env(input: &str, env: &HashMap<String, String>) -> Result<String, String> {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '$' {
            output.push(ch);
            continue;
        }
        if chars.next_if_eq(&'$').is_some() {
            output.push('$');
            continue;
        }

        let (name, braced) = if chars.next_if_eq(&'{').is_some() {
            let mut name = String::new();
            let mut closed = false;
            for ch in chars.by_ref() {
                if ch == '}' {
                    closed = true;
                    break;
                }
                name.push(ch);
            }
            if !closed {
                return Err("include path contains an unterminated environment reference".into());
            }
            (name, true)
        } else {
            let mut name = String::new();
            while chars
                .peek()
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
            {
                name.push(chars.next().expect("peeked character exists"));
            }
            (name, false)
        };
        if name.is_empty() {
            output.push_str(if braced { "${}" } else { "$" });
            continue;
        }
        let value = env.get(&name).ok_or_else(|| {
            format!("include path references undefined environment variable {name}")
        })?;
        output.push_str(value);
    }
    Ok(output)
}

impl FromStr for Spec {
    type Err = UsageErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // The input is handed to the context, not just to the parser: a diagnostic carries a
        // span into the spec text and the text to render it against, and a default context
        // has no text. Without this a spec parsed from a string reported *that* something was
        // wrong and pointed at a blank line, which is what every embedder parsing a spec it
        // built itself — a task runner, a template renderer — shows its users.
        Self::parse(&ParsingContext::new(Path::new(""), s), s)
    }
}

#[cfg(feature = "clap")]
impl From<&clap::Command> for Spec {
    fn from(cmd: &clap::Command) -> Self {
        let mut spec = Spec {
            name: cmd.get_name().to_string(),
            bin: cmd.get_bin_name().unwrap_or(cmd.get_name()).to_string(),
            cmd: cmd.into(),
            version: cmd.get_version().map(|v| v.to_string()),
            long_version: cmd.get_long_version().map(|v| v.to_string()),
            about: cmd.get_about().map(|a| a.to_string()),
            about_long: cmd.get_long_about().map(|a| a.to_string()),
            usage: cmd.clone().render_usage().to_string(),
            // The root is a command too, and its own answer has nowhere else to go: a spec says
            // this at the top level, which is the field a reader puts it back into.
            unknown_flags: crate::spec::cmd::SpecCommand::from(cmd).unknown_flags,
            multicall: cmd.is_multicall_set(),
            multicall_set: cmd.is_multicall_set(),
            ..Default::default()
        };
        // The same pass the KDL parser makes, and for the same reason: a command has to know
        // where it sits. Without it every subcommand of a clap-derived spec had `full_cmd`
        // empty — and `SpecCommand::usage()` joins `full_cmd`, so their usage lines came out
        // blank. Now they say what a user would type.
        set_subcommand_ancestors(&mut spec.cmd, &[]);
        spec
    }
}

/// A spec wrapping one command, for command trees built in Rust rather than parsed from KDL.
///
/// The command's own `name` becomes the spec's `name` and `bin`, and its `help` becomes the
/// spec's `about` — the same correspondence `usage-dynamic` applies in the other direction when
/// it grafts a spec into a host as a command.
impl From<SpecCommand> for Spec {
    fn from(cmd: SpecCommand) -> Self {
        let mut spec = Self {
            name: cmd.name.clone(),
            bin: cmd.name.clone(),
            about: cmd.help.clone(),
            about_long: cmd.help_long.clone(),
            cmd,
            ..Self::default()
        };
        // A built tree has never been stamped: nested commands do not know their paths, so
        // their usage lines are missing the words a user would type.
        spec.restamp();
        spec
    }
}

#[inline]
pub fn is_true(b: &bool) -> bool {
    *b
}

#[inline]
pub fn is_false(b: &bool) -> bool {
    !is_true(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_snapshot;

    #[test]
    fn parses_relaxed_usage_versions_as_semver() {
        assert_eq!(
            parse_usage_version("6").unwrap(),
            semver::Version::new(6, 0, 0)
        );
        assert_eq!(
            parse_usage_version("6.1").unwrap(),
            semver::Version::new(6, 1, 0)
        );
        assert_eq!(
            parse_usage_version("6.1.2-beta.1+build").unwrap(),
            semver::Version::parse("6.1.2-beta.1+build").unwrap()
        );
        assert!(parse_usage_version("not-a-version").is_err());
        assert!(parse_usage_version("6.1.2.3").is_err());
    }

    #[test]
    fn test_display() {
        let spec = Spec::parse(
            &Default::default(),
            r#"
name "Usage CLI"
bin "usage"
arg "arg1"
flag "-f --force" global=#true
cmd "config" {
  cmd "set" {
    arg "key" help="Key to set"
    arg "value"
  }
}
complete "file" run="ls" descriptions=#true
        "#,
        )
        .unwrap();
        assert_snapshot!(spec, @r#"
        name "Usage CLI"
        bin usage
        flag "-f --force" global=#true
        arg <arg1>
        complete file run=ls descriptions=#true
        cmd config {
            cmd set {
                arg <key> help="Key to set"
                arg <value>
            }
        }
        "#);
    }

    #[test]
    fn test_repository_round_trips() {
        let spec = Spec::parse(
            &Default::default(),
            r#"
bin "mise"
repository "https://github.com/jdx/mise"
source_code_link_template "https://github.com/jdx/mise/blob/main/src/cli/{{path}}.rs"
        "#,
        )
        .unwrap();
        assert_eq!(
            spec.repository.as_deref(),
            Some("https://github.com/jdx/mise")
        );
        // A spec that is parsed and re-emitted must not lose it, which is the
        // failure mode for every field added to this struct.
        assert_snapshot!(spec, @r#"
        name mise
        bin mise
        source_code_link_template "https://github.com/jdx/mise/blob/main/src/cli/{{path}}.rs"
        repository "https://github.com/jdx/mise"
        "#);
    }

    #[test]
    fn test_repository_merges_like_the_other_optionals() {
        // Extra specs are merged over a generated one, which is how a clap CLI
        // declares anything clap has no concept of.
        let mut generated = Spec::parse(&Default::default(), r#"bin "mise""#).unwrap();
        let extra = Spec::parse(
            &Default::default(),
            r#"repository "https://github.com/jdx/mise""#,
        )
        .unwrap();
        generated.merge(extra);
        assert_eq!(
            generated.repository.as_deref(),
            Some("https://github.com/jdx/mise")
        );
    }

    #[test]
    #[cfg(feature = "clap")]
    fn test_clap() {
        let cmd = clap::Command::new("test");
        assert_snapshot!(Spec::from(&cmd), @r#"
        name test
        bin test
        unknown_flags error
        args_override_self #false
        usage "Usage: test"
        "#);
    }

    #[test]
    #[cfg(feature = "clap")]
    fn a_clap_subcommand_knows_where_it_sits() {
        // The KDL parser makes this pass; the clap conversion did not, so every subcommand of
        // a clap-derived spec had an empty `full_cmd`. Two things read it: `usage()`, which
        // joins it and so produced a usage line with no command in it, and help rendering,
        // which uses it to tell a subcommand's page from the program's.
        let cmd = clap::Command::new("ex").subcommand(
            clap::Command::new("go")
                .about("Go somewhere")
                .subcommand(clap::Command::new("fast").about("Quickly")),
        );
        let spec = Spec::from(&cmd);

        let go = spec.cmd.subcommands.get("go").expect("go");
        assert_eq!(go.full_cmd, ["go"]);
        // `usage()` names the command and then what it takes — `go` has a subcommand, so it
        // says so. The point is that the command's own name is in there at all.
        assert_eq!(go.usage, "go [SUBCOMMAND]");

        // And all the way down, which is what makes it a walk rather than one level.
        let fast = go.subcommands.get("fast").expect("fast");
        assert_eq!(fast.full_cmd, ["go", "fast"]);
        assert_eq!(fast.usage, "go fast");
    }

    #[test]
    #[cfg(feature = "clap")]
    fn a_delimited_default_becomes_the_values_clap_would_split_it_into() {
        // clap splits by the delimiter before anyone sees a value, defaults included, so the
        // joined string is not something the CLI ever holds. The spec has no delimiter — it has
        // a list, which says the same thing.
        //
        // mise's `--fs-events` is why: `default_value = "create,remove,rename,modify,metadata"`
        // beside `value_parser` listing those as its choices, so the recorded default was a
        // single value its own spec forbade.
        let cmd = clap::Command::new("test").arg(
            clap::Arg::new("events")
                .long("events")
                .value_delimiter(',')
                .action(clap::ArgAction::Append)
                .value_parser(["a", "b", "c"])
                .default_value("a,b"),
        );
        let spec = Spec::from(&cmd);
        let flag = spec.cmd.flags.iter().find(|f| f.name == "events").unwrap();
        assert_eq!(flag.default, ["a", "b"]);

        // And without a delimiter the value is whatever was written, commas and all: a path list
        // is not every CLI's idea of a separator, so splitting on speculation would be worse.
        let cmd = clap::Command::new("test")
            .arg(clap::Arg::new("events").long("events").default_value("a,b"));
        let spec = Spec::from(&cmd);
        let flag = spec.cmd.flags.iter().find(|f| f.name == "events").unwrap();
        assert_eq!(flag.default, ["a,b"]);
    }

    #[test]
    fn multicall_round_trips() {
        let spec = Spec::parse(
            &Default::default(),
            r#"
name "busybox"
bin "busybox"
multicall #true
cmd "ls"
cmd "cat"
        "#,
        )
        .unwrap();
        assert!(spec.multicall);
        let emitted = spec.to_string();
        assert!(
            emitted.contains("multicall #true"),
            "lost on the way out: {emitted}"
        );
        let again: Spec = emitted.parse().unwrap();
        assert!(again.multicall);
    }

    #[test]
    fn a_declared_view_promotes_a_command_and_selected_globals() {
        let spec: Spec = r#"
name "aube"
bin "aube"
about_md "Host **markdown**"
before_help "host before"
before_long_help "host long before"
after_help "host after"
after_long_help "host long after"
example "aube host" header="host example"
flag "-v --verbose" global=#true
flag "--config <FILE>" global=#true
view "aubr" root="run" {
  global "--verbose"
}
cmd "run" help="Run a package script" {
  before_help "run before"
  before_long_help "run long before"
  after_help "run after"
  after_long_help "run long after"
  example "aubr task" header="run example"
  flag "--if-present"
  arg "[SCRIPT]"
  cmd "nested"
}
"#
        .parse()
        .unwrap();

        let rendered = spec.to_string();
        assert!(rendered.contains("view aubr root=run"), "{rendered}");
        let reparsed: Spec = rendered.parse().unwrap();
        let applet = reparsed.for_view("aubr").unwrap();
        assert_eq!(applet.name, "aubr");
        assert_eq!(applet.bin, "aubr");
        assert_eq!(applet.about.as_deref(), Some("Run a package script"));
        assert_eq!(applet.about_md, None);
        assert_eq!(applet.before_help.as_deref(), Some("run before"));
        assert_eq!(applet.before_help_long.as_deref(), Some("run long before"));
        assert_eq!(applet.after_help.as_deref(), Some("run after"));
        assert_eq!(applet.after_help_long.as_deref(), Some("run long after"));
        assert_eq!(applet.examples.len(), 1);
        assert_eq!(applet.examples[0].header.as_deref(), Some("run example"));
        assert!(applet.cmd.flags.iter().any(|flag| flag.name == "verbose"));
        assert!(
            applet
                .cmd
                .flags
                .iter()
                .any(|flag| flag.name == "if-present")
        );
        assert!(!applet.cmd.flags.iter().any(|flag| flag.name == "config"));
        assert!(applet.cmd.subcommands.contains_key("nested"));
        assert!(applet.views.is_empty());
        assert!(applet.to_string().contains("bin aubr"));
    }

    #[test]
    fn a_view_preserves_the_host_version_entry_policy() {
        let spec: Spec = r#"
bin "host"
version "1.2.3"
disable_version_flag #true
view "runner" root=run
cmd "run"
"#
        .parse()
        .unwrap();

        let view = spec.for_view("runner").unwrap();
        assert!(view.cmd.disable_version_flag);
        let emitted = view.to_string();
        assert!(emitted.contains("disable_version_flag #true"), "{emitted}");
        let reparsed: Spec = emitted.parse().unwrap();
        assert!(reparsed.cmd.disable_version_flag);
    }

    #[test]
    fn a_promoted_flag_shadows_every_carried_global_spelling() {
        let spec: Spec = r#"
bin "host"
flag "--color" global=#true negate="--no-color"
view "runner" root=run {
  global "--color"
}
cmd "run" {
  flag "--no-color"
}
"#
        .parse()
        .unwrap();

        let view = spec.for_view("runner").unwrap();
        assert_eq!(view.cmd.flags.len(), 1);
        assert_eq!(view.cmd.flags[0].long, ["no-color"]);
    }

    #[test]
    fn a_view_keeps_only_its_own_and_carried_global_completers() {
        let spec: Spec = r#"
bin "host"
flag "--host <HOST>" global=#true
flag "--carried <CARRIED>" global=#true
complete "host" run="host candidates"
complete "carried" run="carried candidates"
view "runner" root=run {
  global "--carried"
}
cmd "run" {
  arg "<HOST>"
  complete "host" run="view candidates"
}
"#
        .parse()
        .unwrap();

        let view = spec.for_view("runner").unwrap();
        assert_eq!(
            view.complete.get("host").unwrap().run.as_deref(),
            Some("view candidates")
        );
        assert_eq!(
            view.complete.get("carried").unwrap().run.as_deref(),
            Some("carried candidates")
        );
        assert!(view.cmd.complete.is_empty());
        assert_eq!(view.complete.len(), 2);
        assert_eq!(view.to_string().matches("complete ").count(), 2);
    }

    #[test]
    fn a_view_projects_groups_of_carried_globals() {
        let spec: Spec = r#"
bin "host"
flag "--json" global=#true
flag "--yaml" global=#true
flag "--toml" global=#true
group "format" "--json" "--yaml" "--toml" required=#true
view "all" root=run globals=#true
view "json" root=run {
  global "--json"
}
cmd "run"
"#
        .parse()
        .unwrap();

        let all = spec.for_view("all").unwrap();
        assert_eq!(all.cmd.groups.len(), 1);
        assert_eq!(all.cmd.groups[0].members, ["--json", "--yaml", "--toml"]);
        assert!(all.to_string().parse::<Spec>().is_ok());

        let json = spec.for_view("json").unwrap();
        assert!(json.cmd.groups.is_empty());
        assert!(
            json.cmd
                .flags
                .iter()
                .find(|flag| flag.name == "json")
                .unwrap()
                .required
        );
        assert!(json.to_string().parse::<Spec>().is_ok());
    }

    #[test]
    fn a_view_refuses_unknown_commands_and_non_global_carryovers() {
        let missing: Spec = "bin \"ex\"\nview \"x\" root=missing\n".parse().unwrap();
        assert!(
            missing
                .for_view("x")
                .unwrap_err()
                .to_string()
                .contains("missing")
        );

        let local: Spec =
            "bin \"ex\"\nflag \"--local\"\nview \"x\" root=go { global \"--local\" }\ncmd go\n"
                .parse()
                .unwrap();
        assert!(
            local
                .for_view("x")
                .unwrap_err()
                .to_string()
                .contains("not a root global")
        );
    }

    #[test]
    fn a_string_parsed_spec_reports_the_offending_line() {
        let err = "flag \"--verbose\"\nflag \"--json\" bogus_key=\"nope\"\n"
            .parse::<Spec>()
            .unwrap_err();
        let rendered = format!("{:?}", crate::miette::Error::from(err));
        assert!(
            rendered.contains("unsupported flag key bogus_key"),
            "{rendered}"
        );
        // The source text reaches the diagnostic, so the snippet shows the line the span
        // points at rather than a blank one.
        assert!(rendered.contains("flag \"--json\""), "{rendered}");
    }

    #[test]
    fn parse_str_with_path_resolves_relative_includes() {
        let dir = tempfile::tempdir().unwrap();
        let included = dir.path().join("shared.usage.kdl");
        std::fs::write(&included, "flagset \"common\" {\n  flag \"--shared\"\n}\n").unwrap();

        let spec_text = "include file=\"./shared.usage.kdl\"\nuse \"common\"\nflag \"--own\"\n";

        // Without a source path there is nothing for the include to be relative to.
        assert!(spec_text.parse::<Spec>().is_err());

        let spec =
            Spec::parse_str_with_path(spec_text, &dir.path().join("root.usage.kdl")).unwrap();
        let flags: Vec<_> = spec.cmd.flags.iter().map(|f| f.name.clone()).collect();
        assert_eq!(flags, vec!["shared".to_string(), "own".to_string()]);
    }

    #[test]
    fn parse_str_with_path_and_env_expands_nested_include_paths() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("shared");
        std::fs::create_dir(&shared).unwrap();
        std::fs::write(
            shared.join("common.usage.kdl"),
            "include file=\"${SHARED_ROOT}/flags.usage.kdl\"\nuse \"common\"\n",
        )
        .unwrap();
        std::fs::write(
            shared.join("flags.usage.kdl"),
            "flagset \"common\" {\n  flag \"--shared\"\n}\n",
        )
        .unwrap();
        let input = "include file=\"$CONFIG_ROOT/shared/common.usage.kdl\"\n";
        let env = HashMap::from([
            (
                "CONFIG_ROOT".to_string(),
                dir.path().to_string_lossy().into_owned(),
            ),
            (
                "SHARED_ROOT".to_string(),
                shared.to_string_lossy().into_owned(),
            ),
        ]);

        let spec =
            Spec::parse_str_with_path_and_env(input, &dir.path().join("mise-tasks/build"), &env)
                .unwrap();

        assert_eq!(spec.cmd.flags.len(), 1);
        assert_eq!(spec.cmd.flags[0].long, ["shared"]);
    }

    #[test]
    fn parse_str_with_path_and_env_rejects_an_undefined_include_variable() {
        let err = Spec::parse_str_with_path_and_env(
            "include file=\"$MISSING/shared.usage.kdl\"\n",
            Path::new("mise-tasks/build"),
            &HashMap::new(),
        )
        .unwrap_err();
        let rendered = format!("{:?}", crate::miette::Error::from(err));

        assert!(
            rendered.contains("undefined environment variable MISSING"),
            "{rendered}"
        );
    }

    #[test]
    fn include_environment_expansion_supports_braces_and_literal_dollars() {
        let env = HashMap::from([("ROOT".to_string(), "/project".to_string())]);

        assert_eq!(
            expand_include_env("$ROOT/${ROOT}/$$ROOT/assets/${}", &env).unwrap(),
            "/project//project/$ROOT/assets/${}"
        );
        assert!(expand_include_env("${ROOT", &env).is_err());
    }

    #[test]
    fn an_included_spec_can_enable_or_disable_multicall() {
        let dir = tempfile::tempdir().unwrap();
        let included = dir.path().join("included.usage.kdl");
        let root = dir.path().join("root.usage.kdl");

        std::fs::write(&included, "multicall #false\n").unwrap();
        std::fs::write(
            &root,
            "multicall #true\ninclude file=\"./included.usage.kdl\"\n",
        )
        .unwrap();
        let spec = Spec::parse_file(&root).unwrap();
        assert!(!spec.multicall);
        assert!(spec.to_string().contains("multicall #false"));

        std::fs::write(&included, "multicall #true\n").unwrap();
        std::fs::write(
            &root,
            "multicall #false\ninclude file=\"./included.usage.kdl\"\n",
        )
        .unwrap();
        let spec = Spec::parse_file(&root).unwrap();
        assert!(spec.multicall);
        assert!(spec.to_string().contains("multicall #true"));
    }

    #[test]
    #[cfg(feature = "clap")]
    fn multicall_comes_across_from_clap() {
        let cmd = clap::Command::new("busybox")
            .multicall(true)
            .subcommand(clap::Command::new("ls"))
            .subcommand(clap::Command::new("cat"));
        let spec = Spec::from(&cmd);
        assert!(spec.multicall);
        assert!(
            spec.to_string().contains("multicall #true"),
            "{}",
            spec.to_string()
        );

        let plain = clap::Command::new("ex").subcommand(clap::Command::new("ls"));
        assert!(!Spec::from(&plain).multicall);
    }

    macro_rules! extract_usage_tests {
        ($($name:ident: $input:expr, $expected:expr,)*) => {
        $(
            #[test]
            fn $name() {
                let result = extract_usage_from_comments($input);
                let expected = $expected.trim_start_matches('\n').trim_end();
                assert_eq!(result, expected);
            }
        )*
        }
    }

    extract_usage_tests! {
        test_extract_usage_from_comments_original_hash:
            r#"
#!/bin/bash
#USAGE bin "test"
#USAGE flag "--foo" help="test"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_original_double_slash:
            r#"
#!/usr/bin/env node
//USAGE bin "test"
//USAGE flag "--foo" help="test"
console.log("hello");
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_bracket_with_space:
            r#"
#!/bin/bash
# [USAGE] bin "test"
# [USAGE] flag "--foo" help="test"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_bracket_no_space:
            r#"
#!/bin/bash
#[USAGE] bin "test"
#[USAGE] flag "--foo" help="test"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_double_slash_bracket_with_space:
            r#"
#!/usr/bin/env node
// [USAGE] bin "test"
// [USAGE] flag "--foo" help="test"
console.log("hello");
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_double_slash_bracket_no_space:
            r#"
#!/usr/bin/env node
//[USAGE] bin "test"
//[USAGE] flag "--foo" help="test"
console.log("hello");
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_stops_at_gap:
            r#"
#!/bin/bash
#USAGE bin "test"
#USAGE flag "--foo" help="test"

#USAGE flag "--bar" help="should not be included"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_with_content_after_marker:
            r#"
#!/bin/bash
# [USAGE] bin "test"
# [USAGE] flag "--verbose" help="verbose mode"
# [USAGE] arg "input" help="input file"
echo "hello"
            "#,
            r#"
bin "test"
flag "--verbose" help="verbose mode"
arg "input" help="input file"
            "#,

        test_extract_usage_from_comments_double_colon_original:
            r#"
::USAGE bin "test"
::USAGE flag "--foo" help="test"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_double_colon_bracket_with_space:
            r#"
:: [USAGE] bin "test"
:: [USAGE] flag "--foo" help="test"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_double_colon_bracket_no_space:
            r#"
::[USAGE] bin "test"
::[USAGE] flag "--foo" help="test"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_double_colon_stops_at_gap:
            r#"
::USAGE bin "test"
::USAGE flag "--foo" help="test"

::USAGE flag "--bar" help="should not be included"
echo "hello"
            "#,
            r#"
bin "test"
flag "--foo" help="test"
            "#,

        test_extract_usage_from_comments_double_colon_with_content_after_marker:
            r#"
::USAGE bin "test"
::USAGE flag "--verbose" help="verbose mode"
::USAGE arg "input" help="input file"
echo "hello"
            "#,
            r#"
bin "test"
flag "--verbose" help="verbose mode"
arg "input" help="input file"
            "#,

        test_extract_usage_from_comments_double_colon_bracket_with_space_multiple_lines:
            r#"
:: [USAGE] bin "myapp"
:: [USAGE] flag "--config <file>" help="config file"
:: [USAGE] flag "--verbose" help="verbose output"
:: [USAGE] arg "input" help="input file"
:: [USAGE] arg "[output]" help="output file" required=#false
echo "done"
            "#,
            r#"
bin "myapp"
flag "--config <file>" help="config file"
flag "--verbose" help="verbose output"
arg "input" help="input file"
arg "[output]" help="output file" required=#false
            "#,

        test_extract_usage_from_comments_empty:
            r#"
#!/bin/bash
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_lowercase_usage:
            r#"
#!/bin/bash
#usage bin "test"
#usage flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_mixed_case_usage:
            r#"
#!/bin/bash
#Usage bin "test"
#Usage flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_space_before_usage:
            r#"
#!/bin/bash
# USAGE bin "test"
# USAGE flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_double_slash_lowercase:
            r#"
#!/usr/bin/env node
//usage bin "test"
//usage flag "--foo" help="test"
console.log("hello");
            "#,
            "",

        test_extract_usage_from_comments_double_slash_mixed_case:
            r#"
#!/usr/bin/env node
//Usage bin "test"
//Usage flag "--foo" help="test"
console.log("hello");
            "#,
            "",

        test_extract_usage_from_comments_double_slash_space_before_usage:
            r#"
#!/usr/bin/env node
// USAGE bin "test"
// USAGE flag "--foo" help="test"
console.log("hello");
            "#,
            "",

        test_extract_usage_from_comments_bracket_lowercase:
            r#"
#!/bin/bash
#[usage] bin "test"
#[usage] flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_bracket_mixed_case:
            r#"
#!/bin/bash
#[Usage] bin "test"
#[Usage] flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_bracket_space_lowercase:
            r#"
#!/bin/bash
# [usage] bin "test"
# [usage] flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_double_colon_lowercase:
            r#"
::usage bin "test"
::usage flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_double_colon_mixed_case:
            r#"
::Usage bin "test"
::Usage flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_double_colon_space_before_usage:
            r#"
:: USAGE bin "test"
:: USAGE flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_double_colon_bracket_lowercase:
            r#"
::[usage] bin "test"
::[usage] flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_double_colon_bracket_mixed_case:
            r#"
::[Usage] bin "test"
::[Usage] flag "--foo" help="test"
echo "hello"
            "#,
            "",

        test_extract_usage_from_comments_double_colon_bracket_space_lowercase:
            r#"
:: [usage] bin "test"
:: [usage] flag "--foo" help="test"
echo "hello"
            "#,
            "",
    }

    #[test]
    fn test_spec_with_examples() {
        let spec = Spec::parse(
            &Default::default(),
            r#"
name "demo"
bin "demo"
example "demo --help" header="Getting help" help="Display help information"
example "demo --version" header="Check version"
        "#,
        )
        .unwrap();

        assert_eq!(spec.examples.len(), 2);

        assert_eq!(spec.examples[0].code, "demo --help");
        assert_eq!(spec.examples[0].header, Some("Getting help".to_string()));
        assert_eq!(
            spec.examples[0].help,
            Some("Display help information".to_string())
        );

        assert_eq!(spec.examples[1].code, "demo --version");
        assert_eq!(spec.examples[1].header, Some("Check version".to_string()));
        assert_eq!(spec.examples[1].help, None);
    }

    #[test]
    fn test_spec_examples_display() {
        let spec = Spec::parse(
            &Default::default(),
            r#"
name "demo"
bin "demo"
example "demo --help" header="Getting help" help="Show help"
example "demo --version"
        "#,
        )
        .unwrap();

        let output = format!("{}", spec);
        assert!(
            output.contains("example \"demo --help\" header=\"Getting help\" help=\"Show help\"")
        );
        assert!(output.contains("example \"demo --version\""));
    }

    #[test]
    fn test_parse_script_str() {
        let spec = Spec::parse_script_str(
            r#"
#!/bin/bash
#USAGE bin "test"
#USAGE flag "--foo" help="test"
echo "hello"
            "#,
        )
        .unwrap();

        assert_eq!(spec.bin, "test");
        assert_eq!(spec.name, "test");
        assert_eq!(spec.cmd.flags.len(), 1);
        assert_eq!(spec.cmd.flags[0].long, ["foo"]);
    }

    #[test]
    fn test_parse_script_str_rejects_relative_includes() {
        let err = Spec::parse_script_str(r#"#USAGE include file="relative.usage.kdl""#)
            .expect_err("relative includes need a source path");

        match err {
            UsageErr::InvalidInput(msg, _, _) => {
                assert_eq!(msg, "relative includes require a source file");
            }
            err => panic!("unexpected error: {err:?}"),
        }
    }

    #[test]
    fn test_include_does_not_infer_metadata_from_included_filename() {
        let dir = tempfile::tempdir().unwrap();
        let included = dir.path().join("overrides.usage.kdl");
        let root = dir.path().join("my-script.usage.kdl");
        std::fs::write(&included, "").unwrap();
        std::fs::write(&root, "include file=\"./overrides.usage.kdl\"\n").unwrap();

        let spec = Spec::parse_file(&root).unwrap();

        assert_eq!(spec.name, "my-script.usage.kdl");
        assert_eq!(spec.bin, "my-script.usage.kdl");
        assert!(spec.cmd.name.is_empty());
    }

    #[test]
    fn resolving_mounts_replaces_the_unresolved_synopsis() {
        let mut spec: Spec = "bin ex\nmount run=tasks synopsis=\"[TASK] [ARGS]…\""
            .parse()
            .unwrap();
        assert!(spec.cmd.usage.contains("[TASK] [ARGS]…"));
        spec.resolve_mount_outputs(&HashMap::from([(
            "tasks".to_string(),
            "cmd build".to_string(),
        )]))
        .unwrap();
        assert!(spec.cmd.mounts.is_empty());
        assert_eq!(spec.cmd.usage, "[SUBCOMMAND]");
        assert_eq!(spec.cmd.subcommands["build"].usage, "build");
        let json = serde_json::to_value(&spec).unwrap();
        assert_eq!(json["cmd"]["usage"], "[SUBCOMMAND]");
    }

    #[test]
    fn a_view_of_a_mounted_command_keeps_its_completers() {
        let mut spec: Spec = r#"
bin ex
flag "--carried <CARRIED>" global=#true
flag "--pick <tool>" global=#true
complete "carried" run="carried candidates"
complete "tool" run="host-tools"
view "owner" root="run own" {
    global "--carried"
}
view "bare" root="run bare" {
    global "--carried"
    global "--pick"
}
cmd run {
    mount run=tasks
}
"#
        .parse()
        .unwrap();
        let mounted = r#"
cmd own {
    arg "<tool>"
    complete "tool" run="task-tools"
}
cmd bare {
    arg "<tool>"
}
"#;
        spec.resolve_mount_outputs(&HashMap::from([("tasks".to_string(), mounted.to_string())]))
            .unwrap();
        fn run_of(view: &Spec, arg: &SpecArg) -> Option<String> {
            view.completer(&view.cmd, arg)
                .and_then(|complete| complete.run.clone())
        }
        fn flag_arg<'a>(view: &'a Spec, long: &str) -> &'a SpecArg {
            let flag = view.cmd.flags.iter().find(|flag| flag.long == [long]);
            flag.and_then(|flag| flag.arg.as_ref()).unwrap()
        }

        // The promoted command's own completer, and the carried flag's, both still answer.
        let view = spec.for_view("owner").unwrap();
        assert_eq!(
            run_of(&view, &view.cmd.args[0]).as_deref(),
            Some("task-tools")
        );
        let carried = flag_arg(&view, "carried");
        assert_eq!(
            run_of(&view, carried).as_deref(),
            Some("carried candidates")
        );
        let emitted = view.to_string();
        assert_eq!(emitted.matches("complete tool").count(), 1, "{emitted}");
        emitted.parse::<Spec>().unwrap();

        // A carried `--pick <tool>` keeps the host's completer for itself, without lending it to
        // the mounted command's own `<tool>`, which declares none.
        let view = spec.for_view("bare").unwrap();
        assert_eq!(run_of(&view, &view.cmd.args[0]), None);
        assert_eq!(
            run_of(&view, flag_arg(&view, "pick")).as_deref(),
            Some("host-tools")
        );
        assert_eq!(
            run_of(&view, flag_arg(&view, "carried")).as_deref(),
            Some("carried candidates")
        );
        view.to_string().parse::<Spec>().unwrap();
    }

    #[test]
    fn mounted_commands_do_not_inherit_top_level_completers_by_name() {
        let mut spec: Spec = r#"
bin ex
complete "tool" run="host-tools"
cmd install {
    arg "<tool>"
}
cmd run {
    mount run=tasks
}
"#
        .parse()
        .unwrap();
        let mounted = r#"
cmd plain {
    arg "<tool>"
    cmd nested {
        arg "<tool>"
    }
}
cmd own {
    arg "<tool>"
    complete "tool" run="task-tools"
}
cmd inline {
    arg "<tool>" {
        complete run="inline-tools"
    }
}
"#;
        spec.resolve_mount_outputs(&HashMap::from([("tasks".to_string(), mounted.to_string())]))
            .unwrap();
        let run_of = |path: &[&str]| {
            let mut cmd = &spec.cmd;
            for name in path {
                cmd = &cmd.subcommands[*name];
            }
            spec.completer(cmd, &cmd.args[0])
                .and_then(|complete| complete.run.as_deref())
        };

        // The host's own commands keep the host's completer.
        assert_eq!(run_of(&["install"]), Some("host-tools"));
        // A mounted command's `<tool>` is somebody else's, at any depth.
        assert_eq!(run_of(&["run", "plain"]), None);
        assert_eq!(run_of(&["run", "plain", "nested"]), None);
        // What the mounted command declares for itself still applies.
        assert_eq!(run_of(&["run", "own"]), Some("task-tools"));
        assert_eq!(run_of(&["run", "inline"]), Some("inline-tools"));
    }

    #[test]
    fn injected_nested_mounts_ignore_the_mounted_specs_root_default() {
        let mut spec: Spec = "mount run=outer".parse().unwrap();
        let outputs = HashMap::from([
            (
                "outer".to_string(),
                "default_subcommand run\nmount run=nested\ncmd run".to_string(),
            ),
            ("nested".to_string(), "cmd leaf".to_string()),
        ]);

        spec.resolve_mount_outputs(&outputs).unwrap();

        assert!(spec.cmd.subcommands.contains_key("leaf"));
    }

    #[test]
    fn restamping_a_grafted_tree_matches_writing_it_out_and_reading_it_back() {
        // The claim the whole thing rests on: grafting a command in and restamping produces the
        // tree a spec declaring the same commands would have parsed to. If it ever stops being
        // true, the cheap path is silently wrong rather than slow.
        let host: Spec =
            "name \"host\"\nbin \"host\"\ncmd \"plugins\" {\n  external_subcommand #true\n}\n"
                .parse()
                .unwrap();
        let plugin: Spec =
            "name \"formatter\"\nbin \"formatter\"\narg \"[path]\"\ncmd \"check\" {\n  flag \"--fix\"\n}\n"
                .parse()
                .unwrap();

        let mut grafted = host.clone();
        grafted
            .cmd
            .subcommands
            .get_mut("plugins")
            .unwrap()
            .subcommands
            .insert("formatter".to_string(), plugin.cmd.clone());
        grafted.restamp();

        let reparsed: Spec = grafted.to_string().parse().unwrap();
        let path = |spec: &Spec, words: &[&str]| {
            let mut cmd = &spec.cmd;
            for word in words {
                cmd = cmd.find_subcommand(word).unwrap();
            }
            (cmd.full_cmd.clone(), cmd.usage.clone())
        };
        for words in [
            &[][..],
            &["plugins"],
            &["plugins", "formatter"],
            &["plugins", "formatter", "check"],
        ] {
            assert_eq!(
                path(&grafted, words),
                path(&reparsed, words),
                "at {words:?}"
            );
        }

        // Specifically: the plugin no longer claims to be a root, and its new parent has
        // learned that it takes a subcommand at all.
        assert_eq!(
            path(&grafted, &["plugins", "formatter"]).0,
            ["plugins", "formatter"]
        );
        assert!(
            path(&grafted, &["plugins"]).1.contains("[SUBCOMMAND]"),
            "{:?}",
            path(&grafted, &["plugins"]).1
        );
        // And the memoized lookup answers for what is there now, aliases included.
        assert!(
            grafted
                .cmd
                .find_subcommand("plugins")
                .unwrap()
                .find_subcommand("formatter")
                .is_some()
        );
    }
}

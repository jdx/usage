//! An environment variable a command reads that is not the value of any flag or argument.
//!
//! ```kdl
//! cmd "shell" help="Open a shell in the worktree" {
//!     env "SHELL" help="The program to open" default_note="bash"
//! }
//! ```
//!
//! `flag … env="X"` documents a variable that supplies a flag's value, and a `config` property
//! documents a setting of the whole program. Neither fits a variable that one command reads to
//! decide how it behaves: binding it to an invented flag adds a surface nobody asked for, and a
//! root `config` property lists it on every command, including the ones that never read it.
//!
//! Declaring one is documentation and nothing more. Usage never reads the variable: the program
//! does. What the declaration buys is that the variable shows on the command's page, is in the
//! spec's JSON, and counts as known for [`unknown_env`](crate::SpecUnknownEnv).

use crate::kdl::{KdlNode, KdlValue};
use serde::Serialize;

use crate::error::Result;
use crate::spec::context::ParsingContext;
use crate::spec::helpers::{NodeHelper, string_entry};
use crate::spec::is_false;

/// An environment variable a command reads directly.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct SpecEnv {
    /// The variable's name, spelled in full: `SHELL`, `TOOL_HOME`.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_long: Option<String>,
    /// What the command does when the variable is unset, in prose: `bash`, `~/.tool`.
    ///
    /// A note rather than a value, because usage does not supply it. The program falls back on
    /// its own, and this only says what that fallback is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<String>,
    /// Keep it out of generated docs. It still counts as known for `unknown_env`.
    #[serde(skip_serializing_if = "is_false")]
    pub hide: bool,
}

impl SpecEnv {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn help_long(mut self, help: impl Into<String>) -> Self {
        self.help_long = Some(help.into());
        self
    }

    pub fn default_note(mut self, note: impl Into<String>) -> Self {
        self.default_note = Some(note.into());
        self
    }

    pub fn deprecated(mut self, message: impl Into<String>) -> Self {
        self.deprecated = Some(message.into());
        self
    }

    pub fn hide(mut self, hide: bool) -> Self {
        self.hide = hide;
        self
    }

    pub(crate) fn parse(ctx: &ParsingContext, node: &NodeHelper) -> Result<Self> {
        node.ensure_arg_len(1..=1)?;
        let entry = node.arg(0)?;
        let name = entry.ensure_string()?;
        // A name the environment cannot hold would document a variable nobody can set.
        if name.is_empty() || name.contains('=') || name.contains('\0') {
            bail_parse!(
                ctx,
                entry.entry.span(),
                "{name:?} is not an environment variable name"
            );
        }
        node.ensure_props_unrepeated(&[
            "help",
            "long_help",
            "help_long",
            "default_note",
            "deprecated",
            "hide",
        ])?;
        let mut env = Self::new(name);
        for (k, v) in node.props() {
            match k {
                "help" => env.help = Some(v.ensure_string()?),
                "long_help" | "help_long" => env.help_long = Some(v.ensure_string()?),
                "default_note" => env.default_note = Some(v.ensure_string()?),
                "deprecated" => {
                    env.deprecated = match v.value {
                        KdlValue::Bool(true) => Some("deprecated".to_string()),
                        KdlValue::Bool(false) => None,
                        _ => Some(v.ensure_string()?),
                    }
                }
                "hide" => env.hide = v.ensure_bool()?,
                k => bail_parse!(ctx, v.entry.span(), "unsupported env key {k}"),
            }
        }
        if !node.children().is_empty() {
            bail_parse!(
                ctx,
                node.span(),
                "env takes properties, not child nodes, as in env \"{}\" help=\"…\"",
                env.name
            );
        }
        Ok(env)
    }
}

impl From<&SpecEnv> for KdlNode {
    fn from(env: &SpecEnv) -> KdlNode {
        let mut node = KdlNode::new("env");
        node.push(string_entry(None, &env.name));
        if let Some(help) = &env.help {
            node.push(string_entry(Some("help"), help));
        }
        if let Some(help_long) = &env.help_long {
            node.push(string_entry(Some("long_help"), help_long));
        }
        if let Some(note) = &env.default_note {
            node.push(string_entry(Some("default_note"), note));
        }
        if let Some(deprecated) = &env.deprecated {
            node.push(string_entry(Some("deprecated"), deprecated));
        }
        if env.hide {
            node.push(crate::kdl::KdlEntry::new_prop("hide", true));
        }
        node
    }
}

#[cfg(test)]
mod tests {
    use crate::Spec;

    #[test]
    fn declared_on_a_command_and_at_the_root() {
        let spec: Spec = r#"
            name "ex"
            env "EX_HOME" help="Where ex keeps its state"
            cmd "shell" {
                env "SHELL" help="The program to open" default_note="bash"
            }
        "#
        .parse()
        .unwrap();
        assert_eq!(spec.cmd.envs[0].name, "EX_HOME");
        let shell = &spec.cmd.subcommands["shell"].envs[0];
        assert_eq!(shell.name, "SHELL");
        assert_eq!(shell.help.as_deref(), Some("The program to open"));
        assert_eq!(shell.default_note.as_deref(), Some("bash"));
    }

    #[test]
    fn round_trips_through_kdl() {
        let spec: Spec = r#"
            name "ex"
            env "EX_HOME" help="Where ex keeps its state" hide=#true
            cmd "run" {
                env "TOOL_HOME" help="Sessions" long_help="More" default_note="~/.tool" deprecated="Use EX_HOME"
            }
        "#
        .parse()
        .unwrap();
        let kdl = spec.to_string();
        let again: Spec = kdl.parse().unwrap();
        assert_eq!(again.cmd.envs, spec.cmd.envs, "{kdl}");
        assert_eq!(
            again.cmd.subcommands["run"].envs, spec.cmd.subcommands["run"].envs,
            "{kdl}"
        );
        assert!(again.cmd.envs[0].hide);
    }

    #[test]
    fn an_include_adds_to_the_variables_rather_than_replacing_them() {
        let dir = tempfile::tempdir().unwrap();
        let common = dir.path().join("common.usage.kdl");
        let root = dir.path().join("ex.usage.kdl");
        std::fs::write(
            &common,
            "env \"EX_CACHE\" help=\"Shared\"\nenv \"EX_HOME\" help=\"From the include\"\n",
        )
        .unwrap();
        std::fs::write(
            &root,
            "bin \"ex\"\nenv \"EX_HOME\" help=\"From the host\"\nenv \"EX_LOG\"\ninclude file=\"./common.usage.kdl\"\n",
        )
        .unwrap();

        let spec = Spec::parse_file(&root).unwrap();

        let envs: Vec<_> = spec
            .cmd
            .envs
            .iter()
            .map(|env| (env.name.as_str(), env.help.as_deref()))
            .collect();
        assert_eq!(
            envs,
            [
                ("EX_LOG", None),
                ("EX_CACHE", Some("Shared")),
                ("EX_HOME", Some("From the include")),
            ]
        );
    }

    #[test]
    fn refuses_what_it_does_not_understand() {
        for (spec, needle) in [
            (
                "cmd \"a\" {\n    env \"X\" bogus=\"y\"\n}\n",
                "unsupported env key bogus",
            ),
            (
                "cmd \"a\" {\n    env \"\"\n}\n",
                "not an environment variable name",
            ),
            (
                "cmd \"a\" {\n    env \"A=B\"\n}\n",
                "not an environment variable name",
            ),
            (
                "cmd \"a\" {\n    env \"X\" {\n        help \"y\"\n    }\n}\n",
                "not child nodes",
            ),
            ("cmd \"a\" {\n    env\n}\n", ""),
        ] {
            let err = format!("name \"ex\"\n{spec}").parse::<Spec>().unwrap_err();
            assert!(format!("{err:?}").contains(needle), "{spec}: {err:?}");
        }
    }
}

#[cfg(test)]
extern crate insta;
extern crate log;

pub use crate::parse::{Parser, available_flags, parse};
pub use crate::spec::Spec;
pub use crate::spec::admonition::{SpecAdmonition, SpecAdmonitionKind};
pub use crate::spec::arg::{SpecArg, SpecDoubleDashChoices, SpecRequiredIfEq};
pub use crate::spec::builder::{SpecArgBuilder, SpecCommandBuilder, SpecFlagBuilder};
pub use crate::spec::choices::{SpecChoice, SpecChoiceAlias, SpecChoices};
pub use crate::spec::clause::SpecClause;
pub use crate::spec::cmd::SpecCommand;
pub use crate::spec::complete::SpecComplete;
pub use crate::spec::effect::SpecCommandEffect;
pub use crate::spec::env::SpecEnv;
pub use crate::spec::exit_code::{SpecExitCode, effective_exit_codes, effective_exit_codes_ref};
pub use crate::spec::flag::{SpecDefaultIf, SpecFlag, SpecFlagAction, SpecRequiresIf};
pub use crate::spec::flagset::{SpecFlagSet, SpecUse};
pub use crate::spec::group::SpecGroup;
pub use crate::spec::mount::SpecMount;
pub use crate::spec::output::{
    Framing, Selector, SpecOutput, effective_outputs, effective_outputs_ref, effective_select,
    effective_select_ref,
};
pub use crate::spec::unknown_env::SpecUnknownEnv;
pub use crate::spec::unknown_flags::UnknownFlags;
pub use crate::spec::view::SpecView;
pub use crate::warn::{Warning, WarningKind};

#[macro_use]
#[allow(unused_assignments)] // Fields in struct variants are read by derive macros
pub mod error;
mod case;
#[doc(hidden)]
pub mod kdl;
pub mod miette;
#[macro_use]
mod enum_value;
#[macro_use]
pub mod macros;
pub mod complete;
pub mod spec;
pub use error::Result;

#[cfg(any(feature = "docs", feature = "cli-help"))]
pub mod docs;
pub mod go;
pub mod help_template;
pub mod parse;
pub mod sdk;
pub mod sh;
#[doc(hidden)]
pub mod shell_words;
pub(crate) mod string;
#[cfg(test)]
mod test;
pub mod warn;

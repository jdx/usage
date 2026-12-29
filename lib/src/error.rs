use crate::kdl;
use crate::miette::{NamedSource, SourceSpan};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("invalid enum value `{0}`")]
pub struct EnumParseError(pub String);

/// Everything that can go wrong reading a spec or a command line against one.
///
/// `#[non_exhaustive]`, so a caller matching on it needs a `_` arm. That is the point:
/// this enum grows every time the spec learns to say something new — `MissingGroup`
/// arrived with groups, `ArgRequiresDoubleDash` with `double_dash` — and without this
/// each one is a major release for everyone downstream.
///
/// With the `jdx-err` feature enabled, this implements `jdx_err::Diagnostic` so applications can
/// pass it directly to their jdx-err reporter. With the `miette` feature enabled, this implements
/// `miette::Diagnostic` for legacy miette reporters. Both features are disabled by default.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum UsageErr {
    #[error("Invalid flag `{token}`: {reason}")]
    InvalidFlag {
        token: String,
        reason: String,
        span: SourceSpan,
        input: String,
    },

    #[error("Missing required flag: --{0} <{0}>")]
    MissingFlag(String),

    #[error("Flag --{0} cannot be used multiple times")]
    DuplicateFlag(String),

    /// A required group had none of its members given.
    ///
    /// Its own variant rather than a [`UsageErr::MissingFlag`] holding a sentence,
    /// because there is no one flag to name: the group is the thing that was not
    /// satisfied, and a caller that renders errors itself needs the members as members.
    #[error("Missing one of the required flags in group {group}: {members}")]
    MissingGroup { group: String, members: String },

    #[error("Invalid usage config")]
    InvalidInput(String, SourceSpan, NamedSource<String>),

    #[error("Invalid usage spec: {0}")]
    InvalidSpec(String),

    #[error("Missing required arg: <{0}>")]
    MissingArg(String),

    #[error("Missing required arg <{arg}> in clause {clause} instance {instance}")]
    MissingClauseArg {
        clause: String,
        instance: usize,
        arg: String,
    },

    /// A command that declares `subcommand_required` was given none.
    ///
    /// The spec could say this and the parser did not read it, so `mise generate` — which
    /// declares it — parsed as though it were a complete invocation. usage-argv and clap both
    /// refuse it.
    #[error("`{0}` needs a subcommand: one of {1}")]
    MissingSubcommand(String, String),

    #[error("Argument <{0}> can only be set after a `--` separator")]
    ArgRequiresDoubleDash(String),

    #[error("{0}")]
    Help(String),

    #[error("{0}")]
    Version(String),

    #[error("Invalid usage config: {0}")]
    Miette(#[from] crate::miette::MietteError),

    #[error(transparent)]
    IO(#[from] std::io::Error),

    #[error(transparent)]
    Strum(#[from] EnumParseError),

    #[error(transparent)]
    FromUtf8Error(#[from] std::string::FromUtf8Error),

    #[cfg(feature = "tera")]
    #[error(transparent)]
    TeraError(#[from] tera::Error),

    #[error(transparent)]
    KdlError(#[from] kdl::KdlError),

    /// A file the spec model was asked to read could not be read.
    ///
    /// Carries the path as well as the io error: "No such file or directory" on its own
    /// names nothing, and this is reported for spec files given on a command line.
    #[error("{0}\nFile: {1}")]
    FileError(std::io::Error, std::path::PathBuf),

    /// A `run=` script could not be run, exited non-zero, or produced output usage
    /// could not read. The message names the shell and the script.
    #[error("{0}")]
    ShellError(String),

    #[error("Variadic argument <{name}> requires at least {min} value(s), got {got}")]
    VarArgTooFew {
        name: String,
        min: usize,
        got: usize,
    },

    #[error("Variadic argument <{name}> accepts at most {max} value(s), got {got}")]
    VarArgTooMany {
        name: String,
        max: usize,
        got: usize,
    },

    #[error("Variadic flag --{name} requires at least {min} value(s), got {got}")]
    VarFlagTooFew {
        name: String,
        min: usize,
        got: usize,
    },

    #[error("Variadic flag --{name} accepts at most {max} value(s), got {got}")]
    VarFlagTooMany {
        name: String,
        max: usize,
        got: usize,
    },

    #[error("Invalid file path: {0}")]
    InvalidPath(String),

    #[error("Invalid spec view: {0}")]
    InvalidView(String),

    /// A command's `output`/`select` declarations do not agree with each other, or with
    /// the flags around them. Spanless like [`UsageErr::InvalidView`], because selection
    /// is resolved once the whole document is read — a `select` may name a flag declared
    /// on an ancestor, so the node spans are long gone by the time it can be checked.
    #[error("Invalid output declaration: {0}")]
    InvalidOutput(String),

    #[error("Invalid value for {name}: {value}: {reason}")]
    InvalidValue {
        name: String,
        value: String,
        reason: String,
    },

    #[error("Unsupported shell: {0}")]
    UnsupportedShell(String),

    #[error("No injected output was provided for mount command: {0}")]
    MissingMountOutput(String),

    /// Variables under the spec's `unknown_env` prefix that nothing declares, all of them at
    /// once: a deployment with two typos should not need two restarts to find them.
    #[error(
        "Unknown environment variable{} under {prefix}: {}",
        if names.len() == 1 { "" } else { "s" },
        names.join(", ")
    )]
    UnknownEnv { prefix: String, names: Vec<String> },
}
pub type Result<T> = std::result::Result<T, UsageErr>;

impl UsageErr {
    fn code_name(&self) -> Option<&'static str> {
        match self {
            Self::FileError(..) => Some("usage::file"),
            Self::ShellError(..) => Some("usage::shell"),
            _ => None,
        }
    }

    pub(crate) fn render(&self) -> String {
        let rendered = match self {
            Self::InvalidInput(message, span, source) => crate::miette::render_source(
                "Invalid usage config",
                source.name(),
                source.inner(),
                *span,
                message,
                None,
            ),
            Self::InvalidFlag {
                reason,
                span,
                input,
                ..
            } => crate::miette::render_source(&self.to_string(), "", input, *span, reason, None),
            Self::KdlError(error) => error.render(),
            _ => self.to_string(),
        };
        if let Some(code) = self.code_name() {
            format!("  {code}\n\n{rendered}")
        } else {
            rendered
        }
    }
}

#[cfg(feature = "jdx-err")]
impl ::jdx_err::Diagnostic for UsageErr {
    fn code(&self) -> Option<std::borrow::Cow<'_, str>> {
        self.code_name().map(std::borrow::Cow::Borrowed)
    }

    fn severity(&self) -> ::jdx_err::Severity {
        match self {
            Self::KdlError(error) => error.severity(),
            _ => ::jdx_err::Severity::Error,
        }
    }

    fn help(&self) -> Option<std::borrow::Cow<'_, str>> {
        match self {
            Self::KdlError(error) => error.help(),
            _ => None,
        }
    }

    fn labels(&self) -> Vec<::jdx_err::Label> {
        match self {
            Self::InvalidInput(message, span, source) => vec![
                ::jdx_err::Label::primary(
                    ::jdx_err::Span::new(span.offset(), span.len()),
                    message.as_str(),
                )
                .with_source(::jdx_err::Source::new(
                    source.name(),
                    source.inner().as_str(),
                )),
            ],
            Self::InvalidFlag {
                reason,
                span,
                input,
                ..
            } => vec![
                ::jdx_err::Label::primary(
                    ::jdx_err::Span::new(span.offset(), span.len()),
                    reason.as_str(),
                )
                .with_source(::jdx_err::Source::new("", input.as_str())),
            ],
            Self::KdlError(error) => error.labels(),
            _ => Vec::new(),
        }
    }

    fn related(&self) -> Vec<&dyn ::jdx_err::Diagnostic> {
        match self {
            Self::KdlError(error) => error.related(),
            _ => Vec::new(),
        }
    }

    fn diagnostic_source(&self) -> Option<&dyn ::jdx_err::Diagnostic> {
        match self {
            Self::KdlError(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(feature = "miette")]
impl ::miette::Diagnostic for UsageErr {
    fn code<'a>(&'a self) -> Option<Box<dyn std::fmt::Display + 'a>> {
        self.code_name()
            .map(|code| Box::new(code) as Box<dyn std::fmt::Display>)
    }

    fn source_code(&self) -> Option<&dyn ::miette::SourceCode> {
        match self {
            Self::InvalidInput(_, _, source) => Some(source),
            Self::InvalidFlag { input, .. } => Some(input),
            _ => None,
        }
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = ::miette::LabeledSpan> + '_>> {
        let (span, label) = match self {
            Self::InvalidInput(message, span, _) => (*span, message.as_str()),
            Self::InvalidFlag { reason, span, .. } => (*span, reason.as_str()),
            _ => return None,
        };
        let label = ::miette::LabeledSpan::at(span.offset()..span.offset() + span.len(), label);
        Some(Box::new(std::iter::once(label)))
    }

    fn related<'a>(
        &'a self,
    ) -> Option<Box<dyn Iterator<Item = &'a dyn ::miette::Diagnostic> + 'a>> {
        match self {
            Self::KdlError(error) => Some(Box::new(
                error
                    .diagnostics
                    .iter()
                    .map(|diagnostic| diagnostic as &dyn ::miette::Diagnostic),
            )),
            _ => None,
        }
    }
}

#[macro_export]
macro_rules! bail_parse {
    ($ctx:expr, $span:expr, $fmt:literal) => {{
        let span: $crate::miette::SourceSpan = ($span.offset(), $span.len()).into();
        let msg = format!($fmt);
        let err = $ctx.build_err(msg, span);
        return std::result::Result::Err(err);
    }};
    ($ctx:expr, $span:expr, $fmt:literal, $($arg:tt)*) => {{
        let span: $crate::miette::SourceSpan = ($span.offset(), $span.len()).into();
        let msg = format!($fmt, $($arg)*);
        let err = $ctx.build_err(msg, span);
        return std::result::Result::Err(err);
    }};
}

#[cfg(test)]
mod tests {
    use super::UsageErr;

    #[test]
    fn native_renderer_preserves_diagnostic_codes() {
        let file = UsageErr::FileError(
            std::io::Error::new(std::io::ErrorKind::NotFound, "missing"),
            "missing.kdl".into(),
        );
        assert!(file.render().contains("usage::file"));
        assert!(
            UsageErr::ShellError("failed".into())
                .render()
                .contains("usage::shell")
        );
    }

    #[cfg(feature = "jdx-err")]
    #[test]
    fn jdx_err_interop_preserves_diagnostic_metadata() {
        use ::jdx_err::{Diagnostic, DiagnosticExt};

        let shell_err = UsageErr::ShellError("failed".into());
        assert_eq!(shell_err.code().as_deref(), Some("usage::shell"));
        let report = shell_err.into_report();
        assert_eq!(report.get_code(), Some("usage::shell"));

        let file_err = UsageErr::FileError(
            std::io::Error::new(std::io::ErrorKind::NotFound, "missing"),
            "missing.kdl".into(),
        );
        assert_eq!(file_err.code().as_deref(), Some("usage::file"));

        let invalid_input = UsageErr::InvalidInput(
            "expected string".into(),
            crate::miette::SourceSpan::from(5..10),
            crate::miette::NamedSource::new("spec.kdl", "name 12345".into()),
        );
        let labels = invalid_input.labels();
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].span, ::jdx_err::Span::new(5, 5));
        assert_eq!(labels[0].message.as_deref(), Some("expected string"));
        let src = labels[0].source.as_ref().expect("source attached");
        assert_eq!(src.name(), "spec.kdl");
        assert_eq!(src.text(), "name 12345");

        let invalid_flag = UsageErr::InvalidFlag {
            token: "--bad".into(),
            reason: "unknown flag".into(),
            span: crate::miette::SourceSpan::from(0..5),
            input: "--bad".into(),
        };
        let labels = invalid_flag.labels();
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].span, ::jdx_err::Span::new(0, 5));
        assert_eq!(labels[0].message.as_deref(), Some("unknown flag"));
        assert_eq!(
            labels[0].source.as_ref().expect("source attached").text(),
            "--bad"
        );
    }

    #[cfg(feature = "jdx-err")]
    #[test]
    fn jdx_err_interop_preserves_kdl_syntax_diagnostics() {
        use ::jdx_err::{Diagnostic, DiagnosticExt};

        let source = "name broken\nflag --output {\n  arg \"unterminated\n}\n";
        let error = source.parse::<crate::Spec>().unwrap_err();

        assert_eq!(error.severity(), ::jdx_err::Severity::Error);
        assert!(
            error
                .help()
                .as_deref()
                .is_some_and(|h| h.contains("You can make a string multi-line"))
        );
        let labels = error.labels();
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].message.as_deref(), Some("not quoted string"));
        let src = labels[0].source.as_ref().expect("source attached");
        assert_eq!(src.text(), source);
        let loc = src.line_col(labels[0].span.offset);
        assert_eq!(loc.line, 3);
        assert_eq!(loc.column, 7);

        let report = error.into_report();
        assert_eq!(report.labels().len(), 1);
    }

    #[cfg(feature = "jdx-err")]
    #[test]
    fn jdx_err_interop_preserves_kdl_file_source_name() {
        use ::jdx_err::{Diagnostic, DiagnosticExt};

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("broken.usage.kdl");
        std::fs::write(&path, "name \"ok\"\narg \"unterminated\n").unwrap();

        let error = crate::Spec::parse_file(&path).unwrap_err();
        let labels = error.labels();
        assert_eq!(labels.len(), 1);
        let src = labels[0].source.as_ref().expect("source attached");
        assert_eq!(src.name(), path.to_string_lossy());
        let loc = src.line_col(labels[0].span.offset);
        assert_eq!(loc.line, 2);
        assert_eq!(loc.column, 5);

        let report = error.into_report();
        let report_src = report.labels()[0].source.as_ref().expect("source attached");
        assert_eq!(report_src.name(), path.to_string_lossy());
    }

    #[cfg(feature = "jdx-err")]
    #[test]
    fn jdx_err_interop_preserves_multiple_kdl_diagnostics() {
        use ::jdx_err::{Diagnostic, DiagnosticExt};
        use std::sync::Arc;

        let input = Arc::new("first\nsecond\n".to_string());
        let kdl_err = crate::kdl::KdlError {
            input: input.clone(),
            source_name: "multi.usage.kdl".to_string(),
            diagnostics: vec![
                crate::kdl::KdlDiagnostic {
                    input: input.clone(),
                    span: crate::miette::SourceSpan::from(0..5),
                    message: Some("first error".into()),
                    label: Some("bad first".into()),
                    help: Some("fix first".into()),
                    severity: crate::kdl::Severity::Error,
                },
                crate::kdl::KdlDiagnostic {
                    input,
                    span: crate::miette::SourceSpan::from(6..12),
                    message: Some("second error".into()),
                    label: Some("bad second".into()),
                    help: Some("fix second".into()),
                    severity: crate::kdl::Severity::Warning,
                },
            ],
        };
        let err = UsageErr::KdlError(kdl_err);

        assert_eq!(err.severity(), ::jdx_err::Severity::Error);
        assert_eq!(err.help().as_deref(), Some("fix first"));
        let labels = err.labels();
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].message.as_deref(), Some("bad first"));
        assert_eq!(
            labels[0].source.as_ref().expect("source attached").name(),
            "multi.usage.kdl"
        );

        let related = err.related();
        assert_eq!(related.len(), 1);
        assert_eq!(related[0].to_string(), "second error");
        assert_eq!(related[0].severity(), ::jdx_err::Severity::Warning);
        assert_eq!(related[0].help().as_deref(), Some("fix second"));
        assert_eq!(
            related[0].labels()[0].message.as_deref(),
            Some("bad second")
        );

        let report = err.into_report();
        assert_eq!(report.labels().len(), 1);
        assert_eq!(report.related_diagnostics().len(), 1);
        assert_eq!(report.related_diagnostics()[0].to_string(), "second error");
    }

    #[cfg(feature = "miette")]
    #[test]
    fn miette_interop_preserves_diagnostic_codes() {
        use miette::Diagnostic;

        let error = UsageErr::ShellError("failed".into());
        assert_eq!(error.code().unwrap().to_string(), "usage::shell");
    }
}

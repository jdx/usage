use std::{error::Error, fmt::Display, sync::Arc};

use crate::miette::SourceSpan;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct KdlError {
    pub input: Arc<String>,
    pub(crate) source_name: String,
    pub diagnostics: Vec<KdlDiagnostic>,
}

impl KdlError {
    pub(crate) fn with_source_name(mut self, source_name: impl Into<String>) -> Self {
        self.source_name = source_name.into();
        self
    }

    pub(crate) fn render(&self) -> String {
        self.diagnostics
            .iter()
            .map(|diagnostic| {
                crate::miette::render_source(
                    diagnostic.message.as_deref().unwrap_or("Unexpected error"),
                    &self.source_name,
                    &diagnostic.input,
                    diagnostic.span,
                    diagnostic.label.as_deref().unwrap_or("here"),
                    diagnostic.help.as_deref(),
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

impl Display for KdlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Failed to parse KDL document")?;
        if let Some(message) = self
            .diagnostics
            .first()
            .and_then(|diagnostic| diagnostic.message.as_deref())
        {
            write!(f, ": {message}")?;
        }
        Ok(())
    }
}

impl Error for KdlError {}

#[cfg(feature = "jdx-err")]
impl ::jdx_err::Diagnostic for KdlError {
    fn severity(&self) -> ::jdx_err::Severity {
        self.diagnostics
            .first()
            .map_or(::jdx_err::Severity::Error, ::jdx_err::Diagnostic::severity)
    }

    fn help(&self) -> Option<std::borrow::Cow<'_, str>> {
        self.diagnostics
            .first()
            .and_then(::jdx_err::Diagnostic::help)
    }

    fn labels(&self) -> Vec<::jdx_err::Label> {
        self.diagnostics
            .first()
            .map(|diagnostic| {
                let message = diagnostic
                    .label
                    .as_deref()
                    .or(diagnostic.message.as_deref())
                    .unwrap_or("here");
                ::jdx_err::Label::primary(
                    ::jdx_err::Span::new(diagnostic.span.offset(), diagnostic.span.len()),
                    message,
                )
                .with_source(::jdx_err::Source::new(
                    self.source_name.as_str(),
                    diagnostic.input.as_str(),
                ))
            })
            .into_iter()
            .collect()
    }

    fn related(&self) -> Vec<&dyn ::jdx_err::Diagnostic> {
        self.diagnostics
            .iter()
            .skip(1)
            .map(|diagnostic| diagnostic as &dyn ::jdx_err::Diagnostic)
            .collect()
    }
}

#[cfg(feature = "miette")]
impl ::miette::Diagnostic for KdlError {
    fn related<'a>(
        &'a self,
    ) -> Option<Box<dyn Iterator<Item = &'a dyn ::miette::Diagnostic> + 'a>> {
        Some(Box::new(
            self.diagnostics
                .iter()
                .map(|diagnostic| diagnostic as &dyn ::miette::Diagnostic),
        ))
    }
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub enum Severity {
    #[default]
    Error,
    Warning,
    Advice,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct KdlDiagnostic {
    pub input: Arc<String>,
    pub span: SourceSpan,
    pub message: Option<String>,
    pub label: Option<String>,
    pub help: Option<String>,
    pub severity: Severity,
}

impl Display for KdlDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message.as_deref().unwrap_or("Unexpected error"))
    }
}

impl Error for KdlDiagnostic {}

#[cfg(feature = "jdx-err")]
impl ::jdx_err::Diagnostic for KdlDiagnostic {
    fn severity(&self) -> ::jdx_err::Severity {
        match self.severity {
            Severity::Error => ::jdx_err::Severity::Error,
            Severity::Warning => ::jdx_err::Severity::Warning,
            Severity::Advice => ::jdx_err::Severity::Advice,
        }
    }

    fn help(&self) -> Option<std::borrow::Cow<'_, str>> {
        self.help.as_deref().map(std::borrow::Cow::Borrowed)
    }

    fn labels(&self) -> Vec<::jdx_err::Label> {
        vec![
            ::jdx_err::Label::primary(
                ::jdx_err::Span::new(self.span.offset(), self.span.len()),
                self.label.as_deref().unwrap_or("here"),
            )
            .with_source(::jdx_err::Source::new("", self.input.as_str())),
        ]
    }
}

#[cfg(feature = "miette")]
impl ::miette::Diagnostic for KdlDiagnostic {
    fn severity(&self) -> Option<::miette::Severity> {
        Some(match self.severity {
            Severity::Error => ::miette::Severity::Error,
            Severity::Warning => ::miette::Severity::Warning,
            Severity::Advice => ::miette::Severity::Advice,
        })
    }

    fn help<'a>(&'a self) -> Option<Box<dyn Display + 'a>> {
        self.help
            .as_ref()
            .map(|help| Box::new(help) as Box<dyn Display>)
    }

    fn source_code(&self) -> Option<&dyn ::miette::SourceCode> {
        Some(&self.input)
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = ::miette::LabeledSpan> + '_>> {
        let label = ::miette::LabeledSpan::at(
            self.span.offset()..self.span.offset() + self.span.len(),
            self.label.as_deref().unwrap_or("here"),
        );
        Some(Box::new(std::iter::once(label)))
    }
}

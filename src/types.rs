use serde::{Deserialize, Serialize};

/// The diagnostics produced by linting one document.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LintResult {
    /// The path supplied to [`crate::Textlint::lint`].
    pub file_path: String,
    /// The diagnostics reported for the document.
    pub messages: Vec<LintMessage>,
}

/// The output and diagnostics produced by fixing one document.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FixResult {
    /// The path supplied to [`crate::Textlint::fix`].
    pub file_path: String,
    /// The document after textlint applied automatic fixes.
    pub output: String,
    /// All diagnostics reported during the fix operation.
    pub messages: Vec<LintMessage>,
    /// The diagnostics whose fixes were applied to [`Self::output`].
    /// Their `fix` fields contain reverse edits, not the original fixes.
    pub applying_messages: Vec<LintMessage>,
    /// The diagnostics that remain after applying fixes.
    pub remaining_messages: Vec<LintMessage>,
}

/// A diagnostic reported by a textlint rule.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LintMessage {
    /// The identifier of the rule that reported the diagnostic.
    pub rule_id: String,
    /// The human-readable diagnostic message.
    pub message: String,
    /// The zero-based source index reported by textlint.
    pub index: usize,
    /// The one-based source line containing the diagnostic.
    pub line: usize,
    /// The one-based source column containing the diagnostic.
    pub column: usize,
    /// The textlint severity: `0` for info, `1` for warning, or `2` for error.
    pub severity: usize,
    /// The zero-based start and end source indices reported by textlint.
    pub range: Vec<usize>,
    /// The start and end positions used by formatters that report source spans.
    pub loc: LintLocation,
    /// An optional edit. For [`crate::Textlint::lint`], it applies to the original input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<LintFix>,
}

/// A replacement reported by textlint.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LintFix {
    /// Zero-based, half-open `[start, end]` offsets in UTF-16 code units, not UTF-8 bytes.
    /// This edit range can differ from the diagnostic's [`LintMessage::range`].
    pub range: [usize; 2],
    /// The replacement text. An empty string deletes the range.
    pub text: String,
}

/// A source span reported by textlint.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LintLocation {
    /// The beginning of the source span.
    pub start: LintPosition,
    /// The end of the source span.
    pub end: LintPosition,
}

/// A line and column within a source document.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LintPosition {
    /// The one-based source line.
    pub line: usize,
    /// The one-based source column.
    pub column: usize,
}

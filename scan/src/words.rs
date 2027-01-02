// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sentences for the person, in English until `kde::translate` shows them.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub context: &'static str,
    pub text: &'static str,
    /// takes the place of %1
    pub argument: Option<String>,
}

/// Both named as in KDE's own libraries: xgettext finds the words by it.
pub const fn i18nc(context: &'static str, text: &'static str) -> Text {
    Text {
        context,
        text,
        argument: None,
    }
}

pub const fn i18n(text: &'static str) -> Text {
    i18nc("", text)
}

impl Text {
    pub fn with(self, argument: impl Into<String>) -> Self {
        Self {
            argument: Some(argument.into()),
            ..self
        }
    }
}

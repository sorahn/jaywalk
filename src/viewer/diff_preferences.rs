use super::*;
use jaywalk::commands::CommandId;
use jaywalk::diff_options::{ComparisonOptions, Whitespace};
#[derive(Clone, Copy)]
pub(super) struct InvisibleCharacters {
    pub spaces_and_tabs: bool,
    pub line_endings: bool,
}

impl InvisibleCharacters {
    pub fn any(self) -> bool {
        self.spaces_and_tabs || self.line_endings
    }
}

impl Viewer {
    pub(super) fn visible_invisibles(&self) -> InvisibleCharacters {
        InvisibleCharacters {
            spaces_and_tabs: self.diff_preferences.show_whitespace,
            line_endings: self.diff_preferences.show_line_endings,
        }
    }

    pub(super) fn invisible_choices(&self) -> InvisibleCharacters {
        self.hidden_invisibles
            .unwrap_or_else(|| self.visible_invisibles())
    }

    pub(super) fn toggle_invisibles(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.visible_invisibles();
        if visible.any() {
            self.hidden_invisibles = Some(visible);
            self.set_visible_invisibles(
                InvisibleCharacters {
                    spaces_and_tabs: false,
                    line_endings: false,
                },
                window,
                cx,
            );
        } else {
            let choices = self.hidden_invisibles.unwrap_or(InvisibleCharacters {
                spaces_and_tabs: true,
                line_endings: false,
            });
            if choices.any() {
                self.hidden_invisibles = None;
                self.set_visible_invisibles(choices, window, cx);
            }
        }
    }

    pub(super) fn set_invisible_choice(
        &mut self,
        command: CommandId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut choices = self.invisible_choices();
        match command {
            CommandId::ToggleShowWhitespace => choices.spaces_and_tabs = !choices.spaces_and_tabs,
            CommandId::ToggleShowLineEndings => choices.line_endings = !choices.line_endings,
            _ => return,
        }
        if self.hidden_invisibles.is_some() || !choices.any() {
            self.hidden_invisibles = Some(choices);
            if !choices.any() {
                self.set_visible_invisibles(choices, window, cx);
            }
            cx.notify();
        } else {
            self.set_visible_invisibles(choices, window, cx);
        }
    }

    fn set_visible_invisibles(
        &mut self,
        visible: InvisibleCharacters,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.diff_preferences;
        self.diff_preferences.show_whitespace = visible.spaces_and_tabs;
        self.diff_preferences.show_line_endings = visible.line_endings;
        self.apply_diff_preferences(before, window, cx);
    }

    pub(super) fn comparison_filter_choices(&self) -> ComparisonOptions {
        self.bypassed_filters
            .unwrap_or(self.diff_preferences.comparison)
    }

    pub(super) fn toggle_comparison_filters(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.diff_preferences;
        let current = before.comparison;
        self.diff_preferences.comparison = if current != ComparisonOptions::default() {
            self.bypassed_filters = Some(current);
            ComparisonOptions::default()
        } else if self.bypassed_filters == Some(ComparisonOptions::default()) {
            return;
        } else {
            self.bypassed_filters.take().unwrap_or(ComparisonOptions {
                whitespace: self.ignored_whitespace_mode,
                ..ComparisonOptions::default()
            })
        };
        self.apply_diff_preferences(before, window, cx);
    }

    pub(super) fn set_comparison_filter_choices(
        &mut self,
        choices: ComparisonOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.bypassed_filters.is_some() {
            self.bypassed_filters = Some(choices);
            cx.notify();
        } else {
            let before = self.diff_preferences;
            if choices == ComparisonOptions::default() {
                self.bypassed_filters = Some(choices);
            }
            self.diff_preferences.comparison = choices;
            self.apply_diff_preferences(before, window, cx);
        }
    }

    pub(super) fn diff_option_command(
        &mut self,
        command: CommandId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.comparison().is_none() {
            return;
        }
        let before = self.diff_preferences;
        let p = &mut self.diff_preferences;
        match command {
            CommandId::ToggleWhitespaceDifferences => {
                p.comparison.whitespace = if p.comparison.whitespace == Whitespace::Exact {
                    self.ignored_whitespace_mode
                } else {
                    Whitespace::Exact
                }
            }
            CommandId::WhitespaceExact => p.comparison.whitespace = Whitespace::Exact,
            CommandId::WhitespaceTrailing => p.comparison.whitespace = Whitespace::IgnoreTrailing,
            CommandId::WhitespaceChanges => p.comparison.whitespace = Whitespace::IgnoreChanges,
            CommandId::WhitespaceAll => p.comparison.whitespace = Whitespace::IgnoreAll,
            CommandId::ToggleIgnoreLineEndings => {
                p.comparison.ignore_line_endings = !p.comparison.ignore_line_endings
            }
            CommandId::ToggleIgnoreBlankLines => {
                p.comparison.ignore_blank_lines = !p.comparison.ignore_blank_lines
            }
            CommandId::ToggleWordHighlight => p.word_highlight = !p.word_highlight,
            CommandId::ToggleShowWhitespace => {
                self.hidden_invisibles = None;
                p.show_whitespace = !p.show_whitespace;
            }
            CommandId::ToggleShowLineEndings => {
                self.hidden_invisibles = None;
                p.show_line_endings = !p.show_line_endings;
            }
            CommandId::ToggleWhitespaceErrors => {
                p.highlight_whitespace_errors = !p.highlight_whitespace_errors
            }
            _ => return,
        }
        if p.comparison != before.comparison {
            self.bypassed_filters = None;
        }
        self.apply_diff_preferences(before, window, cx);
    }
    pub(super) fn apply_diff_preferences(
        &mut self,
        before: jaywalk::settings::DiffPreferences,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if before == self.diff_preferences {
            return;
        }
        if self.diff_preferences.comparison.whitespace != Whitespace::Exact {
            self.ignored_whitespace_mode = self.diff_preferences.comparison.whitespace;
        }
        if before.comparison != self.diff_preferences.comparison {
            self.prepare_display_reflow(cx);
            self.reload_open_file(window, cx);
            self.invalidate_overview();
        }
        if before.show_line_endings != self.diff_preferences.show_line_endings {
            let visible = self.diff_preferences.show_line_endings;
            if let Some(SelectedFile {
                content: LoadState::Loaded(code),
                ..
            }) = &mut self.selected_file
            {
                code.endings = [&code.before, &code.after].map(|s| {
                    if visible {
                        ending_markers(&s.read(cx).value())
                    } else {
                        Default::default()
                    }
                });
            }
        }
        self.refresh_word_colors(cx);
        if let Some(code) = self.code() {
            for state in [&code.before, &code.after] {
                state.update(cx, |editor, cx| {
                    editor.set_show_whitespaces(self.diff_preferences.show_whitespace, window, cx)
                });
            }
        }
        cx.notify();
    }
    pub(super) fn diff_render_options(&self) -> gpui::component::diff::DiffDisplayOptions {
        let p = self.diff_preferences;
        gpui::component::diff::DiffDisplayOptions {
            word_highlight: p.word_highlight,
            whitespace: p.show_whitespace,
            line_endings: p.show_line_endings,
            whitespace_errors: p.highlight_whitespace_errors,
        }
    }
}

pub(super) type EndingMarkers = std::sync::Arc<Vec<(usize, &'static str)>>;
pub(super) fn ending_markers(text: &str) -> EndingMarkers {
    let mut offset = 0;
    std::sync::Arc::new(
        text.split_inclusive('\n')
            .map(|line| {
                let (removed, label) = if line.ends_with("\r\n") {
                    (2, "CRLF")
                } else if line.ends_with('\n') {
                    (1, "LF")
                } else if line.ends_with('\r') {
                    (1, "CR · EOF")
                } else {
                    (0, "EOF")
                };
                offset += line.len();
                (offset - removed, label)
            })
            .collect(),
    )
}

//! Apply validated configuration without reloading the selected comparison.
use super::*;
use jaywalk::settings_reload::SettingsSource;

pub(super) struct ConfigState {
    subscription: Option<Subscription>,
    pub(super) applying_preview: bool,
    pub(super) previewing: bool,
    pub(super) error: Option<String>,
    pub(super) pending_horizontal: Option<f32>,
    pub(super) pending_standard: Option<gpui::component::diff::DiffLinePosition>,
}

impl ConfigState {
    pub(super) fn new() -> Self {
        Self {
            subscription: None,
            applying_preview: false,
            previewing: false,
            error: None,
            pending_standard: None,
            pending_horizontal: None,
        }
    }
}

impl Viewer {
    pub(super) fn start_settings_reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let source = match SettingsSource::resolve(self.arguments.config.as_deref()) {
            Ok(source) => source,
            Err(error) => {
                self.config.error = Some(error);
                return;
            }
        };
        match crate::settings_service::source(source, &self.settings, cx) {
            Ok(source) => {
                let state = source.read(cx);
                let current = state.current.clone();
                let error = state.error.clone();
                self.config.previewing = state.previewing();
                self.config.applying_preview = state.transient;
                self.receive_settings((*current).clone(), error, window, cx);
                self.config.applying_preview = false;
                self.config.subscription =
                    Some(
                        cx.observe_in(&source, window, |viewer, source, window, cx| {
                            let source = source.read(cx);
                            let settings = source.current.clone();
                            let error = source.error.clone();
                            viewer.config.previewing = source.previewing();
                            viewer.config.applying_preview = source.transient;
                            viewer.receive_settings((*settings).clone(), error, window, cx);
                            viewer.config.applying_preview = false;
                        }),
                    );
            }
            Err(error) => self.config.error = Some(error),
        }
    }

    pub(crate) fn receive_settings(
        &mut self,
        settings: Settings,
        error: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.setup.updates = settings.updates;
        self.config.error = error;
        self.apply_settings(settings, window, cx);
        cx.notify();
    }

    pub(super) fn prepare_display_reflow(
        &mut self,
        cx: &App,
    ) -> Option<gpui::component::diff::DiffLinePosition> {
        self.preserve_reflow_position(cx);
        self.code().and_then(|code| {
            if self.view.effective() != ViewMode::Fluid
                && let Ok(Some(standard)) = &code.standard
            {
                return standard.read(cx).viewport_position();
            }
            let state = if self.view.is_single_file() {
                code.before.read(cx)
            } else {
                code.after.read(cx)
            };
            let line = state.visible_row_range().map_or(0, |range| range.start);
            let path = self.selected_path()?;
            Some(gpui::component::diff::DiffLinePosition::new(
                path,
                gpui::component::diff::DiffSide::Modified,
                line + 1,
            ))
        })
    }

    pub(super) fn apply_settings(
        &mut self,
        settings: Settings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings == settings {
            return;
        }
        let previous_wrap = self.wrapping;
        let previous = std::mem::replace(&mut self.settings, settings);
        if let Some(page) = &self.pull_requests_page {
            page.update(cx, |page, _| {
                page.configure_local_review(self.settings.local_review)
            });
        }
        self.configure_picker_local_review(cx);

        self.navigation
            .history
            .set_limit(self.settings.navigation.history_limit);
        let position = self.prepare_display_reflow(cx);
        self.preserve_row_positions(&previous, cx);
        // A changed default is an explicit config edit. Unchanged fields leave
        // toolbar overrides and independently resized/hidden panels untouched.
        if previous.diff.default_view != self.settings.diff.default_view {
            self.set_view_mode(self.settings.diff.default_view, cx);
        }
        if previous.diff.collapse_unchanged != self.settings.diff.collapse_unchanged {
            self.collapse_unchanged = self.settings.diff.collapse_unchanged;
        }
        if previous.diff.collapse_unchanged != self.settings.diff.collapse_unchanged
            || previous.diff.context_lines != self.settings.diff.context_lines
            || previous.diff.expansion_lines != self.settings.diff.expansion_lines
        {
            self.apply_standard_context(cx);
        }
        for (current, old, new) in [
            (
                &mut self.wrapping.before,
                previous.diff.before,
                self.settings.diff.before,
            ),
            (
                &mut self.wrapping.after,
                previous.diff.after,
                self.settings.diff.after,
            ),
            (
                &mut self.wrapping.inline,
                previous.diff.inline,
                self.settings.diff.inline,
            ),
        ] {
            if old != new {
                *current = new.word_wrap;
            }
        }
        if previous.editor.font_size != self.settings.editor.font_size {
            self.code_font_size = self.settings.editor.font_size;
        }
        if previous.editor.line_numbers != self.settings.editor.line_numbers {
            self.line_numbers = self.settings.editor.line_numbers;
        }
        if previous.history.show_reference_labels != self.settings.history.show_reference_labels {
            self.references.labels = self.settings.history.show_reference_labels;
        }
        if previous.history.remotes != self.settings.history.remotes
            || previous.history.page_size != self.settings.history.page_size
        {
            self.references.visibility = self.settings.history.remotes.clone();
            self.history_query =
                jaywalk::history::HistoryQuery::sources(self.references.visibility.clone(), None)
                    .expect("configuration visibility has no commit expression")
                    .with_limit(self.settings.history.page_size)
                    .expect("validated page size");
            self.reload_history(None, window, cx);
        }
        if previous.files.default_view != self.settings.files.default_view {
            self.browser.mode = self.settings.files.default_view;
        }
        if previous.files.tree_scope != self.settings.files.tree_scope {
            self.browser.scope = self.settings.files.tree_scope;
        }
        if previous.files.tree_scope != self.settings.files.tree_scope
            || previous.files.default_view != self.settings.files.default_view
        {
            self.rebuild_browser(cx);
        }
        if let Some(code) = self.code() {
            for (state, old, wrap) in [
                (
                    &code.before,
                    if self.view.is_single_file() {
                        previous_wrap.inline
                    } else {
                        previous_wrap.before
                    },
                    self.editor_wraps()[0],
                ),
                (
                    &code.after,
                    if self.view.is_single_file() {
                        previous_wrap.inline
                    } else {
                        previous_wrap.after
                    },
                    self.editor_wraps()[1],
                ),
            ] {
                state.update(cx, |state, cx| {
                    state.set_line_number(self.line_numbers, window, cx)
                });
                if old != wrap || previous.editor != self.settings.editor {
                    state.update(cx, |state, cx| state.set_soft_wrap(wrap, window, cx));
                }
            }
        }
        if self.view.effective() != ViewMode::Fluid {
            self.config.pending_standard = position;
        }
        if previous.ui.loading_delay_ms != self.settings.ui.loading_delay_ms {
            self.reschedule_feedback(window, cx);
        }
        if previous.layout.history_visible != self.settings.layout.history_visible {
            self.layout.saved.history_hidden = !self.settings.layout.history_visible;
            self.rebuild_sidebar_layout(cx);
        }
        if previous.layout.files_visible != self.settings.layout.files_visible {
            self.layout.saved.files_hidden = !self.settings.layout.files_visible;
            self.rebuild_sidebar_layout(cx);
        }
        self.apply_panel_settings(&previous, cx);
        self.apply_evolution_settings(&previous, window, cx);
        if previous.panels.files.font != self.settings.panels.files.font
            || previous.ui != self.settings.ui
            || previous.files.indent_width != self.settings.files.indent_width
        {
            self.refresh_browser_metrics();
        }
        if previous.window != self.settings.window {
            let current = window.bounds().size;
            window.resize(size(
                if previous.window.width != self.settings.window.width {
                    px(self.settings.window.width)
                } else {
                    current.width
                },
                if previous.window.height != self.settings.window.height {
                    px(self.settings.window.height)
                } else {
                    current.height
                },
            ));
        }
        if previous.live != self.settings.live {
            self.live.poll = None;
            self.start_live(window, cx);
        }
        if previous.panels != self.settings.panels
            || previous.evolution != self.settings.evolution
            || previous.file_evolution != self.settings.file_evolution
        {
            self.save_layout(cx);
        }
        let old_preferences = previous.diff.preferences();
        let new_preferences = self.settings.diff.preferences();
        let before = self.diff_preferences;
        if old_preferences.comparison != new_preferences.comparison {
            self.bypassed_filters = None;
        }
        if old_preferences.comparison.whitespace != new_preferences.comparison.whitespace {
            self.diff_preferences.comparison.whitespace = new_preferences.comparison.whitespace;
        }
        if old_preferences.comparison.ignore_line_endings
            != new_preferences.comparison.ignore_line_endings
        {
            self.diff_preferences.comparison.ignore_line_endings =
                new_preferences.comparison.ignore_line_endings;
        }
        if old_preferences.comparison.ignore_blank_lines
            != new_preferences.comparison.ignore_blank_lines
        {
            self.diff_preferences.comparison.ignore_blank_lines =
                new_preferences.comparison.ignore_blank_lines;
        }
        if old_preferences.word_highlight != new_preferences.word_highlight {
            self.diff_preferences.word_highlight = new_preferences.word_highlight;
        }
        if old_preferences.show_whitespace != new_preferences.show_whitespace
            || old_preferences.show_line_endings != new_preferences.show_line_endings
        {
            self.hidden_invisibles = None;
        }
        if old_preferences.show_whitespace != new_preferences.show_whitespace {
            self.diff_preferences.show_whitespace = new_preferences.show_whitespace;
        }
        if old_preferences.show_line_endings != new_preferences.show_line_endings {
            self.diff_preferences.show_line_endings = new_preferences.show_line_endings;
        }
        if old_preferences.highlight_whitespace_errors
            != new_preferences.highlight_whitespace_errors
        {
            self.diff_preferences.highlight_whitespace_errors =
                new_preferences.highlight_whitespace_errors;
        }
        self.apply_diff_preferences(before, window, cx);
        if (previous.editor.tab_size != self.settings.editor.tab_size
            || previous.diff.algorithm != self.settings.diff.algorithm)
            && self.selected_file.is_some()
        {
            self.reload_open_file(window, cx);
        }
        if previous.diff.algorithm != self.settings.diff.algorithm {
            self.invalidate_overview();
        }
        self.apply_overview_settings(&previous, cx);
        self.save_layout(cx);
        // Fonts and wrapping invalidate text measurements as well as paint.
        window.refresh();
        cx.notify();
    }
}

//! Persistent switches for the footer's right-click popovers.
use super::*;
use gpui::component::{popover::Popover, switch::Switch};
use jaywalk::diff_options::{ComparisonOptions, Whitespace};

impl Viewer {
    pub(super) fn render_invisible_controls(&self, ready: bool, cx: &Context<Self>) -> AnyElement {
        let active = self.visible_invisibles().any();
        let choices = self.invisible_choices();
        let viewer = cx.entity().downgrade();
        let trigger = Button::new("diff-invisible-characters")
            .debug_selector(|| "diff-invisible-characters".into())
            .ghost()
            .compact()
            .with_size(px(self.settings.ui.footer_control_height))
            .icon(crate::appearance::active_icon(IconName::Eye, active, cx))
            .accessibility_label("Toggle invisible characters")
            .tooltip("Toggle invisible characters · Right-click for options")
            .toggled(active)
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.toggle_invisibles(window, cx);
            }))
            .disabled(!ready);
        if !ready {
            return trigger.into_any_element();
        }
        Popover::new("invisible-character-options")
            .anchor(Anchor::BottomRight)
            .mouse_button(MouseButton::Right)
            .trigger(trigger)
            .content(move |_, _, cx| {
                let mut content =
                    options_list(cx).child(div().text_sm().child("Invisible characters"));
                for (id, label, checked, command) in [
                    (
                        "diff-invisible-spaces",
                        "Spaces and tabs",
                        choices.spaces_and_tabs,
                        C::ToggleShowWhitespace,
                    ),
                    (
                        "diff-invisible-endings",
                        "Line endings",
                        choices.line_endings,
                        C::ToggleShowLineEndings,
                    ),
                ] {
                    let viewer = viewer.clone();
                    content = content.child(
                        div().debug_selector(move || id.into()).child(
                            Switch::new(id)
                                .small()
                                .label(label)
                                .checked(checked)
                                .on_click(move |_, window, cx| {
                                    let _ = viewer.update(cx, |viewer, cx| {
                                        viewer.set_invisible_choice(command, window, cx);
                                    });
                                }),
                        ),
                    );
                }
                content
            })
            .into_any_element()
    }

    pub(super) fn render_filter_controls(&self, ready: bool, cx: &Context<Self>) -> AnyElement {
        let active = self.diff_preferences.comparison != ComparisonOptions::default();
        let choices = self.comparison_filter_choices();
        let viewer = cx.entity().downgrade();
        let trigger = Button::new("diff-whitespace-filters")
            .debug_selector(|| "diff-whitespace-filters".into())
            .ghost()
            .compact()
            .with_size(px(self.settings.ui.footer_control_height))
            .icon(crate::appearance::active_icon(
                IconName::ListFilter,
                active,
                cx,
            ))
            .accessibility_label("Toggle whitespace filters")
            .tooltip("Toggle whitespace filters · Right-click for options")
            .toggled(active)
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.toggle_comparison_filters(window, cx);
            }))
            .disabled(!ready);
        if !ready {
            return trigger.into_any_element();
        }
        Popover::new("comparison-filter-options")
            .anchor(Anchor::BottomRight)
            .mouse_button(MouseButton::Right)
            .trigger(trigger)
            .content(move |_, _, cx| {
                let mut content =
                    options_list(cx).child(div().text_sm().child("Whitespace differences"));
                for (id, label, mode) in [
                    (
                        "diff-whitespace-exact",
                        "Compare exactly",
                        Whitespace::Exact,
                    ),
                    (
                        "diff-whitespace-trailing",
                        "Ignore trailing whitespace",
                        Whitespace::IgnoreTrailing,
                    ),
                    (
                        "diff-whitespace-changes",
                        "Ignore changes in whitespace",
                        Whitespace::IgnoreChanges,
                    ),
                    (
                        "diff-whitespace-all",
                        "Ignore all whitespace",
                        Whitespace::IgnoreAll,
                    ),
                ] {
                    let viewer = viewer.clone();
                    content = content.child(
                        div().debug_selector(move || id.into()).child(
                            Switch::new(id)
                                .small()
                                .label(label)
                                .checked(choices.whitespace == mode)
                                .on_click(move |on, window, cx| {
                                    if !on {
                                        return;
                                    }
                                    let _ = viewer.update(cx, |viewer, cx| {
                                        let mut choices = viewer.comparison_filter_choices();
                                        choices.whitespace = mode;
                                        viewer.set_comparison_filter_choices(choices, window, cx);
                                    });
                                }),
                        ),
                    );
                }
                for (id, label, checked) in [
                    (
                        "diff-ignore-endings",
                        "Ignore line-ending differences",
                        choices.ignore_line_endings,
                    ),
                    (
                        "diff-ignore-blanks",
                        "Ignore blank-line changes",
                        choices.ignore_blank_lines,
                    ),
                ] {
                    let viewer = viewer.clone();
                    content = content.child(
                        div().debug_selector(move || id.into()).child(
                            Switch::new(id)
                                .small()
                                .label(label)
                                .checked(checked)
                                .on_click(move |checked, window, cx| {
                                    let _ = viewer.update(cx, |viewer, cx| {
                                        let mut choices = viewer.comparison_filter_choices();
                                        if id == "diff-ignore-endings" {
                                            choices.ignore_line_endings = *checked;
                                        } else {
                                            choices.ignore_blank_lines = *checked;
                                        }
                                        viewer.set_comparison_filter_choices(choices, window, cx);
                                    });
                                }),
                        ),
                    );
                }
                content
            })
            .into_any_element()
    }
}

fn options_list(cx: &App) -> Div {
    div()
        .v_flex()
        .gap(crate::spacing::edge(cx))
        .p(crate::spacing::interactive(cx))
}

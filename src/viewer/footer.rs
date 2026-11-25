//! Footer controls follow panel placement, with the diff view toggle centered.
use super::*;
use gpui::component::Sizable;
use gpui::component::menu::{DropdownMenu as _, PopupMenuItem};
mod options;
use gpui::prelude::FluentBuilder;
use jaywalk::commands::CommandId as C;
use jaywalk::panel_layout::Side;
use jaywalk::theme::{Part, Surface};

/// Allocate from the outside edge toward the viewer. Closed toggles share the
/// next visible drawer's footer, rather than shifting the viewer by their width.
/// Trailing closed toggles occupy a compact strip at the viewer's edge.
fn drawer_slots(widths: &[Option<f32>], compact: f32) -> Vec<f32> {
    let mut closed = 0.;
    widths
        .iter()
        .map(|width| match width {
            Some(width) => {
                let slot = (width - closed).max(compact);
                closed = 0.;
                slot
            }
            None => {
                closed += compact;
                compact
            }
        })
        .collect()
}

impl Viewer {
    pub(super) fn render_footer(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let (view_toggle, diff_controls) = self.render_diff_controls(window, cx);
        let has_view_toggle = view_toggle.is_some();
        div()
            .h_flex()
            .items_center()
            .h(px(self.settings.footer_height()))
            .flex_shrink_0()
            .border_t_1()
            .border_color(crate::appearance::surface(
                Surface::Footer,
                Part::Border,
                cx,
            ))
            .bg(crate::appearance::surface(
                Surface::Footer,
                Part::Background,
                cx,
            ))
            .text_color(crate::appearance::surface(
                Surface::Footer,
                Part::Foreground,
                cx,
            ))
            .text_size(px(self.settings.ui.footer_font_size))
            .whitespace_nowrap()
            .child(self.render_drawer_footer(Side::Left, cx))
            .child(
                div()
                    .debug_selector(|| "viewer-footer".into())
                    .h_flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .px(crate::spacing::edge(cx))
                    .gap(crate::spacing::interactive(cx))
                    .child(
                        div()
                            .debug_selector(|| "comparison-status".into())
                            .h_flex()
                            .items_center()
                            .gap(crate::spacing::edge(cx))
                            .flex_1()
                            .min_w_0()
                            .child(self.render_status_indicator(cx))
                            .child(div().min_w_0().truncate().child(format!(
                                "{}  |  {}",
                                if self.is_hosted_review() {
                                    "Read-only hosted review"
                                } else if self.arguments.ssh.is_some() {
                                    "Read-only SSH snapshot"
                                } else if self.repository.ready().is_some_and(|s| {
                                    s.comparison.ready().is_some_and(|c| c.is_external())
                                }) {
                                    "Read-only comparison"
                                } else if !self.supports_evolution() {
                                    "Read-only Git snapshot"
                                } else {
                                    "Read-only jj snapshot"
                                },
                                self.scope_label()
                            ))),
                    )
                    .children(view_toggle)
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .justify_end()
                            .gap(crate::spacing::interactive(cx))
                            .when(has_view_toggle, |slot| slot.flex_1().min_w_0())
                            .when(!has_view_toggle, |slot| slot.flex_shrink_0())
                            .child(diff_controls)
                            .children(
                                self.bottom_timeline_state()
                                    .is_some()
                                    .then(|| self.render_timeline_toggle(cx)),
                            ),
                    ),
            )
            .child(self.render_drawer_footer(Side::Right, cx))
            .into_any_element()
    }

    fn drawer_footer_slots(
        &self,
        side: Side,
        cx: &App,
    ) -> Vec<(jaywalk::panel_layout::PanelId, f32)> {
        let mut panels = self.placement().sidebars(side);
        // Right-side allocation starts at the right window edge; rendering is
        // still in ordinary left-to-right order.
        if side == Side::Right {
            panels.reverse();
        }
        let widths: Vec<_> = panels
            .iter()
            .map(|panel| self.measured_sidebar_width(*panel, cx))
            .collect();
        let widths = drawer_slots(
            &widths,
            self.settings.ui.footer_control_height + f32::from(crate::spacing::interactive(cx)),
        );
        let mut slots: Vec<_> = panels.into_iter().zip(widths).collect();
        if side == Side::Right {
            slots.reverse();
        }
        slots
    }

    fn render_drawer_footer(&self, side: Side, cx: &mut Context<Self>) -> AnyElement {
        let slots = self.drawer_footer_slots(side, cx);
        div()
            .h_flex()
            .items_center()
            .flex_shrink_0()
            .children(slots.into_iter().map(|(panel, width)| {
                let visible = self.measured_sidebar_width(panel, cx).is_some();
                let surface = match chrome::panel_surface(panel) {
                    Surface::History => Surface::HistoryFooter,
                    _ => Surface::FilesFooter,
                };
                div()
                    .h_flex()
                    .h_full()
                    .when(visible, |slot| {
                        slot.bg(crate::appearance::surface(surface, Part::Background, cx))
                            .text_color(crate::appearance::surface(surface, Part::Foreground, cx))
                    })
                    .items_center()
                    .gap(crate::spacing::interactive(cx))
                    .w(px(width))
                    .min_w_0()
                    .flex_shrink_0()
                    .when(side == Side::Left, |slot| slot.pl(crate::spacing::edge(cx)))
                    .when(side == Side::Right, |slot| {
                        slot.pr(crate::spacing::edge(cx))
                    })
                    .when(visible && side == Side::Right, |slot| {
                        slot.pl(crate::spacing::edge(cx))
                    })
                    .when(visible && side == Side::Left, |slot| {
                        slot.pr(crate::spacing::edge(cx))
                    })
                    .when(side == Side::Left, |slot| {
                        slot.child(self.render_panel_toggle(panel, cx))
                    })
                    .when(visible, |slot| {
                        let (status, kind) = match panel {
                            jaywalk::panel_layout::PanelId::History => (
                                self.history_footer_status(),
                                evolution::EvolutionKind::Change,
                            ),
                            jaywalk::panel_layout::PanelId::Files => {
                                (self.files_footer_status(), evolution::EvolutionKind::File)
                            }
                            _ => return slot,
                        };
                        slot.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .debug_selector(move || format!("drawer-status-{panel:?}"))
                                .text_color(crate::appearance::surface(
                                    surface,
                                    Part::MutedForeground,
                                    cx,
                                ))
                                .child(status),
                        )
                        .children(
                            self.supports_evolution()
                                .then(|| self.render_evolution_toggle(kind, cx)),
                        )
                    })
                    .when(side == Side::Right, |slot| {
                        slot.child(self.render_panel_toggle(panel, cx))
                    })
            }))
            .into_any_element()
    }

    fn render_word_wrap_toggle(&self, wrap: bool, ready: bool, cx: &Context<Self>) -> Button {
        Button::new("word-wrap")
            .debug_selector(|| "word-wrap".into())
            .ghost()
            .with_size(px(self.settings.ui.footer_control_height))
            .compact()
            .icon(crate::appearance::active_icon(IconName::TextWrap, wrap, cx))
            .command_tooltip("Word wrap", jaywalk::commands::CommandId::ToggleWrap)
            .toggled(wrap)
            .disabled(!ready)
            .on_click(cx.listener(|this, _, window, cx| this.toggle_wrap(window, cx)))
    }

    fn render_diff_controls(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Option<AnyElement>, AnyElement) {
        let overview = self.selected_file.is_none();
        let overview_folded = overview.then(|| self.overview_folded(cx)).flatten();
        let code = self.code();
        let ready = overview_folded.is_some() || code.is_some();
        let drawer_width: f32 = [Side::Left, Side::Right]
            .into_iter()
            .flat_map(|side| self.drawer_footer_slots(side, cx))
            .map(|(_, width)| width)
            .sum();
        let available = f32::from(window.bounds().size.width)
            - drawer_width
            - 2. * f32::from(crate::spacing::edge(cx));
        let control_height = self.settings.ui.footer_control_height;
        let ui = &self.settings.ui;
        let wide_counter = self.change_counter_width(false, window, cx);
        let right_controls_width = control_height
            * if self.bottom_timeline_state().is_some() {
                8.
            } else {
                7.
            }
            + f32::from(wide_counter)
            + ui.spacing.interactive_px() * 5.
            + ui.spacing.edge_px() * 3.;
        let centered_width = 2. * right_controls_width
            + 3. * control_height
            + ui.spacing.edge_px()
            + ui.spacing.interactive_px() * 2.;
        let compact = available < centered_width;
        let counter_width = if compact {
            self.change_counter_width(true, window, cx)
        } else {
            wide_counter
        };
        let change_navigation = div()
            .debug_selector(|| "change-navigation".into())
            .h_flex()
            .items_center()
            .flex_shrink_0()
            .gap(crate::spacing::interactive(cx))
            .w(counter_width + px(2. * control_height + 2. * ui.spacing.interactive_px()));
        let focus = self.focus.clone();
        let view = if overview {
            self.overview_view_mode()
        } else {
            self.view.effective()
        };
        let wrap = self
            .wrapping
            .enabled(if overview { ViewMode::Inline } else { view });
        let line_numbers = self.line_numbers;
        let collapsed = overview_folded.unwrap_or_else(|| self.standard_context_collapsed());
        let can_fold = overview_folded.is_some()
            || (view != ViewMode::Fluid
                && code.is_some_and(|code| matches!(code.standard, Ok(Some(_)))));
        let fold_command = if !overview {
            C::ToggleUnchangedLines
        } else if collapsed {
            C::OverviewFull
        } else {
            C::OverviewContext
        };
        let fold_label = if collapsed {
            "Show full text"
        } else {
            "Fold unchanged lines"
        };
        let preferences = self.diff_preferences;
        let menu_button = Button::new("diff-controls-menu")
            .ghost()
            .compact()
            .debug_selector(|| "diff-controls-menu".into())
            .with_size(px(self.settings.ui.footer_control_height))
            .icon(IconName::Ellipsis)
            .disabled(!ready)
            .tooltip("Diff display options")
            .dropdown_menu(move |menu, _, _| {
                let mut menu = menu.action_context(focus.clone());
                if compact {
                    menu = context_menu::command_entries(menu, &[(C::ToggleWrap, wrap)]).item(
                        PopupMenuItem::new(fold_label)
                            .checked(collapsed)
                            .disabled(!can_fold)
                            .action(Box::new(commands::ExecuteCommand {
                                command: fold_command,
                            })),
                    );
                    menu = context_menu::command_entries(
                        menu,
                        &[
                            (C::ViewInline, view == ViewMode::Inline),
                            (C::ViewSideBySide, view == ViewMode::SideBySide),
                        ],
                    )
                    .menu_with_check_and_disabled(
                        C::ViewFluid.label(),
                        view == ViewMode::Fluid,
                        Box::new(commands::ExecuteCommand {
                            command: C::ViewFluid,
                        }),
                        overview,
                    );
                    menu = menu.separator();
                }
                context_menu::command_entries(
                    menu,
                    &[
                        (C::ToggleLineNumbers, line_numbers),
                        (C::ToggleWordHighlight, preferences.word_highlight),
                        (
                            C::ToggleWhitespaceErrors,
                            preferences.highlight_whitespace_errors,
                        ),
                    ],
                )
            });
        let display_options = div()
            .debug_selector(|| "display-options".into())
            .h_flex()
            .items_center()
            .gap(crate::spacing::interactive(cx))
            .when(!compact, |options| {
                options
                    .child(self.render_word_wrap_toggle(wrap, ready, cx))
                    .child(
                        Button::new("file-context")
                            .debug_selector(|| "file-context".into())
                            .ghost()
                            .compact()
                            .with_size(px(self.settings.ui.footer_control_height))
                            .icon(crate::appearance::active_icon(
                                IconName::FoldVertical,
                                collapsed,
                                cx,
                            ))
                            .command_tooltip(
                                if can_fold {
                                    fold_label
                                } else {
                                    "Folding unavailable in this view"
                                },
                                fold_command,
                            )
                            .disabled(!can_fold)
                            .toggled(collapsed)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.execute_command(fold_command, window, cx)
                            })),
                    )
            })
            .child(self.render_invisible_controls(ready, cx))
            .child(self.render_filter_controls(ready, cx))
            .child(menu_button);
        let controls = div()
            .debug_selector(|| "diff-footer-controls".into())
            .h_flex()
            .items_center()
            .flex_shrink_0()
            .gap(crate::spacing::edge(cx))
            .child(display_options);
        let view_toggle = (!compact).then(|| {
            div()
                .debug_selector(|| "footer-view-toggle".into())
                .flex_shrink_0()
                .child(self.render_view_toggle(cx))
                .into_any_element()
        });
        if overview {
            let position = self.overview_file_position(cx);
            let mut navigation = change_navigation.child(self.render_overview_file_counter(
                position,
                compact,
                counter_width,
            ));
            for (id, label, tooltip, direction) in [
                (
                    "overview-previous-file",
                    "↑",
                    "Previous file in Overview",
                    -1,
                ),
                ("overview-next-file", "↓", "Next file in Overview", 1),
            ] {
                let enabled = position.is_some_and(|(index, total)| {
                    index
                        .checked_add_signed(direction)
                        .is_some_and(|target| target < total)
                });
                navigation = navigation.child(
                    Button::new(id)
                        .debug_selector(move || id.into())
                        .ghost()
                        .with_size(px(control_height))
                        .label(label)
                        .tooltip(tooltip)
                        .disabled(!enabled)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.navigate_overview_file_relative(direction, cx)
                        })),
                );
            }
            return (view_toggle, controls.child(navigation).into_any_element());
        }
        let total = self.code().map_or(0, |code| {
            if view != ViewMode::Fluid
                && let Ok(Some(state)) = &code.standard
            {
                state.read(cx).change_navigation_position().1
            } else {
                code.model
                    .blocks
                    .iter()
                    .filter(|block| block.changed)
                    .count()
            }
        });
        let change_navigation = change_navigation
            .child(self.render_change_counter(total, compact, counter_width, cx))
            .child(
                Button::new("previous-change")
                    .debug_selector(|| "previous-change".into())
                    .ghost()
                    .with_size(px(self.settings.ui.footer_control_height))
                    .label("↑")
                    .command_tooltip(
                        "Previous change",
                        jaywalk::commands::CommandId::PreviousChange,
                    )
                    .disabled(
                        self.standard_context_collapsed()
                            || self.code().is_none()
                            || total == 0
                            || (self.view.effective() != ViewMode::Fluid
                                && self
                                    .code()
                                    .is_none_or(|code| !matches!(code.standard, Ok(Some(_))))),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.navigate_change(-1, cx))),
            )
            .child(
                Button::new("next-change")
                    .debug_selector(|| "next-change".into())
                    .ghost()
                    .with_size(px(self.settings.ui.footer_control_height))
                    .label("↓")
                    .command_tooltip("Next change", jaywalk::commands::CommandId::NextChange)
                    .disabled(
                        self.standard_context_collapsed()
                            || self.code().is_none()
                            || total == 0
                            || (self.view.effective() != ViewMode::Fluid
                                && self
                                    .code()
                                    .is_none_or(|code| !matches!(code.standard, Ok(Some(_))))),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.navigate_change(1, cx))),
            )
            .into_any_element();
        (
            view_toggle,
            controls.child(change_navigation).into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::drawer_slots;
    #[test]
    fn drawer_footers_follow_visible_widths_and_pack_closed_controls() {
        let compact = 26.;
        assert_eq!(
            drawer_slots(&[Some(280.), Some(260.)], compact),
            [280., 260.]
        );
        assert_eq!(drawer_slots(&[None, Some(260.)], compact), [26., 234.]);
        assert_eq!(drawer_slots(&[Some(280.), None], compact), [280., 26.]);
        assert_eq!(drawer_slots(&[None, None], compact), [26., 26.]);
        // Width changes are measured, not tied to sidebar defaults.
        assert_eq!(
            drawer_slots(&[Some(417.), Some(193.)], compact),
            [417., 193.]
        );
        assert_eq!(drawer_slots(&[Some(12.), None], compact), [26., 26.]);
        assert!(drawer_slots(&[], compact).is_empty());
    }
}

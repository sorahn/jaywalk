use super::*;
use gpui::component::tooltip::Tooltip;
use gpui::prelude::FluentBuilder as _;

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.page == pages::Page::Comparison {
            self.preserve_window_reflow(window, cx);
        }
        let root = crate::appearance::window_content(cx)
            .id("viewer-root")
            .key_context("Jaywalk")
            .track_focus(&self.focus)
            .on_action(
                cx.listener(|this, action: &commands::ExecuteCommand, window, cx| {
                    match action.command {
                        jaywalk::commands::CommandId::About
                        | jaywalk::commands::CommandId::Quit
                        | jaywalk::commands::CommandId::Hide
                        | jaywalk::commands::CommandId::HideOthers
                        | jaywalk::commands::CommandId::ShowAll => cx.propagate(),
                        _ => this.execute_command(action.command, window, cx),
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|this, _, window, cx| {
                    this.navigate_view(false, window, cx);
                    cx.stop_propagation();
                }),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|this, _, window, cx| {
                    this.navigate_view(true, window, cx);
                    cx.stop_propagation();
                }),
            )
            .relative()
            .v_flex()
            .font_features(typography::features(self.settings.ui.ligatures))
            .bg(crate::appearance::surface(
                jaywalk::theme::Surface::Window,
                jaywalk::theme::Part::Background,
                cx,
            ))
            .text_color(crate::appearance::surface(
                jaywalk::theme::Surface::Window,
                jaywalk::theme::Part::Foreground,
                cx,
            ));
        if self.page != pages::Page::Comparison {
            let body = match self.page {
                pages::Page::Setup => {
                    self.render_setup(f32::from(window.viewport_size().width), cx)
                }
                pages::Page::Welcome => {
                    self.render_welcome(f32::from(window.viewport_size().width), cx)
                }
                pages::Page::PullRequests => self
                    .pull_requests_page
                    .as_ref()
                    .expect("Pull requests is constructed before it is shown")
                    .clone()
                    .into_any_element(),
                pages::Page::Comparison => unreachable!(),
            };
            return root
                .size_full()
                .child(self.render_page_header(cx))
                .child(div().flex_1().min_h_0().child(body))
                .children(self.render_palette(cx))
                .into_any_element();
        }
        root.size_full()
            .child(
                div()
                    .debug_selector(|| "workbench".into())
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(self.render_workbench(f32::from(window.bounds().size.width), cx))
                    .child(self.sidebar_bounds_marker(cx)),
            )
            .child(self.render_footer(window, cx))
            .children(self.render_palette(cx))
            .into_any_element()
    }
}

impl Viewer {
    pub(super) fn change_counter_width(&self, compact: bool, window: &Window, cx: &App) -> Pixels {
        let font = Font {
            family: gpui::component::Theme::global(cx).font_family.clone(),
            features: self.change_counter_font_features(),
            ..Default::default()
        };
        let font_size = px(self.settings.ui.footer_font_size);
        // Reserve the same room in Overview and in every file. Fit ordinary
        // three-digit counts even with fonts that lack tabular figures.
        let width = ('0'..='9')
            .map(|digit| {
                let number = digit.to_string().repeat(3);
                let label = if compact {
                    format!("{number}/{number}")
                } else {
                    format!("Change {number} of {number}")
                };
                let run = TextRun {
                    len: label.len(),
                    font: font.clone(),
                    ..Default::default()
                };
                window
                    .text_system()
                    .shape_line(label.into(), font_size, &[run], None)
                    .width
            })
            .fold(px(0.), Pixels::max);
        px(f32::from(width).ceil() + 2.)
    }

    fn change_counter_font_features(&self) -> FontFeatures {
        let mut features = typography::features(self.settings.ui.ligatures)
            .0
            .as_ref()
            .clone();
        features.push(("tnum".into(), 1));
        FontFeatures(std::sync::Arc::new(features))
    }

    pub(super) fn render_change_counter(
        &self,
        total: usize,
        compact: bool,
        width: Pixels,
        cx: &App,
    ) -> AnyElement {
        let can_navigate = !self.standard_context_collapsed() && total > 0 && self.code().is_some();
        let (label, tooltip) = if can_navigate {
            let active = if self.view.effective() == ViewMode::Fluid {
                self.active_change
            } else {
                self.code()
                    .and_then(|code| code.standard.as_ref().ok()?.as_ref())
                    .and_then(|state| state.read(cx).change_navigation_position().0)
            };
            let current = active.map_or(0, |index| index + 1).min(total);
            let full = format!("Change {current} of {total}");
            let label = if compact || total >= 1000 {
                format!("{current}/{total}")
            } else {
                full.clone()
            };
            (label, full)
        } else {
            let label = if self.code().is_none() {
                String::new()
            } else if total == 0 {
                self.unchanged_file_summary().to_owned()
            } else {
                format!("{total} changes")
            };
            (label.clone(), label)
        };
        self.render_navigation_counter("change-counter", label, tooltip, width, can_navigate)
    }

    pub(super) fn render_overview_file_counter(
        &self,
        position: Option<(usize, usize)>,
        compact: bool,
        width: Pixels,
    ) -> AnyElement {
        let (label, tooltip) = if let Some((index, total)) = position {
            let current = index + 1;
            let full = format!("File {current} of {total}");
            let label = if compact || total >= 1000 {
                format!("{current}/{total}")
            } else {
                full.clone()
            };
            (label, full)
        } else if !matches!(self.comparison_state(), LoadState::Loading)
            && self
                .comparison()
                .is_some_and(|comparison| comparison.files().is_empty())
        {
            ("No files".to_owned(), String::new())
        } else {
            (String::new(), String::new())
        };
        self.render_navigation_counter(
            "overview-file-counter",
            label,
            tooltip,
            width,
            position.is_some(),
        )
    }

    fn render_navigation_counter(
        &self,
        id: &'static str,
        label: String,
        tooltip: String,
        width: Pixels,
        can_navigate: bool,
    ) -> AnyElement {
        div()
            .id(id)
            .when(can_navigate, |counter| {
                counter.debug_selector(move || id.into())
            })
            .w(width)
            .text_right()
            .whitespace_nowrap()
            .flex_shrink_0()
            .truncate()
            .font_features(self.change_counter_font_features())
            .child(label)
            .when(!tooltip.is_empty(), |counter| {
                counter.tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            })
            .into_any_element()
    }
    pub(super) fn render_status_indicator(&self, cx: &App) -> AnyElement {
        let slot = div()
            .id("status-indicator")
            .debug_selector(|| "comparison-status-indicator".into())
            .h_flex()
            .items_center()
            .justify_center()
            .w(px(self.settings.ui.footer_font_size))
            .flex_shrink_0();
        let theme = gpui::component::Theme::global(cx);
        let live_message = self.live.notice.as_ref().map(super::live::LiveNotice::text);
        let (message, color): (&str, _) = if let Some(message) = &self.config.error {
            (message, theme.danger)
        } else if let Some(message) = self
            .overview
            .error
            .as_ref()
            .filter(|_| self.selected_file.is_none())
        {
            (message, theme.warning)
        } else if let Some(message) = &self.layout.error {
            (message, theme.warning)
        } else if self.selected_file.is_none()
            && (self.loading_visible(LoadingKind::Overview)
                || self.loading_visible(LoadingKind::Comparison))
        {
            ("Updating overview…", theme.warning)
        } else {
            let Some(message) = live_message.as_deref() else {
                return slot.into_any_element();
            };
            if matches!(
                self.live.notice,
                Some(super::live::LiveNotice::UpdatingRecorded)
            ) && !self.loading_visible(LoadingKind::Live)
            {
                return slot.into_any_element();
            }
            (message, theme.warning)
        };
        let tooltip = message.to_owned();
        slot.child(
            gpui::component::Icon::new(IconName::Info)
                .size(px(self.settings.ui.footer_font_size))
                .text_color(color),
        )
        .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
        .into_any_element()
    }
}

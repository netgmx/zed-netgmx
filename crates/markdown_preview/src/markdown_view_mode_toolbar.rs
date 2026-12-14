use editor::{Editor, EditorSettings};
use gpui::{Empty, EventEmitter, Keystroke, Modifiers, Subscription, WeakEntity};
use language::BufferEvent;
use settings::{Settings as _, SettingsStore};
use ui::{Tooltip, prelude::*, text_for_keystroke};
use workspace::{
    ToolbarItemEvent, ToolbarItemLocation, ToolbarItemView, Workspace, item::ItemHandle,
};

use crate::markdown_preview_view::{MarkdownPreviewEvent, MarkdownPreviewView, MarkdownViewMode};

pub struct MarkdownViewModeToolbar {
    workspace: WeakEntity<Workspace>,
    active_item: Option<Box<dyn ItemHandle>>,
    show: bool,
    _buffer_subscription: Option<Subscription>,
    _preview_subscription: Option<Subscription>,
    _settings_subscription: Subscription,
}

impl MarkdownViewModeToolbar {
    pub fn new(workspace: WeakEntity<Workspace>, cx: &mut Context<Self>) -> Self {
        // It replaces the quick action bar's preview button, so the setting hiding that bar
        // hides it too.
        let settings_subscription = cx.observe_global::<SettingsStore>(|this, cx| {
            let show = EditorSettings::get_global(cx).toolbar.quick_actions;
            if show != this.show {
                this.show = show;
                cx.emit(ToolbarItemEvent::ChangeLocation(this.location(cx)));
                cx.notify();
            }
        });
        Self {
            workspace,
            active_item: None,
            show: EditorSettings::get_global(cx).toolbar.quick_actions,
            _buffer_subscription: None,
            _preview_subscription: None,
            _settings_subscription: settings_subscription,
        }
    }

    // Shown exactly when there's a mode to switch from, so the switch and the modes agree on
    // what's a Markdown file.
    fn location(&self, cx: &App) -> ToolbarItemLocation {
        if self.show && self.current_mode(cx).is_some() {
            ToolbarItemLocation::PrimaryRight
        } else {
            ToolbarItemLocation::Hidden
        }
    }

    fn current_mode(&self, cx: &App) -> Option<MarkdownViewMode> {
        let item = self.active_item.as_ref()?;
        MarkdownPreviewView::view_mode(item.as_ref(), cx)
    }

    fn render_mode_button(
        &self,
        id: &'static str,
        icon: IconName,
        tooltip: &'static str,
        mode: MarkdownViewMode,
        current_mode: MarkdownViewMode,
    ) -> impl IntoElement {
        let workspace = self.workspace.clone();
        let active_item = self.active_item.as_ref().map(|item| item.boxed_clone());
        let opens_to_the_side = mode == MarkdownViewMode::Preview;
        IconButton::new(id, icon)
            .icon_size(IconSize::Small)
            .toggle_state(mode == current_mode)
            .tooltip(move |_, cx| {
                if !opens_to_the_side {
                    return Tooltip::simple(tooltip, cx);
                }
                let alt_click = Keystroke {
                    key: "click".into(),
                    modifiers: Modifiers::alt(),
                    ..Default::default()
                };
                Tooltip::with_meta(
                    tooltip,
                    None,
                    format!(
                        "{} to open in a split",
                        text_for_keystroke(&alt_click.modifiers, &alt_click.key, cx)
                    ),
                    cx,
                )
            })
            .on_click(move |_, window, cx| {
                let Some(item) = active_item.as_ref() else {
                    return;
                };
                let to_the_side = opens_to_the_side && window.modifiers().alt;
                workspace
                    .update(cx, |workspace, cx| {
                        if to_the_side {
                            Self::open_preview_to_the_side(workspace, item.as_ref(), window, cx);
                        } else {
                            MarkdownPreviewView::set_view_mode(
                                workspace,
                                item.as_ref(),
                                mode,
                                window,
                                cx,
                            );
                        }
                    })
                    .ok();
            })
    }

    fn open_preview_to_the_side(
        workspace: &mut Workspace,
        item: &dyn ItemHandle,
        window: &mut Window,
        cx: &mut Context<Workspace>,
    ) {
        let editor = match item.downcast::<MarkdownPreviewView>() {
            Some(preview) => preview.read(cx).source_editor(),
            None => item.downcast::<Editor>(),
        };
        if let Some(editor) = editor
            && let Some(pane) = workspace.pane_for(item)
        {
            MarkdownPreviewView::open_preview_to_the_side_of_pane(
                workspace, editor, pane, window, cx,
            );
            // That focuses the source, which a Preview tab doesn't draw.
            item.item_focus_handle(cx).focus(window, cx);
        }
    }

    // A file's language can be detected after its editor becomes active.
    fn watch_buffer(&mut self, cx: &mut Context<Self>) {
        self._buffer_subscription = self
            .active_item
            .as_ref()
            .and_then(|item| MarkdownPreviewView::view_mode_buffer(item.as_ref(), cx))
            .map(|buffer| {
                cx.subscribe(&buffer, |this, _, event, cx| {
                    if matches!(event, BufferEvent::LanguageChanged(_)) {
                        cx.emit(ToolbarItemEvent::ChangeLocation(this.location(cx)));
                        cx.notify();
                    }
                })
            });
    }
}

impl EventEmitter<ToolbarItemEvent> for MarkdownViewModeToolbar {}

impl Render for MarkdownViewModeToolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(current_mode) = self.current_mode(cx).filter(|_| self.show) else {
            return Empty.into_any_element();
        };
        h_flex()
            .gap_1()
            .child(self.render_mode_button(
                "markdown-view-mode-edit",
                IconName::Pencil,
                "Edit",
                MarkdownViewMode::Edit,
                current_mode,
            ))
            .child(self.render_mode_button(
                "markdown-view-mode-preview",
                IconName::Eye,
                "Preview",
                MarkdownViewMode::Preview,
                current_mode,
            ))
            .child(self.render_mode_button(
                "markdown-view-mode-split",
                IconName::Split,
                "Edit and Preview Side by Side",
                MarkdownViewMode::Split,
                current_mode,
            ))
            .into_any_element()
    }
}

impl ToolbarItemView for MarkdownViewModeToolbar {
    fn set_active_pane_item(
        &mut self,
        active_pane_item: Option<&dyn ItemHandle>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> ToolbarItemLocation {
        self.active_item = active_pane_item.map(ItemHandle::boxed_clone);
        cx.notify();
        // A preview can switch to another file's editor while it stays the active item.
        self._preview_subscription = active_pane_item
            .and_then(|item| item.downcast::<MarkdownPreviewView>())
            .map(|preview| {
                cx.subscribe(&preview, |this, _, event, cx| {
                    if let MarkdownPreviewEvent::SourceEditorChanged = event {
                        this.watch_buffer(cx);
                        cx.emit(ToolbarItemEvent::ChangeLocation(this.location(cx)));
                        cx.notify();
                    }
                })
            });
        self.watch_buffer(cx);
        self.location(cx)
    }
}

use gpui::{Empty, Entity, EventEmitter, Subscription, WeakEntity};
use language::{Buffer, BufferEvent};
use ui::{Tooltip, prelude::*};
use workspace::{
    ToolbarItemEvent, ToolbarItemLocation, ToolbarItemView, Workspace, item::ItemHandle,
};

use crate::markdown_preview_view::{MarkdownPreviewView, MarkdownViewMode};

pub struct MarkdownViewModeToolbar {
    workspace: WeakEntity<Workspace>,
    active_item: Option<Box<dyn ItemHandle>>,
    _buffer_subscription: Option<Subscription>,
}

impl MarkdownViewModeToolbar {
    pub fn new(workspace: WeakEntity<Workspace>) -> Self {
        Self {
            workspace,
            active_item: None,
            _buffer_subscription: None,
        }
    }

    fn location(buffer: &Entity<Buffer>, cx: &App) -> ToolbarItemLocation {
        let is_markdown = buffer
            .read(cx)
            .language()
            .is_some_and(|language| language.name() == "Markdown");
        if is_markdown {
            ToolbarItemLocation::PrimaryRight
        } else {
            ToolbarItemLocation::Hidden
        }
    }

    fn current_mode(&self, cx: &App) -> Option<MarkdownViewMode> {
        let item = self.active_item.as_ref()?;
        let workspace = self.workspace.upgrade()?;
        MarkdownPreviewView::view_mode(workspace.read(cx), item.as_ref(), cx)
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
        IconButton::new(id, icon)
            .icon_size(IconSize::Small)
            .toggle_state(mode == current_mode)
            .tooltip(Tooltip::text(tooltip))
            .on_click(move |_, window, cx| {
                let Some(item) = active_item.as_ref() else {
                    return;
                };
                workspace
                    .update(cx, |workspace, cx| {
                        MarkdownPreviewView::set_view_mode(
                            workspace,
                            item.as_ref(),
                            mode,
                            window,
                            cx,
                        );
                    })
                    .ok();
            })
    }
}

impl EventEmitter<ToolbarItemEvent> for MarkdownViewModeToolbar {}

impl Render for MarkdownViewModeToolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(current_mode) = self.current_mode(cx) else {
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
        self._buffer_subscription = None;
        cx.notify();
        let Some(buffer) =
            active_pane_item.and_then(|item| MarkdownPreviewView::view_mode_buffer(item, cx))
        else {
            return ToolbarItemLocation::Hidden;
        };
        // A file's language can be detected after its editor becomes active.
        self._buffer_subscription = Some(cx.subscribe(&buffer, |_, buffer, event, cx| {
            if matches!(event, BufferEvent::LanguageChanged(_)) {
                cx.emit(ToolbarItemEvent::ChangeLocation(Self::location(
                    &buffer, cx,
                )));
                cx.notify();
            }
        }));
        Self::location(&buffer, cx)
    }
}

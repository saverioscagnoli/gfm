use std::collections::HashSet;
use std::ops::Range;
use std::path::Path;
use std::path::PathBuf;

use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use traccia::error;
use traccia::info;

use crate::nav;
use crate::settings::Settings;
use crate::ui;

pub struct Browser {
    req_id: u64,
    state: nav::Navigation,
    visible: Vec<usize>,
    selected: HashSet<PathBuf>,
    selection_anchor: Option<PathBuf>,
    focus_handle: gpui::FocusHandle,
    scrollbar: ui::ScrollbarList,
}

impl Browser {
    pub fn new(cx: &mut gpui::Context<Self>) -> Self {
        let mut this = Self {
            req_id: 0,
            state: nav::Navigation::default(),
            visible: Vec::new(),
            selected: HashSet::new(),
            selection_anchor: None,
            focus_handle: cx.focus_handle(),
            scrollbar: ui::ScrollbarList::default(),
        };

        let path = this.state.path.clone();

        this.load(path, cx);

        cx.observe_global::<Settings>(|this, cx| {
            this.visible = this.visible_indices(cx);
            cx.notify();
        })
        .detach();
        info!("observing settings changes in browser");

        this
    }

    #[inline]
    pub fn visible(&self) -> &[usize] {
        &self.visible
    }

    #[inline]
    pub fn selected(&self) -> &HashSet<PathBuf> {
        &self.selected
    }

    pub fn select_entry(&mut self, i: usize, ctrl: bool, shift: bool) {
        let path = &self.state.entries[i].path;

        if shift {
            let anchor_row = self.selection_anchor.as_ref().and_then(|a| {
                self.visible
                    .iter()
                    .position(|&idx| &self.state.entries[idx].path == a)
            });

            let clicked_row = self.visible.iter().position(|&idx| idx == i);

            if let (Some(a), Some(b)) = (anchor_row, clicked_row) {
                if !ctrl {
                    self.selected.clear();
                }

                for &idx in &self.visible[a.min(b)..=a.max(b)] {
                    self.selected.insert(self.state.entries[idx].path.clone());
                }

                return;
            }
        }

        if ctrl {
            if !self.selected.remove(path) {
                self.selected.insert(path.clone());
            }
        } else {
            self.selected.clear();
            self.selected.insert(path.clone());
        }

        self.selection_anchor = Some(path.clone());
    }

    pub fn select_all(&mut self, cx: &mut gpui::Context<Self>) {
        self.selected = self
            .visible
            .iter()
            .map(|&i| self.state.entries[i].path.clone())
            .collect();

        self.selection_anchor = self
            .visible
            .first()
            .map(|&i| self.state.entries[i].path.clone());

        cx.notify();
    }

    pub fn focus_handle(&self) -> &gpui::FocusHandle {
        &self.focus_handle
    }

    pub fn load<P>(&mut self, path: P, cx: &mut gpui::Context<Self>)
    where
        P: AsRef<Path>,
    {
        let path = path.as_ref();
        self.req_id += 1;

        let req_id = self.req_id;

        self.state.path = path.to_path_buf();
        self.state.entries.clear();
        self.visible.clear();
        self.state.loading = true;
        self.selected.clear();
        self.selection_anchor = None;
        cx.notify();

        let task = nav::list_dir(&self.state.path, cx);

        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.req_id != req_id {
                    return;
                }

                this.state.loading = false;

                match res {
                    Ok(e) => {
                        this.state.entries = e;
                        this.visible = this.visible_indices(cx);
                    }
                    Err(e) => error!("failed to change navigation state: {}", e),
                }

                cx.notify();
            });
        })
        .detach();
    }

    fn visible_indices(&self, cx: &mut gpui::Context<Self>) -> Vec<usize> {
        let settings = cx.global::<Settings>();
        let entries = &self.state.entries;

        let mut visible = (0..entries.len())
            .filter(|&i| settings.show_hidden || !entries[i].is_hidden())
            .collect::<Vec<usize>>();

        visible.sort_unstable_by(|&a, &b| {
            let a = &entries[a];
            let b = &entries[b];

            let a_is_dir = matches!(a.kind, nav::EntryKind::Directory);
            let b_is_dir = matches!(b.kind, nav::EntryKind::Directory);

            b_is_dir.cmp(&a_is_dir).then_with(|| a.name.cmp(&b.name))
        });

        visible
    }

    pub fn entry(
        i: usize,
        e: &nav::Entry,
        selected: bool,
        cx: &mut gpui::Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = cx.global::<ui::Theme>();
        let path = e.path.clone();

        div()
            .id(format!("entry-{}", i))
            .w_full()
            .h(ui::BROWSER_ENTRY_HEIGHT)
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .when_else(
                selected,
                |div| {
                    div.bg(theme.selection_background)
                        .text_color(theme.selection_foreground)
                },
                |div| div.hover(|s| s.bg(theme.surface_hover)),
            )
            .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _w, cx| {
                let mods = ev.modifiers();

                match ev.click_count() {
                    1 => this.select_entry(i, mods.control, mods.shift),
                    2 => this.load(&path, cx),
                    _ => {}
                }
            }))
            .child(e.icon())
            .child(e.name.clone())
    }
}

impl gpui::Render for Browser {
    fn render(
        &mut self,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();
        let row_count = self.visible.len();

        let list = gpui::uniform_list(
            "browser-entries",
            row_count,
            cx.processor(|this, range: Range<usize>, _win, cx| {
                range
                    .map(|row| {
                        let i = this.visible[row];
                        let e = &this.state.entries[i];
                        let selected = this.selected.contains(&e.path);
                        Self::entry(i, e, selected, cx)
                    })
                    .collect()
            }),
        );

        self.scrollbar
            .wrap(
                list,
                row_count,
                ui::BROWSER_ENTRY_HEIGHT,
                theme.border_strong,
            )
            .track_focus(&self.focus_handle)
    }
}

use std::ops::Range;

use gpui_kit::InteractiveElement;
use gpui_kit::ParentElement;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::base::CheckboxState;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::px;
use gpui_kit::rgb;
use traccia::error;

use crate::FM;
use crate::actions::SearchScope;
use crate::assets::icon;
use crate::nav;
use crate::ui;

impl FM {
    fn entry(
        &self,
        cx: &mut gpui_kit::Context<Self>,
        en: &nav::Entry,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let path = en.path().to_path_buf();
        let is_dir = en.is_dir();
        let selected = self.selected.contains(en.path());

        div()
            .id(format!("e-{}", en.path().display()))
            .w_full()
            .h_12()
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .hover(|style| {
                if !selected {
                    style.bg(rgb(0x252525))
                } else {
                    style
                }
            })
            .when(selected, |el| el.bg(rgb(0x363636)))
            .on_click(
                cx.listener(move |this, ev: &gpui_kit::ClickEvent, win, cx| {
                    if ev.modifiers().control && ev.standard_click() {
                        if selected {
                            this.selected.remove(&path);
                        } else {
                            this.selected.insert(path.clone());
                        }
                        return;
                    }

                    if ev.click_count() == 2 && is_dir {
                        if let Err(e) = this.navigate(&path, win, cx) {
                            error!("{}", e);
                        }
                    } else if ev.click_count() == 1 {
                        this.selected.clear();
                        this.selected.insert(path.clone());
                    }
                }),
            )
            .when(self.settings.show_checkboxes, |d| {
                d.child(
                    ui::checkbox(format!("e-checkbox-{}", en.path().display()), selected, cx)
                        .on_change({
                            let path = en.path().to_path_buf();
                            let entity = cx.entity().downgrade();

                            move |state, _, _, cx| {
                                cx.stop_propagation();

                                let _ = entity.update(cx, |this, cx| {
                                    if state == CheckboxState::Checked {
                                        this.selected.insert(path.clone());
                                    } else {
                                        this.selected.remove(&path);
                                    }

                                    cx.notify();
                                });
                            }
                        }),
                )
            })
            .child(icon(en.icon()).size(px(32.)))
            .child(en.name().to_owned())
    }

    fn visible_entries(&self) -> &[nav::Entry] {
        match self.search_scope {
            Some(SearchScope::Global) => &self.search_results,
            _ => &self.entries,
        }
    }

    pub(crate) fn visible_indices(&self, cx: &gpui_kit::Context<Self>) -> Vec<usize> {
        let query = match self.search_scope {
            Some(SearchScope::Local) => self.search.read(cx).value().to_lowercase(),
            _ => String::new(),
        };

        self.visible_entries()
            .iter()
            .enumerate()
            .filter(|(_, entry)| self.settings.show_hidden || !entry.is_hidden())
            .filter(|(_, entry)| query.is_empty() || entry.name().to_lowercase().contains(&query))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn files(
        &self,
        indices: Vec<usize>,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(
                gpui_kit::uniform_list(
                    "files",
                    indices.len(),
                    cx.processor(move |this, range: Range<usize>, _window, cx| {
                        range
                            .map(|i| this.entry(cx, &this.visible_entries()[indices[i]]))
                            .collect::<Vec<_>>()
                    }),
                )
                .track_scroll(&self.files_scroll)
                .size_full(),
            )
            .vertical_scrollbar(&self.files_scroll)
    }
}

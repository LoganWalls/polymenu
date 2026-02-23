use gpui::prelude::*;
use gpui::{
    actions, div, rgb, uniform_list, Context, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyBinding, ParentElement, Render, SharedString, Styled,
    Subscription, UniformListScrollHandle, Window,
};
use gpui_component::input::{Input, InputEvent, InputState};
use std::collections::BTreeSet;

use crate::polymenu::{self, Polymenu};

// ── Actions ──────────────────────────────────────────────────────────

actions!(polymenu, [CursorUp, CursorDown, Submit, Close, ToggleSelection]);

// ── Keybindings ──────────────────────────────────────────────────────

pub fn bind_keys(cx: &mut gpui::App) {
    cx.bind_keys([
        KeyBinding::new("up", CursorUp, None),
        KeyBinding::new("ctrl-k", CursorUp, None),
        KeyBinding::new("ctrl-p", CursorUp, None),
        KeyBinding::new("down", CursorDown, None),
        KeyBinding::new("ctrl-j", CursorDown, None),
        KeyBinding::new("ctrl-n", CursorDown, None),
        KeyBinding::new("enter", Submit, None),
        KeyBinding::new("escape", Close, None),
        KeyBinding::new("ctrl-d", Close, None),
        KeyBinding::new("tab", ToggleSelection, None),
    ]);
}

// ── Item ─────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct Item {
    pub display: String,
    pub value: String,
}

fn parse_items(input: &serde_json::Value) -> Vec<Item> {
    match input {
        serde_json::Value::Array(arr) => arr
            .iter()
            .map(|v| match v {
                serde_json::Value::String(s) => Item {
                    display: s.clone(),
                    value: s.clone(),
                },
                serde_json::Value::Object(obj) => {
                    let display = obj
                        .get("key")
                        .or_else(|| obj.get("name"))
                        .or_else(|| obj.get("display"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let value = obj
                        .get("value")
                        .or_else(|| obj.get("key"))
                        .or_else(|| obj.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    Item { display, value }
                }
                other => {
                    let s = other.to_string();
                    Item {
                        display: s.clone(),
                        value: s,
                    }
                }
            })
            .collect(),
        serde_json::Value::String(s) => s
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| Item {
                display: l.to_string(),
                value: l.to_string(),
            })
            .collect(),
        _ => vec![],
    }
}

// ── App View ─────────────────────────────────────────────────────────

pub struct AppView {
    #[allow(dead_code)]
    pm: Polymenu,
    items: Vec<Item>,
    filtered: Vec<usize>,
    cursor: usize,
    selected: BTreeSet<usize>,
    case_sensitive: bool,
    input_state: Entity<InputState>,
    focus_handle: FocusHandle,
    scroll_handle: UniformListScrollHandle,
    query: String,
    _subscription: Subscription,
}

impl AppView {
    pub fn new(pm: Polymenu, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = parse_items(&pm.input);
        let filtered: Vec<usize> = (0..items.len()).collect();
        let case_sensitive: bool = pm.option_or("case_sensitive", false);

        let input_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            if let Some(placeholder) = pm.option::<String>("placeholder") {
                state = state.placeholder(placeholder);
            }
            state
        });

        let subscription = cx.subscribe_in(&input_state, window, |this: &mut Self, state, event: &InputEvent, _window, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                this.refilter();
                this.cursor = 0;
                cx.notify();
            }
        });

        let focus_handle = cx.focus_handle();

        // Focus the input on creation
        input_state.update(cx, |state, cx| {
            state.focus(window, cx);
        });

        Self {
            items,
            filtered,
            cursor: 0,
            selected: BTreeSet::new(),
            case_sensitive,
            input_state,
            focus_handle,
            scroll_handle: UniformListScrollHandle::new(),
            query: String::new(),
            pm,
            _subscription: subscription,
        }
    }

    fn refilter(&mut self) {
        let q = if self.case_sensitive {
            self.query.clone()
        } else {
            self.query.to_lowercase()
        };

        if q.is_empty() {
            self.filtered = (0..self.items.len()).collect();
        } else {
            self.filtered = self
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    let hay = if self.case_sensitive {
                        item.display.clone()
                    } else {
                        item.display.to_lowercase()
                    };
                    hay.contains(&q)
                })
                .map(|(i, _)| i)
                .collect();
        }
    }

    fn handle_cursor_up(&mut self, _: &CursorUp, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.filtered.is_empty() && self.cursor > 0 {
            self.cursor -= 1;
            self.scroll_handle
                .scroll_to_item(self.cursor, gpui::ScrollStrategy::Top);
            cx.notify();
        }
    }

    fn handle_cursor_down(
        &mut self,
        _: &CursorDown,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.filtered.is_empty() && self.cursor < self.filtered.len() - 1 {
            self.cursor += 1;
            self.scroll_handle
                .scroll_to_item(self.cursor, gpui::ScrollStrategy::Bottom);
            cx.notify();
        }
    }

    fn handle_submit(&mut self, _: &Submit, _window: &mut Window, cx: &mut Context<Self>) {
        let values: Vec<&str> = if self.selected.is_empty() {
            if let Some(&idx) = self.filtered.get(self.cursor) {
                vec![self.items[idx].value.as_str()]
            } else {
                vec![]
            }
        } else {
            self.selected
                .iter()
                .map(|&idx| self.items[idx].value.as_str())
                .collect()
        };
        polymenu::print(&values);
        polymenu::close(cx);
    }

    fn handle_close(&mut self, _: &Close, _window: &mut Window, cx: &mut Context<Self>) {
        polymenu::close(cx);
    }

    fn handle_toggle_selection(
        &mut self,
        _: &ToggleSelection,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(&idx) = self.filtered.get(self.cursor) {
            if !self.selected.remove(&idx) {
                self.selected.insert(idx);
            }
            if self.cursor < self.filtered.len() - 1 {
                self.cursor += 1;
            }
            cx.notify();
        }
    }
}

impl Focusable for AppView {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for AppView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let filtered = self.filtered.clone();
        let items = self.items.clone();
        let cursor = self.cursor;
        let selected = self.selected.clone();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x1a1a2e))
            .text_color(rgb(0xe0e0e0))
            .track_focus(&self.focus_handle(cx))
            .on_action(cx.listener(Self::handle_cursor_up))
            .on_action(cx.listener(Self::handle_cursor_down))
            .on_action(cx.listener(Self::handle_submit))
            .on_action(cx.listener(Self::handle_close))
            .on_action(cx.listener(Self::handle_toggle_selection))
            .child(
                div()
                    .p(gpui::px(8.0))
                    .child(Input::new(&self.input_state)),
            )
            .child(
                div()
                    .px(gpui::px(4.0))
                    .pb(gpui::px(4.0))
                    .text_sm()
                    .text_color(rgb(0x888888))
                    .child(SharedString::from(format!(
                        "{} / {}",
                        filtered.len(),
                        items.len()
                    ))),
            )
            .child(
                uniform_list(
                    "item-list",
                    filtered.len(),
                    move |range, _window, _cx| {
                        range
                            .map(|ix| {
                                let item_idx = filtered[ix];
                                let item = &items[item_idx];
                                let is_cursor = ix == cursor;
                                let is_selected = selected.contains(&item_idx);

                                div()
                                    .id(SharedString::from(format!("item-{ix}")))
                                    .px(gpui::px(12.0))
                                    .py(gpui::px(4.0))
                                    .text_sm()
                                    .text_color(rgb(0xe0e0e0))
                                    .when(is_cursor, |el| el.bg(rgb(0x16213e)))
                                    .when(is_selected, |el| {
                                        el.text_color(rgb(0x8ec8f6))
                                            .font_weight(gpui::FontWeight::BOLD)
                                    })
                                    .when(!is_cursor, |el| {
                                        el.hover(|style| style.bg(rgb(0x0f3460)))
                                    })
                                    .cursor_pointer()
                                    .child(SharedString::from(item.display.clone()))
                            })
                            .collect()
                    },
                )
                .track_scroll(self.scroll_handle.clone())
                .flex_grow()
                .min_h_0(),
            )
    }
}

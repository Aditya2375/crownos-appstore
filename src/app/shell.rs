use crownui::{
    kit::{
        INTER_FAMILY, TextInputOptions, sidebar_search, sidebar_with_header, slide_transition,
        title_bar_spacer, toast_host, window_controls,
    },
    prelude::{Styled, View, hstack},
};

use crate::{
    state::Store,
    views::{build_page, sidebar_menus},
};

/// Sidebar, search and the current page on the frame glass.
pub fn shell(store: Store) -> impl View + use<> {
    let content = slide_transition(store.page, move |cx, ordinal| {
        build_page(cx, store, ordinal)
    })
    .flex_1();
    let search = sidebar_search(store.query).placeholder("Search apps");
    let controls = hstack((title_bar_spacer(), window_controls())).flex_1();
    let window = sidebar_with_header(
        sidebar_menus(store),
        (title_bar_spacer(), search, controls),
        content,
    );
    toast_host(window)
        .w_full()
        .h_full()
        .font_family(INTER_FAMILY)
}

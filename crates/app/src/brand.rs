//! TripleF's mark in the UI: 16 px at the top of the sidebar and a larger one on the About page.
//!
//! The mark is multi-color, so it is a PNG (`cargo run -p genicon` renders it from the logo at 2x)
//! rather than an SVG drawn as a one-color mask like the UI icons.

use std::sync::{Arc, LazyLock};

use gpui::{AnyElement, Image, ImageFormat, IntoElement, ParentElement, Styled, div, img};

use crate::theme;

static SMALL: LazyLock<Arc<Image>> =
    LazyLock::new(|| png(include_bytes!("../assets/brand/triplef-32.png")));
static LARGE: LazyLock<Arc<Image>> =
    LazyLock::new(|| png(include_bytes!("../assets/brand/triplef-96.png")));

fn png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

/// Sidebar mark: 16 px, centered on the sidebar's icon column (the Home row and the tree icons
/// below it), with a little more room before the back button than between the nav buttons.
pub(crate) fn sidebar_mark() -> impl IntoElement {
    div()
        .flex_none()
        .ml(theme::s_4())
        .mr(theme::s_8())
        .child(if theme::ui_preview() {
            div()
                .size(theme::s_24())
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::r_8())
                .bg(theme::signal())
                .text_color(theme::on_signal())
                .text_size(theme::fs_14())
                .font_weight(gpui::FontWeight::BOLD)
                .child("F")
                .into_any_element()
        } else {
            img(SMALL.clone()).size(theme::icon()).into_any_element()
        })
}

/// About page mark, shown next to the app name and version.
pub(crate) fn about_mark() -> AnyElement {
    img(LARGE.clone())
        .size(crate::theme::scaled_px(56.))
        .flex_none()
        .into_any_element()
}

//! 1–2 hop File Graph neighbor explorer strip (`design/outliner.md` Wave 2B).

use crate::gpui::tokens::{chrome_border_ref, morph_card_radius_px, morph_chip_radius_px, rgba8};
use crate::gpui_app::SharbhDesktopView;
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};

/// Renders the compact 1–2 hop neighbor explorer tree below the active Outliner document.
pub fn render_neighbors_strip(
    view: &SharbhDesktopView,
    cx: &mut Context<'_, SharbhDesktopView>,
) -> impl IntoElement {
    let theme_id = view.shell.theme_ref();
    let palette = view.shell.active_palette();
    let chrome = palette.chrome();
    let intent = view.shell.active_effect_intent();
    let card_r = morph_card_radius_px(intent);
    let chip_r = morph_chip_radius_px(intent);
    let border = chrome_border_ref(theme_id, chrome);

    let mut box_el = div()
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .rounded(px(card_r))
        .bg(rgba8(chrome.bg_recessed))
        .border_1()
        .border_color(rgba8(border));

    let Some(model) = &view.outliner.neighbors else {
        return box_el.child(
            div()
                .text_xs()
                .text_color(rgba8(chrome.fg_muted))
                .child("Neighbors: dormant (open a marked vault page to inspect 1-2 hops)."),
        );
    };

    box_el =
        box_el.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba8(chrome.fg_primary))
                        .child(format!(
                            "Neighbors: {} ({} hop max, {} nodes)",
                            model.center_slug,
                            model.max_depth,
                            model.nodes.len()
                        )),
                )
                .child(div().text_xs().text_color(rgba8(chrome.fg_muted)).child(
                    if model.truncated {
                        "truncated"
                    } else {
                        "complete"
                    },
                )),
        );

    let mut row = div().flex().flex_row().flex_wrap().gap_1();
    for (idx, node) in model.nodes.iter().take(24).enumerate() {
        let slug = node.slug.clone();
        row = row.child(
            div()
                .id(SharedString::from(format!("neighbor-node-{idx}")))
                .px_2()
                .py_0p5()
                .rounded(px(chip_r))
                .bg(rgba8(if node.hop == 0 {
                    chrome.bg_selection
                } else {
                    chrome.bg_canvas
                }))
                .border_1()
                .border_color(rgba8(border))
                .text_xs()
                .text_color(rgba8(if node.hop == 0 {
                    chrome.accent_primary
                } else {
                    chrome.fg_primary
                }))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.outliner.active_slug = slug.clone();
                    this.status_message = format!("Selected neighbor page: {slug}");
                    cx.notify();
                }))
                .child(format!("h{} {}", node.hop, node.title)),
        );
    }
    box_el.child(row)
}

use super::*;

pub fn row() -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .flex_shrink_0()
}

pub fn col() -> Div {
    div().flex().flex_col().gap_2()
}

pub fn label(s: impl Into<String>) -> Div {
    div()
        .min_w_0()
        .flex_1()
        .truncate()
        .child(s.into())
}

pub fn btn(
    cx: &Context<Viewer>,
    id: &'static str,
    title: impl Into<String>,
    active: bool,
    action: impl Fn(&mut Viewer, &mut Context<Viewer>) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_shrink_0()
        .whitespace_nowrap()
        .px_2()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .text_color(rgb(INK))
        .bg(rgb(if active {
            0x245acc
        } else {
            0x273449
        }))
        .hover(|s| s.bg(rgb(0x39619b)))
        .child(title.into())
        .on_click(cx.listener(move |v, _, _, cx| {
            action(v, cx);
            cx.notify();
        }))
}

pub fn modal_button(
    cx: &Context<Viewer>,
    id: &'static str,
    title: &'static str,
    p: Modal,
) -> Stateful<Div> {
    btn(cx, id, title, false, move |v, cx| {
        v.edit = None;
        v.session.play = false;
        v.modal = Some(p);
        v.modal_error.clear();
        v.drag = None;
        v.slider = None;
        if p == Modal::Analysis {
            v.analyze(cx);
        }
        if p == Modal::Planner
            && let Some(frame) = &v.frame
        {
            v.plan = Inputs::from_frame(frame);
        }
        if p == Modal::Batch {
            v.session.include = false;
            v.session.all =
                v.session.visible.is_empty() || v.session.visible.len() == v.session.items.len();
        }

        if p == Modal::Export {
            v.session.categories = [
                false,
                v.session
                    .items
                    .iter()
                    .any(|t| v.session.review.state(&t.path) == 1),
                false,
                false,
            ];
        }
    })
}

pub(super) fn heading(s: impl Into<String>) -> Div {
    div()
        .text_color(rgb(CYAN))
        .font_weight(FontWeight::SEMIBOLD)
        .child(s.into())
}

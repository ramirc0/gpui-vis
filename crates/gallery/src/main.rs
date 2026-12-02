//! The windowed gallery: a list of examples beside the selected one, with its redraw time in the corner.

use std::{borrow::Cow, cell::RefCell, rc::Rc};

use gallery::{
    Example, FONT, FONT_FAMILY, examples,
    pace::{Pace, logs, readout, timed},
};
use gpui::{
    AnyView, App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

struct Gallery {
    examples: Vec<Example>,
    selected: usize,
    page: AnyView,
    pace: Rc<RefCell<Pace>>,
}

impl Gallery {
    fn new(cx: &mut Context<Self>) -> Self {
        let examples = examples();
        let page = (examples[0].open)(cx);
        Self {
            pace: Rc::new(RefCell::new(Pace::of(examples[0].name))),
            examples,
            selected: 0,
            page,
        }
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected = index;
        self.page = (self.examples[index].open)(cx);
        self.pace.replace(Pace::of(self.examples[index].name));
        if logs() {
            eprintln!("page {}", self.examples[index].name);
        }
        cx.notify();
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names = self.examples.iter().enumerate().map(|(index, example)| {
            div()
                .id(example.name)
                .px_3()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .when(index == self.selected, |name| name.bg(rgb(0xe5e7eb)))
                .hover(|name| name.bg(rgb(0xf3f4f6)))
                .on_click(cx.listener(move |gallery, _, _, cx| gallery.select(index, cx)))
                .child(example.name)
        });
        div()
            .size_full()
            .flex()
            .bg(gpui::white())
            .text_color(rgb(0x1f2937))
            .font_family(FONT_FAMILY)
            .child(
                div()
                    .id("pages")
                    .overflow_y_scroll()
                    .w(px(180.))
                    .p_2()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .border_r_1()
                    .border_color(rgb(0xe5e7eb))
                    .children(names),
            )
            .child(
                div()
                    .flex_1()
                    .p_4()
                    .relative()
                    .child(timed(self.page.clone(), self.pace.clone()))
                    .child(
                        readout(self.pace.clone())
                            .absolute()
                            .top_0()
                            .right_4()
                            .w(px(160.))
                            .h_4(),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(FONT)])
            .expect("the bundled font loads");
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("gpui-vis gallery".into()),
                ..Default::default()
            }),
            app_id: Some("gpui-vis-gallery".into()),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(Gallery::new))
            .expect("the gallery window opens");
        cx.activate(true);
    });
}

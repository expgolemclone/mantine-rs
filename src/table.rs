use crate::{
    ScrollArea,
    classes::{data_list, table as css},
    theme::*,
};
use leptos::{context::Provider, prelude::*};

#[derive(Clone, Copy)]
struct Options {
    striped: Option<&'static str>,
    highlight: bool,
    sticky: bool,
    row_border: bool,
    column_border: bool,
    top: bool,
    styles: StoredValue<Styles>,
}
impl Options {
    fn class(self, key: &str, base: &str) -> String {
        self.styles.with_value(|s| s.classes(key, base))
    }
    fn style(self, key: &str) -> String {
        self.styles.with_value(|s| s.css(key, ""))
    }
}

#[component]
pub fn Table(
    #[prop(optional)] striped: bool,
    #[prop(optional)] stripe_even: bool,
    #[prop(optional)] highlight_on_hover: bool,
    #[prop(default = true)] with_row_borders: bool,
    #[prop(optional)] with_column_borders: bool,
    #[prop(optional)] with_table_border: bool,
    #[prop(optional)] tabular_nums: bool,
    #[prop(optional)] sticky_header: bool,
    #[prop(optional, into)] sticky_header_offset: String,
    #[prop(optional, into)] layout: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] caption_side: String,
    #[prop(optional, into)] border_color: String,
    #[prop(optional, into)] striped_color: String,
    #[prop(optional, into)] highlight_on_hover_color: String,
    #[prop(default="7".into(),into)] vertical_spacing: String,
    #[prop(optional, into)] horizontal_spacing: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Table");
    let mut vars = String::new();
    for (key, value) in [
        ("layout", layout),
        ("caption-side", caption_side.clone()),
        ("horizontal-spacing", spacing(&horizontal_spacing)),
        ("vertical-spacing", spacing(&vertical_spacing)),
        ("border-color", color(&border_color)),
        ("striped-color", color(&striped_color)),
        ("highlight-on-hover-color", color(&highlight_on_hover_color)),
        ("sticky-header-offset", length(&sticky_header_offset)),
    ] {
        set(&mut vars, &format!("--table-{key}"), &value);
    }
    let class = styles.classes("table", css::TABLE);
    let style = styles.css("table", &vars);
    let ctx = Options {
        striped: striped.then_some(if stripe_even { "even" } else { "odd" }),
        highlight: highlight_on_hover,
        sticky: sticky_header,
        row_border: with_row_borders,
        column_border: with_column_borders,
        top: caption_side == "top",
        styles: StoredValue::new(styles),
    };
    view! {<table class=class style=style data-variant=opt(variant)
    data-with-table-border=flag(with_table_border) data-tabular-nums=flag(tabular_nums)><Provider value=ctx>{children()}</Provider></table>}
}

#[component]
pub fn TableScrollContainer(
    #[prop(into)] min_width: String,
    #[prop(optional, into)] max_height: String,
    #[prop(optional, into)] overflow: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("TableScrollContainer");
    let mut vars = String::new();
    set(&mut vars, "--table-min-width", &length(&min_width));
    set(&mut vars, "--table-max-height", &length(&max_height));
    set(&mut vars, "--table-overflow", &overflow);
    let class = styles.classes("scrollContainer", css::SCROLL_CONTAINER);
    let style = styles.css("scrollContainer", &vars);
    let inner = view! {
        <div class=styles.classes("scrollContainerInner", css::SCROLL_CONTAINER_INNER)
            style=styles.css("scrollContainerInner", "")>{children()}</div>
    };
    if overflow.is_empty() {
        let offset = if max_height.is_empty() { "x" } else { "xy" };
        let styles = Styles::default().class("root", class).style("root", style);
        view! { <ScrollArea offset_scrollbars=offset styles>{inner}</ScrollArea> }.into_any()
    } else {
        view! { <div class=class style=style>{inner}</div> }.into_any()
    }
}

#[component]
pub fn TableTr(children: Children) -> impl IntoView {
    let opts = expect_context::<Options>();
    view! {<tr class=opts.class("tr",css::TR) style=opts.style("tr") data-with-row-border=flag(opts.row_border)
    data-striped=opts.striped data-hover=flag(opts.highlight)>{children()}</tr>}
}

macro_rules! cell{
    ($name:ident,$el:ident,$class:ident)=>{
        #[component]
        pub fn $name(#[prop(optional)]colspan:Option<u32>,#[prop(optional)]rowspan:Option<u32>,children:Children)->impl IntoView{
            let opts=expect_context::<Options>();
            view!{<$el class=opts.class(stringify!($el),css::$class) style=opts.style(stringify!($el))
                data-with-column-border=flag(opts.column_border) colspan=colspan rowspan=rowspan>{children()}</$el>}
        }
    };
}
cell!(TableTh, th, TH);
cell!(TableTd, td, TD);

#[component]
pub fn TableThead(children: Children) -> impl IntoView {
    let opts = expect_context::<Options>();
    view! {<thead class=opts.class("thead",css::THEAD) style=opts.style("thead") data-sticky=flag(opts.sticky)>{children()}</thead>}
}
#[component]
pub fn TableTbody(children: Children) -> impl IntoView {
    let opts = expect_context::<Options>();
    view! {<tbody class=opts.class("tbody",css::TBODY) style=opts.style("tbody")>{children()}</tbody>}
}
#[component]
pub fn TableTfoot(children: Children) -> impl IntoView {
    let opts = expect_context::<Options>();
    view! {<tfoot class=opts.class("tfoot","mantine-Table-tfoot") style=opts.style("tfoot")>{children()}</tfoot>}
}
#[component]
pub fn TableCaption(children: Children) -> impl IntoView {
    let opts = expect_context::<Options>();
    view! {<caption class=opts.class("caption",css::CAPTION) style=opts.style("caption")
    data-side=if opts.top{"top"}else{"bottom"}>{children()}</caption>}
}

#[component]
pub fn DataList(
    #[prop(optional)] vertical: bool,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] gap: String,
    #[prop(optional, into)] label_width: String,
    #[prop(optional)] with_divider: bool,
    children: Children,
) -> impl IntoView {
    let mut css = String::new();
    set(&mut css, "--data-list-gap", &spacing(&gap));
    set(&mut css, "--data-list-label-width", &length(&label_width));
    set(&mut css, "--data-list-fz", &font_size(&size));
    set(
        &mut css,
        "--data-list-lh",
        &size_var("mantine-line-height", &size),
    );
    view! {<dl class=data_list::ROOT style=css data-size=opt(size) data-with-divider=flag(with_divider)
    data-orientation=if vertical{"vertical"}else{"horizontal"}>{children()}</dl>}
}
#[component]
pub fn DataListItem(children: Children) -> impl IntoView {
    view! {<div class=data_list::ITEM>{children()}</div>}
}
#[component]
pub fn DataListItemLabel(children: Children) -> impl IntoView {
    view! {<dt class=data_list::ITEM_LABEL>{children()}</dt>}
}
#[component]
pub fn DataListItemValue(children: Children) -> impl IntoView {
    view! {<dd class=data_list::ITEM_VALUE>{children()}</dd>}
}

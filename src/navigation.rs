use crate::{
    classes::{
        self as c, pagination as pg, stepper as step, table_of_contents as toc, timeline as tl,
        toolbar as tb,
    },
    dom,
    theme::*,
};
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;

/// Page numbers in display order. A gap between nonadjacent pages is None.
pub fn pagination_range(
    start: usize,
    end: usize,
    page: usize,
    siblings: usize,
    boundaries: usize,
) -> Vec<Option<usize>> {
    let start = start.max(1);
    if end < start {
        return Vec::new();
    }
    let total = end - start + 1;
    let page = page.clamp(start, end);
    let width = siblings
        .saturating_add(boundaries)
        .saturating_mul(2)
        .saturating_add(3);
    if width >= total {
        return (start..=end).map(Some).collect();
    }
    let left = page.saturating_sub(siblings) > start + boundaries + 1;
    let right = page.saturating_add(siblings) < end - boundaries - 1;
    let mut out = Vec::with_capacity(width);
    let head = if left {
        boundaries
    } else {
        siblings * 2 + boundaries + 2
    };
    let tail = if right {
        boundaries
    } else {
        siblings * 2 + boundaries + 2
    };
    out.extend((start..start + head).map(Some));
    out.push(None);
    if left && right {
        out.extend((page - siblings..=page + siblings).map(Some));
        out.push(None);
    }
    if tail > 0 {
        out.extend((end - tail + 1..=end).map(Some));
    }
    out
}

#[derive(Clone, Copy)]
struct Pages {
    start: usize,
    end: usize,
    siblings: usize,
    boundaries: usize,
    value: RwSignal<usize>,
    disabled: Signal<bool>,
    on_change: Option<Callback<usize>>,
    styles: StoredValue<Styles>,
}
impl Pages {
    fn page(self) -> usize {
        self.value.get().clamp(self.start, self.end)
    }
    fn set(self, next: usize) {
        let next = next.clamp(self.start, self.end);
        if self.disabled.get_untracked() || next == self.value.get_untracked() {
            return;
        }
        self.value.set(next);
        if let Some(f) = self.on_change {
            f.run(next);
        }
    }
    fn class(self, part: &str, base: &str) -> String {
        self.styles.with_value(|s| s.classes(part, base))
    }
}

#[component]
pub fn Pagination(
    total: usize,
    #[prop(default = 1)] start_value: usize,
    #[prop(default = 1)] siblings: usize,
    #[prop(default = 1)] boundaries: usize,
    #[prop(optional)] value: Option<RwSignal<usize>>,
    #[prop(optional)] default_value: Option<usize>,
    #[prop(optional)] on_change: Option<Callback<usize>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] with_edges: bool,
    #[prop(default = true)] with_controls: bool,
    #[prop(default = true)] with_pages: bool,
    #[prop(optional)] hide_with_one_page: bool,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(default="8".into(),into)] gap: String,
    #[prop(optional, into)] layout: String,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let start = start_value.max(1);
    let end = total.max(start);
    let styles = styles.resolve("Pagination");
    let value =
        value.unwrap_or_else(|| RwSignal::new(default_value.unwrap_or(start).clamp(start, end)));
    let pages = Pages {
        start,
        end,
        siblings,
        boundaries,
        value,
        disabled,
        on_change,
        styles: StoredValue::new(styles.clone()),
    };
    let mut vars = String::new();
    set(
        &mut vars,
        "--pagination-control-size",
        &size_var("pagination-control-size", &size),
    );
    set(
        &mut vars,
        "--pagination-control-radius",
        &crate::radius(&radius),
    );
    set(&mut vars, "--pagination-control-fz", &font_size(&size));
    set(&mut vars, "--pagination-active-bg", &crate::color(&color));
    let compact = layout == "compact";
    let responsive = layout == "responsive";
    (!(hide_with_one_page && end == start)).then(|| {
        view! {
            <div class=styles.classes("root",pg::ROOT) style=styles.css("root",&vars)
                data-size=opt(size) data-layout=opt(layout)>
                <Provider value=pages>
                    {children.map(|f|f()).unwrap_or_else(||view!{
                        <crate::Group gap=gap>
                            {with_edges.then(||view!{<PaginationFirst/>})}
                            {with_controls.then(||view!{<PaginationPrevious/>})}
                            {(with_pages&&!compact).then(||if responsive{
                                view!{<div class=pg::ITEMS><PaginationItems/></div>}.into_any()
                            }else{view!{<PaginationItems/>}.into_any()})}
                            {(with_pages&&(compact||responsive)).then(||view!{<PaginationLabel/>})}
                            {with_controls.then(||view!{<PaginationNext/>})}
                            {with_edges.then(||view!{<PaginationLast/>})}
                        </crate::Group>
                    }.into_any())}
                </Provider>
            </div>
        }
    })
}

pub use Pagination as PaginationRoot;
pub use PaginationProps as PaginationRootProps;

fn page_icon(d: &'static str) -> AnyView {
    view!{<svg class="mantine-rotate-rtl" viewBox="0 0 16 16" aria-hidden="true"
        style="width:calc(var(--pagination-control-size) / 1.8);height:calc(var(--pagination-control-size) / 1.8)">
        <path d=d fill="currentColor"/>
    </svg>}.into_any()
}
#[component]
pub fn PaginationControl(
    #[prop(optional)] page: Option<usize>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let state = expect_context::<Pages>();
    let active = move || page == Some(state.page());
    let off = move || disabled.get() || state.disabled.get();
    let class = state.class(
        "control",
        &join(&["mantine-focus-auto", pg::CONTROL, c::unstyled_button::ROOT]),
    );
    view! {<button type="button" class=class class:mantine-active=move||!off()
    data-active=move||flag(active()) data-with-padding=flag(page.is_some())
    aria-label=opt(aria_label) aria-current=move||active().then_some("page")
    disabled=off data-disabled=move||flag(off())
    on:click=move|_|{
        if let Some(p)=page{state.set(p);}
        if let Some(f)=on_click{f.run(());}
    }>{children.map(|f|f()).unwrap_or_else(||page.into_any())}</button>}
}

macro_rules! page_control{
    ($name:ident,$label:literal,$forward:expr,$end:expr,$path:literal)=>{
        #[component]
        pub fn $name()->impl IntoView{
            let state=expect_context::<Pages>();
            let edge=if $forward{state.end}else{state.start};
            let disabled=Signal::derive(move||state.page()==edge);
            let next=move||{
                let page=state.value.get_untracked();
                state.set(if $end{edge}else if $forward{page.saturating_add(1)}else{page.saturating_sub(1)});
            };
            view!{<PaginationControl aria_label=$label disabled on_click=Callback::new(move|_|next())>
                {page_icon($path)}
            </PaginationControl>}
        }
    }
}
page_control!(
    PaginationFirst,
    "First page",
    false,
    true,
    "M10 3l1 1-4 4 4 4-1 1-5-5zM3 3h1.5v10H3z"
);
page_control!(
    PaginationPrevious,
    "Previous page",
    false,
    false,
    "M7.219 8l3.3 3.3-.943.943L5.333 8l4.243-4.243.943.943-3.3 3.3z"
);
page_control!(
    PaginationNext,
    "Next page",
    true,
    false,
    "M8.781 8l-3.3-3.3.943-.943L10.667 8l-4.243 4.243-.943-.943 3.3-3.3z"
);
page_control!(
    PaginationLast,
    "Last page",
    true,
    true,
    "M6 3L5 4l4 4-4 4 1 1 5-5zM11.5 3H13v10h-1.5z"
);

#[component]
pub fn PaginationDots() -> impl IntoView {
    view! {<div class=pg::DOTS aria-hidden="true">{page_icon("M2 8a1.333 1.333 0 1 0 2.666 0 1.333 1.333 0 1 0-2.666 0M6.667 8a1.333 1.333 0 1 0 2.666 0 1.333 1.333 0 1 0-2.666 0M11.334 8a1.333 1.333 0 1 0 2.666 0 1.333 1.333 0 1 0-2.666 0")}</div>}
}

#[component]
pub fn PaginationItems() -> impl IntoView {
    let state = expect_context::<Pages>();
    let pages = Memo::new(move |_| {
        pagination_range(
            state.start,
            state.end,
            state.page(),
            state.siblings,
            state.boundaries,
        )
    });
    view! {<For each=move||pages.get().into_iter().enumerate()
    key=|(index,page)|(*page,if page.is_some(){0}else{*index})
    children=move|(_,page)|match page{
        Some(page)=>view!{<PaginationControl page/>}.into_any(),
        None=>view!{<PaginationDots/>}.into_any(),
    }/>}
}

#[component]
pub fn PaginationLabel() -> impl IntoView {
    let state = expect_context::<Pages>();
    view! {<span class=pg::LABEL>{move||format!("{} / {}",state.page(),state.end)}</span>}
}

#[derive(Clone, Copy)]
struct TimelineState {
    active: Signal<i32>,
    count: StoredValue<i32>,
    reverse: bool,
    align: &'static str,
}

#[component]
pub fn Timeline(
    #[prop(default=(-1).into(),into)] active: Signal<i32>,
    #[prop(optional)] reverse_active: bool,
    #[prop(default = "left")] align: &'static str,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] bullet_size: String,
    #[prop(optional, into)] line_width: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut vars = String::new();
    set(&mut vars, "--tl-bullet-size", &length(&bullet_size));
    set(&mut vars, "--tl-line-width", &length(&line_width));
    set(&mut vars, "--tl-radius", &crate::radius(&radius));
    set(&mut vars, "--tl-color", &crate::color(&color));
    let ctx = TimelineState {
        active,
        reverse: reverse_active,
        count: StoredValue::new(0),
        align,
    };
    view! {<div class=styles.classes("root",tl::ROOT) style=styles.css("root",&vars) data-align=align data-opposite=flag(align=="center")>
        <Provider value=ctx>{children()}</Provider>
    </div>}
}

#[component]
pub fn TimelineItem(
    #[prop(optional, into)] title: String,
    #[prop(optional, into)] bullet: Option<ViewFnOnce>,
    #[prop(optional, into)] opposite: Option<ViewFnOnce>,
    #[prop(optional, into)] active: Signal<bool>,
    #[prop(optional, into)] line_active: Signal<bool>,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] line_variant: String,
    #[prop(optional)] alternate: bool,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let has_bullet = flag(bullet.is_some());
    let ctx = expect_context::<TimelineState>();
    let index = ctx.count.get_value();
    ctx.count.set_value(index + 1);
    let order = move || {
        if ctx.reverse {
            ctx.count.get_value() - index - 1
        } else {
            index
        }
    };
    let checked = move || flag(active.get() || ctx.active.get() >= order());
    let filled =
        move || flag(line_active.get() || ctx.active.get() >= order() + i32::from(!ctx.reverse));
    let mut vars = String::new();
    set(&mut vars, "--tli-color", &crate::color(&color));
    set(&mut vars, "--tli-radius", &crate::radius(&radius));
    set(&mut vars, "--tli-border-style", &line_variant);
    view! {<div class=styles.classes("item",tl::ITEM) style=styles.css("item",&vars) data-active=checked data-line-active=filled
        data-alternate=flag(alternate)>
        <div class=tl::ITEM_BULLET data-align=ctx.align data-active=checked data-with-child=has_bullet>
            {bullet.map(|b|b.run())}
        </div>
        {opposite.map(|v|view!{<div class=tl::ITEM_OPPOSITE>{v.run()}</div>})}
        <div class=tl::ITEM_BODY>
            {opt(title).map(|s|view!{<div class=tl::ITEM_TITLE>{s}</div>})}
            {children.map(|f|view!{<div class="mantine-Timeline-itemContent">{f()}</div>})}
        </div>
    </div>}
}

#[slot]
pub struct StepperStep {
    #[prop(optional, into)]
    pub label: String,
    #[prop(optional, into)]
    pub description: String,
    #[prop(optional, into)]
    pub color: String,
    #[prop(optional, into)]
    pub icon: Option<ViewFn>,
    #[prop(optional, into)]
    pub completed_icon: Option<ViewFn>,
    #[prop(optional, into)]
    pub progress_icon: Option<ViewFn>,
    #[prop(optional)]
    pub loading: bool,
    #[prop(optional)]
    pub allow_step_select: Option<bool>,
    #[prop(optional)]
    pub children: Option<ChildrenFn>,
}

#[slot]
pub struct StepperCompleted {
    pub children: ChildrenFn,
}

#[component]
pub fn Stepper(
    #[prop(into)] active: Signal<usize>,
    stepper_step: Vec<StepperStep>,
    #[prop(optional)] stepper_completed: Option<StepperCompleted>,
    #[prop(optional, into)] completed: Option<ViewFn>,
    #[prop(optional)] on_step_click: Option<Callback<usize>>,
    #[prop(default = true)] allow_next_steps_select: bool,
    #[prop(optional)] vertical: bool,
    #[prop(default = true)] wrap: bool,
    #[prop(default = "left")] icon_position: &'static str,
    #[prop(default = "right")] label_position: &'static str,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] icon_size: String,
    #[prop(optional, into)] content_padding: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let mut vars = String::new();
    set(&mut vars, "--stepper-color", &crate::color(&color));
    set(
        &mut vars,
        "--stepper-icon-size",
        &if icon_size.is_empty() {
            size_var("stepper-icon-size", &size)
        } else {
            length(&icon_size)
        },
    );
    set(
        &mut vars,
        "--stepper-content-padding",
        &spacing(&content_padding),
    );
    set(&mut vars, "--stepper-spacing", &spacing(&size));
    set(&mut vars, "--stepper-radius", &crate::radius(&radius));
    set(&mut vars, "--stepper-fz", &font_size(&size));
    let orientation = if vertical { "vertical" } else { "horizontal" };
    let mut contents = Vec::new();
    let count = stepper_step.len();
    let steps=stepper_step.into_iter().enumerate().map(|(i,item)|{
        contents.push(item.children);
        let done=move||flag(i<active.get());
        let now=move||flag(i==active.get());
        let enabled=move||on_step_click.is_some()&&item.allow_step_select.unwrap_or(allow_next_steps_select||i<active.get());
        let mut style=String::new();
        set(&mut style,"--step-color",&crate::color(&item.color));
        let class=styles.classes("step",&join(&["mantine-focus-auto",if vertical{step::STEP_VERTICAL}else{step::STEP_HORIZONTAL},step::STEP,c::unstyled_button::ROOT]));
        let icon=move||if item.loading{
            view!{<crate::Loader size="50%"/>}.into_any()
        }else if i<active.get(){
            let mark=item.completed_icon.as_ref().map(|f|f.run()).unwrap_or_else(||{
                crate::checks::checkmark(String::new(),false.into())
            });
            view!{<span class=step::STEP_COMPLETED_ICON>{mark}</span>}.into_any()
        }else{
            let icon=if active.get()==i{item.progress_icon.as_ref().or(item.icon.as_ref())}else{item.icon.as_ref()};
            view!{<span class=step::STEP_ICON_CONTENT>{icon.map(|v|v.run()).unwrap_or_else(||(i+1).into_any())}</span>}.into_any()
        };
        let body=(!item.label.is_empty()||!item.description.is_empty()).then(||view!{
            <span class=step::STEP_BODY data-orientation=orientation data-icon-position=icon_position>
                {opt(item.label).map(|v|view!{<span class=step::STEP_LABEL>{v}</span>})}
                {opt(item.description).map(|v|view!{<span class=step::STEP_DESCRIPTION>{v}</span>})}
            </span>
        });
        view!{
            <button type="button" class=class style=style data-icon-position=icon_position data-label-position=label_position
                data-completed=done data-progress=now data-allow-click=move||flag(enabled())
                tabindex=move||if enabled(){0}else{-1} aria-current=move||(i==active.get()).then_some("step")
                on:click=move|_|if enabled()&&let Some(f)=on_step_click{f.run(i);}>
                <span class=step::STEP_WRAPPER>
                    <span class=step::STEP_ICON data-completed=done data-progress=now>{icon}</span>
                    {(vertical&&i+1<count).then(||view!{<span class=step::VERTICAL_SEPARATOR data-active=done></span>})}
                </span>
                {body}
            </button>
            {(!vertical&&i+1<count).then(||view!{<div class=step::SEPARATOR data-active=done data-orientation=orientation></div>})}
        }
    }).collect_view();
    let content = move || {
        let index = active.get();
        if index >= count {
            stepper_completed
                .as_ref()
                .map(|slot| (slot.children)())
                .or_else(|| completed.as_ref().map(|v| v.run()))
        } else {
            contents[index].as_ref().map(|f| f())
        }
    };
    view! {<div class=styles.classes("root",step::ROOT) style=styles.css("root",&vars) data-size=opt(size)>
        <div class=styles.classes("steps",step::STEPS) data-orientation=orientation data-icon-position=icon_position
            data-label-position=label_position data-wrap=flag(wrap)>{steps}</div>
        <div class=styles.classes("content",step::CONTENT)>{content}</div>
    </div>}
}

#[derive(Clone)]
struct ToolbarContext {
    orientation: &'static str,
    colors: VariantColors,
    current: RwSignal<String>,
}
#[component]
pub fn Toolbar(
    #[prop(optional)] vertical: bool,
    #[prop(default = true)] with_border: bool,
    #[prop(default="filled".into(),into)] variant: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut vars = String::new();
    for k in ["toggle-size", "padding", "gap"] {
        set(
            &mut vars,
            &format!("--toolbar-{k}"),
            &size_var(&format!("toolbar-{k}"), &size),
        );
    }
    set(&mut vars, "--toolbar-radius", &crate::radius(&radius));
    let orientation = if vertical { "vertical" } else { "horizontal" };
    let ctx = ToolbarContext {
        orientation,
        colors: use_theme().variant(&color, &variant, None),
        current: RwSignal::new(String::new()),
    };
    view! {<div role="toolbar" aria-orientation=orientation data-orientation=orientation data-variant=variant
        data-with-border=flag(with_border) aria-label=opt(aria_label) data-size=opt(size)
        class=styles.classes("root",tb::ROOT) style=styles.css("root",&vars)
        on:keydown=move|e|dom::navigate(&e,"[role=toolbar]","[data-toolbar-toggle]",vertical,true,false)>
        <Provider value=ctx>{children()}</Provider>
    </div>}
}
#[component]
pub fn ToolbarGroup(children: Children) -> impl IntoView {
    let ctx = expect_context::<ToolbarContext>();
    view! {<div role="group" class=tb::GROUP data-orientation=ctx.orientation>{children()}</div>}
}
#[component]
pub fn ToolbarDivider() -> impl IntoView {
    let ctx = expect_context::<ToolbarContext>();
    view! {<div role="separator" class=tb::DIVIDER data-orientation=ctx.orientation aria-orientation=if ctx.orientation=="vertical"{"horizontal"}else{"vertical"}></div>}
}
#[component]
pub fn ToolbarToggle(
    #[prop(optional)] active: Option<RwSignal<bool>>,
    #[prop(optional)] default_active: bool,
    #[prop(optional)] on_active_change: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional)] auto_width: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<ToolbarContext>();
    let active = active.unwrap_or_else(|| RwSignal::new(default_active));
    let key = StoredValue::new(id("toggle"));
    let current = ctx.current;
    if current.with_untracked(String::is_empty) && !disabled.get_untracked() {
        current.set(key.get_value());
    }
    let vars = ctx.colors.css("toolbar-toggle-active");
    view! {<button type="button" class=join(&["mantine-focus-auto",tb::TOGGLE]) data-toolbar-toggle="true" style=vars
    data-auto-width=flag(auto_width) data-disabled=move||flag(disabled.get()) disabled=move||disabled.get()
    aria-pressed=move||active.get().to_string() data-active=move||flag(active.get()) aria-label=opt(aria_label)
    tabindex=move||if current.get()==key.get_value(){0}else{-1}
    on:focus=move|_|current.set(key.get_value())
    on:click=move|_|{
        active.update(|v| *v = !*v);
        if let Some(f)=on_active_change{f.run(active.get_untracked());}
    }>{children()}</button>}
}

#[derive(Clone, Copy)]
struct ToggleSet {
    value: RwSignal<Vec<String>>,
    disabled: Signal<bool>,
    multiple: bool,
    change: Option<Callback<Vec<String>>>,
}

#[component]
pub fn ToolbarToggleGroup(
    #[prop(optional)] value: Option<RwSignal<Vec<String>>>,
    #[prop(optional)] mut default_value: Vec<String>,
    #[prop(optional)] multiple: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    children: Children,
) -> impl IntoView {
    if !multiple {
        default_value.truncate(1);
    }
    let ctx = ToggleSet {
        value: value.unwrap_or_else(|| RwSignal::new(default_value)),
        disabled,
        multiple,
        change: on_change,
    };
    view! {<Provider value=ctx><ToolbarGroup>{children()}</ToolbarGroup></Provider>}
}

#[component]
pub fn ToolbarToggleItem(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional)] auto_width: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<ToggleSet>();
    let toolbar = expect_context::<ToolbarContext>();
    let value = StoredValue::new(value);
    let active = move || ctx.value.with(|v| v.contains(&value.get_value()));
    let disabled = move || disabled.get() || ctx.disabled.get();
    let current = toolbar.current;
    let key = StoredValue::new(id("toolbar-item"));
    if current.with_untracked(String::is_empty) && !untrack(disabled) {
        current.set(key.get_value());
    }
    view! {<button type="button" class=join(&["mantine-focus-auto",tb::TOGGLE]) data-toolbar-toggle="true"
    style=toolbar.colors.css("toolbar-toggle-active") data-auto-width=flag(auto_width) disabled=disabled data-disabled=move||flag(disabled())
    aria-label=opt(aria_label) aria-pressed=move||active().to_string() data-active=move||flag(active())
    tabindex=move||if current.get()==key.get_value()&&!disabled(){0}else{-1} on:focus=move|_|current.set(key.get_value())
    on:click=move|_|{
        if disabled(){return;}
        ctx.value.update(|items|{
            let v=value.get_value();
            if let Some(i)=items.iter().position(|item|*item==v){items.remove(i);}
            else{if !ctx.multiple{items.clear();}items.push(v);}
        });
        if let Some(cb)=ctx.change{cb.run(ctx.value.get_untracked());}
    }>{children()}</button>}
}

#[derive(Clone, Copy)]
struct ActionBarContext(Option<Callback<()>>);

#[component]
pub fn ActionBarCloseButton(
    #[prop(default="Close".into(),into)] aria_label: String,
    #[prop(optional, into)] size: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let ctx = expect_context::<ActionBarContext>();
    view! {<crate::CloseButton size styles attr:aria-label=aria_label on:click=move|_|if let Some(f)=ctx.0{f.run(())}/>}
}

#[component]
pub fn ActionBar(
    #[prop(into)] opened: Signal<bool>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(default="Actions".into(),into)] aria_label: String,
    #[prop(default="30".into(),into)] bottom: String,
    #[prop(default = 200)] duration: u32,
    #[prop(default = 200)] z_index: i32,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let vars = format!(
        "position:fixed;inset-inline:0;bottom:{};z-index:{z_index};transition:opacity {duration}ms ease,transform {duration}ms ease,visibility {duration}ms",
        length(&bottom)
    );
    if let Some(close) = on_close {
        let listener = gloo_events::EventListener::new(&document(), "keydown", move |e| {
            let e = e.unchecked_ref::<web_sys::KeyboardEvent>();
            if opened.get_untracked() && e.key() == "Escape" && !e.default_prevented() {
                close.run(());
            }
        });
        StoredValue::new_local(listener);
    }
    view! {<div role="group" aria-label=aria_label data-reduce-motion="true"
    class=styles.classes("root",&join(&[c::action_bar::ROOT,c::paper::ROOT])) style=styles.css("root",&vars)
    data-with-border="true" inert=move||!opened.get() style:visibility=move||if opened.get(){"visible"}else{"hidden"}
    style:transform=move||if opened.get(){"translateY(0)"}else{"translateY(100%)"}
    style:opacity=move||if opened.get(){"1"}else{"0"}><Provider value=ActionBarContext(on_close)>{children()}</Provider></div>}
}
#[component]
pub fn ActionBarDivider() -> impl IntoView {
    view! {<div class=c::action_bar::DIVIDER role="separator" aria-orientation="vertical"></div>}
}

#[derive(Clone, Debug, PartialEq)]
pub struct Heading {
    pub id: String,
    pub text: String,
    pub level: usize,
}

#[component]
pub fn TableOfContents(
    #[prop(default="h1, h2, h3, h4, h5, h6".into(),into)] selector: String,
    #[prop(optional, into)] data: Option<Signal<Vec<Heading>>>,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] color: String,
    #[prop(default="light".into(),into)] variant: String,
    #[prop(default = 14.)] depth_offset: f64,
    #[prop(default = 0.)] scroll_offset: f64,
    #[prop(optional)] on_change: Option<Callback<Heading>>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let headings = RwSignal::new(Vec::new());
    let current = RwSignal::new(0);
    Effect::new(move |_| {
        let entries = if let Some(data) = data {
            data.get()
        } else {
            let Ok(items) = document().query_selector_all(&selector) else {
                return;
            };
            (0..items.length())
                .filter_map(|i| {
                    let node = items.item(i)?.dyn_into::<web_sys::Element>().ok()?;
                    if node.id().is_empty() {
                        node.set_id(&id("heading"));
                    }
                    let level = node
                        .tag_name()
                        .strip_prefix('H')
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(1);
                    Some(Heading {
                        id: node.id(),
                        text: node.text_content().unwrap_or_default(),
                        level,
                    })
                })
                .collect::<Vec<_>>()
        };
        let nodes = entries
            .iter()
            .map(|h| document().get_element_by_id(&h.id))
            .collect::<Vec<_>>();
        headings.set(entries);
        let scroll = move || {
            let index = nodes
                .iter()
                .rposition(|n| {
                    n.as_ref()
                        .is_some_and(|el| el.get_bounding_client_rect().top() <= scroll_offset + 1.)
                })
                .unwrap_or(0);
            if index != current.get_untracked() {
                current.set(index);
                if let Some(f) = on_change
                    && let Some(h) = headings.with_untracked(|v| v.get(index).cloned())
                {
                    f.run(h);
                }
            }
        };
        scroll();
        StoredValue::new_local(gloo_events::EventListener::new(
            &window(),
            "scroll",
            move |_| scroll(),
        ));
    });
    let mut vars = if variant != "none" {
        use_theme().variant(&color, &variant, None).css("toc")
    } else {
        String::new()
    };
    set(&mut vars, "--toc-size", &font_size(&size));
    set(&mut vars, "--toc-radius", &crate::radius(&radius));
    set(&mut vars, "--toc-depth-offset", &rem(depth_offset));
    let class = styles.classes(
        "control",
        &join(&["mantine-focus-auto", toc::CONTROL, c::unstyled_button::ROOT]),
    );
    let controls = move || {
        let data = headings.get();
        let min = data.iter().map(|h| h.level).min().unwrap_or(1);
        data.into_iter().enumerate().map(|(i,h)|view!{
            <button type="button" class=class.clone() style=format!("--depth-offset:{}",h.level-min)
                data-active=move||flag(current.get()==i) aria-current=move||(current.get()==i).then_some("location")
                on:click=move|_|if let Some(el)=document().get_element_by_id(&h.id){
                    window().scroll_by_with_x_and_y(0.,el.get_bounding_client_rect().top()-scroll_offset);
                }>{h.text}</button>
        }).collect_view()
    };
    view! {<nav class=styles.classes("root",toc::ROOT) style=styles.css("root",&vars) data-variant=variant data-size=opt(size)>{controls}</nav>}
}

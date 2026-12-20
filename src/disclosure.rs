use crate::{
    classes::{self as c, accordion as acc, nav_link as nl, spoiler, tabs as tab},
    dom,
    theme::*,
};
use leptos::{context::Provider, prelude::*};

#[component]
pub fn Collapse(
    #[prop(into)] expanded: Signal<bool>,
    #[prop(default = 200)] duration: u32,
    #[prop(default="ease".into(),into)] timing: String,
    #[prop(default = true)] animate_opacity: bool,
    #[prop(optional)] on_transition_end: Option<Callback<bool>>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Div>::new();
    let mut css = format!("box-sizing:border-box;transition:height {duration}ms {timing}");
    if animate_opacity {
        css.push_str(&format!(",opacity {duration}ms {timing}"));
    }
    if !expanded.get_untracked() {
        css.push_str(";display:none;height:0;overflow:hidden");
    }
    let reduced = use_theme().respect_reduced_motion;
    Effect::new(move |previous: Option<bool>| {
        let open = expanded.get();
        if previous.is_none_or(|prev| prev == open) {
            return open;
        }
        let Some(element) = node.get() else {
            return open;
        };
        let style = web_sys::HtmlElement::style(&element);
        let _ = style.remove_property("display");
        let height = element.get_bounding_client_rect().height();
        let _ = style.set_property("overflow", "hidden");
        let _ = style.set_property("height", &format!("{height}px"));
        let target = if open { element.scroll_height() } else { 0 };
        let _ = element.offset_height();
        let _ = style.set_property("height", &format!("{target}px"));
        let finish = move || {
            if open {
                let _ = style.remove_property("height");
                let _ = style.remove_property("overflow");
            } else {
                let _ = style.set_property("display", "none");
            }
            if let Some(f) = on_transition_end {
                f.run(open);
            }
        };
        if duration == 0
            || reduced
                && window()
                    .match_media("(prefers-reduced-motion: reduce)")
                    .unwrap()
                    .is_some_and(|m| m.matches())
        {
            finish();
        } else if let Ok(timer) =
            set_timeout_with_handle(finish, std::time::Duration::from_millis(duration.into()))
        {
            on_cleanup(move || timer.clear());
        }
        open
    });
    view! {<div node_ref=node class=styles.classes("root","") style=styles.css("root",&css)
        data-reduce-motion="true" aria-hidden=move||(!expanded.get()).to_string() inert=move||!expanded.get()
        style:opacity=move||if expanded.get()||!animate_opacity{"1"}else{"0"}>
        {children()}
    </div>}
}

#[component]
pub fn Spoiler(
    #[prop(default = 100.)] max_height: f64,
    #[prop(default="Show more".into(),into)] show_label: String,
    #[prop(default="Hide".into(),into)] hide_label: String,
    #[prop(optional)] expanded: Option<RwSignal<bool>>,
    #[prop(optional)] default_expanded: bool,
    #[prop(optional)] on_expanded_change: Option<Callback<bool>>,
    #[prop(default = 200)] transition_duration: u32,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let id = id("spoiler");
    let region = format!("{id}-region");
    let expanded = expanded.unwrap_or_else(|| RwSignal::new(default_expanded));
    let content = NodeRef::<leptos::html::Div>::new();
    let height = RwSignal::new(0.);
    Effect::new(move |_| {
        let Some(el) = content.get() else { return };
        let el2 = el.clone();
        let refresh = move || height.set(el2.get_bounding_client_rect().height());
        refresh();
        dom::observe(&[&el], refresh);
    });
    let exceeds = move || height.get() > max_height;
    let button_class = styles.classes(
        "control",
        &join(&[
            "mantine-focus-auto",
            spoiler::CONTROL,
            c::unstyled_button::ROOT,
        ]),
    );
    let button = move || {
        exceeds().then(||view!{
        <button type="button" class=button_class.clone() aria-controls=region.clone()
            aria-expanded=move||expanded.get().to_string()
            on:click=move|_|{
                expanded.update(|v| *v = !*v);
                if let Some(f)=on_expanded_change{f.run(expanded.get_untracked());}
            }>{let a=show_label.clone();let b=hide_label.clone(); move||if expanded.get(){b.clone()}else{a.clone()}}</button>
    })
    };
    view! {<div class=styles.classes("root",spoiler::ROOT) style=styles.css("root",&format!("--spoiler-transition-duration:{transition_duration}ms"))
        id=id.clone() data-has-spoiler=move||flag(exceeds())>
        <div id=format!("{id}-region") class=styles.classes("content",spoiler::CONTENT) data-reduce-motion="true" role="region"
            style:max-height=move||if expanded.get()&&exceeds(){format!("{}px",height.get())}else{rem(max_height)}>
            <div node_ref=content>{children()}</div>
        </div>
        {button}
    </div>}
}

#[derive(Clone)]
struct TabsState {
    id: String,
    value: RwSignal<String>,
    change: Option<Callback<String>>,
    variant: String,
    orientation: &'static str,
    placement: Option<String>,
    inverted: bool,
    wrap: bool,
    keyboard: bool,
    deactivate: bool,
    keep_mounted: bool,
    first: StoredValue<Option<String>>,
    styles: Styles,
}

#[component]
pub fn Tabs(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] color: String,
    #[prop(default="var(--mantine-radius-default)".into(),into)] radius: String,
    #[prop(optional)] vertical: bool,
    #[prop(default="left".into(),into)] placement: String,
    #[prop(optional)] inverted: bool,
    #[prop(default = true)] wrap: bool,
    #[prop(default = true)] activate_tab_with_keyboard: bool,
    #[prop(optional)] allow_tab_deactivation: bool,
    #[prop(default = true)] keep_mounted: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let id = id("tabs");
    let orientation = if vertical { "vertical" } else { "horizontal" };
    let placement = vertical.then_some(placement);
    let theme = use_theme();
    let styles = styles.resolve("Tabs");
    let colors = theme.variant(&color, "filled", None);
    let mut vars = format!(
        "--tabs-radius:{};--tabs-color:{};",
        crate::radius(&radius),
        colors.background
    );
    if theme.auto_contrast {
        set(&mut vars, "--tabs-text-color", &colors.color);
    }
    let ctx = TabsState {
        id: id.clone(),
        value,
        change: on_change,
        variant: variant.clone(),
        orientation,
        placement: placement.clone(),
        inverted,
        wrap,
        keyboard: activate_tab_with_keyboard,
        deactivate: allow_tab_deactivation,
        keep_mounted,
        first: StoredValue::new(None),
        styles: styles.clone(),
    };
    view! {<div id=id class=styles.classes("root",tab::ROOT) style=styles.css("root",&vars)
        data-orientation=orientation data-variant=variant data-placement=placement data-inverted=flag(inverted)>
        <Provider value=ctx>{children()}</Provider>
    </div>}
}

#[component]
pub fn TabsList(
    #[prop(optional)] grow: bool,
    #[prop(optional, into)] justify: String,
    #[prop(optional, into)] aria_label: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TabsState>();
    let kind = match ctx.variant.as_str() {
        "outline" => tab::LIST_OUTLINE,
        "default" => tab::LIST_DEFAULT,
        _ => "",
    };
    let mut css = String::new();
    set(&mut css, "--tabs-justify", &justify);
    view! {<div class=ctx.styles.classes("list",&join(&[kind,tab::LIST])) style=ctx.styles.css("list",&css)
        role="tablist" data-orientation=ctx.orientation aria-orientation=ctx.orientation data-variant=ctx.variant
        data-grow=flag(grow) data-placement=ctx.placement data-inverted=flag(ctx.inverted) aria-label=opt(aria_label)
        on:keydown=move|ev|dom::navigate(&ev,"[role=tablist]","[role=tab]",ctx.orientation=="vertical",ctx.wrap,ctx.keyboard)>
        {children()}
    </div>}
}

#[component]
pub fn TabsTab(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TabsState>();
    let kind = match ctx.variant.as_str() {
        "outline" => tab::TAB_OUTLINE,
        "pills" => tab::TAB_PILLS,
        _ => tab::TAB_DEFAULT,
    };
    let class = ctx.styles.classes(
        "tab",
        &join(&[
            "mantine-focus-auto",
            kind,
            tab::TAB,
            c::unstyled_button::ROOT,
        ]),
    );
    let mut vars = String::new();
    set(&mut vars, "--tabs-color", &crate::color(&color));
    let id = format!("{}-tab-{value}", ctx.id);
    let panel = format!("{}-panel-{value}", ctx.id);
    let key = StoredValue::new(value);
    let selected = ctx.value;
    if !disabled.get_untracked() {
        ctx.first.update_value(|first| {
            first.get_or_insert_with(|| key.get_value());
        });
    }
    let active = move || selected.with(|v| key.with_value(|k| k == v));
    let reachable = move || {
        active()
            || selected.with(String::is_empty)
                && ctx
                    .first
                    .with_value(|t| t.as_ref() == Some(&key.get_value()))
    };
    let section = |pos: &'static str, item: ViewFnOnce| {
        view! {<span class=ctx.styles.classes("tabSection",tab::TAB_SECTION)
        data-position=pos>{item.run()}</span>}
    };
    view! {<button type="button" id=id role="tab" class=class style=ctx.styles.css("tab",&vars)
        data-variant=ctx.variant data-orientation=ctx.orientation data-placement=ctx.placement data-inverted=flag(ctx.inverted)
        disabled=move||disabled.get() data-disabled=move||flag(disabled.get()) aria-controls=panel
        aria-selected=move||active().to_string() data-active=move||flag(active())
        tabindex=move||if reachable(){0}else{-1}
        on:click=move|_|{
            let next=if ctx.deactivate&&selected.get_untracked()==key.get_value(){String::new()}else{key.get_value()};
            if next!=selected.get_untracked(){
                selected.set(next.clone());
                if let Some(f)=ctx.change{f.run(next);}
            }
        }>
        {left_section.map(|v|section("left",v))}
        <span class=ctx.styles.classes("tabLabel",tab::TAB_LABEL)>{children()}</span>
        {right_section.map(|v|section("right",v))}
    </button>}
}

#[component]
pub fn TabsPanel(#[prop(into)] value: String, children: ChildrenFn) -> impl IntoView {
    let ctx = expect_context::<TabsState>();
    let id = format!("{}-panel-{value}", ctx.id);
    let label = format!("{}-tab-{value}", ctx.id);
    let selected = ctx.value;
    let key = StoredValue::new(value);
    let active = move || selected.with(|v| key.with_value(|k| k == v));
    let content = if ctx.keep_mounted {
        children()
    } else {
        (move || active().then(|| children())).into_any()
    };
    view! {<div role="tabpanel" id=id class=ctx.styles.classes("panel",tab::PANEL) style=ctx.styles.css("panel","")
    data-orientation=ctx.orientation aria-labelledby=label style:display=move||(!active()).then_some("none")>{content}</div>}
}

#[derive(Clone, Copy)]
struct AccordionState {
    values: RwSignal<Vec<String>>,
    change: Option<Callback<Vec<String>>>,
    multiple: bool,
    no_collapse: bool,
    variant: &'static str,
    position: &'static str,
    rotate: bool,
    duration: u32,
    order: Option<u8>,
    styles: StoredValue<Styles>,
    id: StoredValue<String>,
}

#[component]
pub fn Accordion(
    #[prop(optional)] value: Option<RwSignal<Vec<String>>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] multiple: bool,
    #[prop(optional)] disable_collapse: bool,
    #[prop(default = true)] wrap: bool,
    #[prop(default = "default")] variant: &'static str,
    #[prop(default = "right")] chevron_position: &'static str,
    #[prop(default="auto".into(),into)] chevron_size: String,
    #[prop(optional)] disable_chevron_rotation: bool,
    #[prop(optional)] order: Option<u8>,
    #[prop(default = 200)] transition_duration: u32,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut vars = format!(
        "--accordion-transition-duration:{transition_duration}ms;--accordion-chevron-size:{};",
        length(&chevron_size)
    );
    set(&mut vars, "--accordion-radius", &crate::radius(&radius));
    let styles = styles.resolve("Accordion");
    let id = id("accordion");
    let ctx = AccordionState {
        values: value.unwrap_or_else(|| RwSignal::new(default_value)),
        change: on_change,
        multiple,
        no_collapse: disable_collapse,
        variant,
        position: chevron_position,
        rotate: !disable_chevron_rotation,
        duration: transition_duration,
        order,
        styles: StoredValue::new(styles.clone()),
        id: StoredValue::new(id.clone()),
    };
    view! {<div id=id class=styles.classes("root",acc::ROOT) style=styles.css("root",&vars)
        data-variant=variant data-accordion="true"
        on:keydown=move|ev|dom::navigate(&ev,"[data-accordion]","[data-accordion-control]",true,wrap,false)>
        <Provider value=ctx>{children()}</Provider>
    </div>}
}

#[derive(Clone, Copy)]
struct AccordionKey(StoredValue<String>);
impl AccordionKey {
    fn active(self, ctx: AccordionState) -> bool {
        ctx.values
            .with(|keys| self.0.with_value(|k| keys.contains(k)))
    }
    fn toggle(self, ctx: AccordionState) {
        let key = self.0.get_value();
        let mut values = ctx.values.get_untracked();
        if values.contains(&key) {
            if ctx.no_collapse {
                return;
            }
            values.retain(|k| *k != key);
        } else {
            if !ctx.multiple {
                values.clear();
            }
            values.push(key);
        }
        ctx.values.set(values.clone());
        if let Some(f) = ctx.change {
            f.run(values);
        }
    }
    fn part(self, ctx: AccordionState, kind: &str) -> String {
        format!("{}-{kind}-{}", ctx.id.get_value(), self.0.get_value())
    }
}

#[component]
pub fn AccordionItem(#[prop(into)] value: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<AccordionState>();
    let key = AccordionKey(StoredValue::new(value));
    let extra = match ctx.variant {
        "contained" => acc::ITEM_CONTAINED,
        "separated" => acc::ITEM_SEPARATED,
        "filled" => acc::ITEM_FILLED,
        _ => acc::ITEM_DEFAULT,
    };
    let styles = ctx.styles.get_value();
    view! {<div class=styles.classes("item",&join(&[extra,acc::ITEM])) style=styles.css("item","") data-active=move||flag(key.active(ctx))>
        <Provider value=key>{children()}</Provider>
    </div>}
}

#[component]
pub fn AccordionChevron(#[prop(default = 16.)] size: f64) -> impl IntoView {
    let len = rem(size);
    let path = "M3.13523 6.15803C3.3241 5.95657 3.64052 5.94637 3.84197 6.13523L7.5 9.56464L11.158 6.13523C11.3595 5.94637 11.6759 5.95657 11.8648 6.15803C12.0536 6.35949 12.0434 6.67591 11.842 6.86477L7.84197 10.6148C7.64964 10.7951 7.35036 10.7951 7.15803 10.6148L3.15803 6.86477C2.95657 6.67591 2.94637 6.35949 3.13523 6.15803Z";
    view! {<svg viewBox="0 0 15 15" fill="none" style=format!("width:{len};height:{len};display:block") aria-hidden="true">
        <path d=path fill="currentColor" fill-rule="evenodd" clip-rule="evenodd"/>
    </svg>}
}

#[component]
pub fn AccordionControl(
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] icon: Option<ViewFnOnce>,
    #[prop(optional, into)] chevron: Option<ViewFnOnce>,
    #[prop(default = true)] with_chevron: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<AccordionState>();
    let key = expect_context::<AccordionKey>();
    let variant = match ctx.variant {
        "contained" => acc::CONTROL_CONTAINED,
        "default" => acc::CONTROL_DEFAULT,
        _ => "",
    };
    let styles = ctx.styles.get_value();
    let class = styles.classes(
        "control",
        &join(&[
            "mantine-focus-auto",
            variant,
            acc::CONTROL,
            c::unstyled_button::ROOT,
        ]),
    );
    let button = view! {<button type="button" class=class style=styles.css("control","") data-accordion-control="true"
        data-active=move||flag(key.active(ctx)) data-chevron-position=ctx.position data-disabled=move||flag(disabled.get())
        disabled=move||disabled.get() aria-expanded=move||key.active(ctx).to_string()
        id=key.part(ctx,"control") aria-controls=key.part(ctx,"panel")
        on:click=move|_|key.toggle(ctx)>
        {with_chevron.then(||view!{<span class=styles.classes("chevron",acc::CHEVRON) data-position=ctx.position
            data-rotate=move||flag(ctx.rotate&&key.active(ctx))>
            {chevron.map(|v|v.run()).unwrap_or_else(||view!{<AccordionChevron/>}.into_any())}
        </span>})}
        <span class=styles.classes("label",acc::LABEL)>{children()}</span>
        {icon.map(|v|view!{<span class=styles.classes("icon",acc::ICON) data-position=ctx.position>{v.run()}</span>})}
    </button>};
    macro_rules! heading {
        ($tag:ident) => {
            view! {<$tag class=acc::ITEM_TITLE>{button}</$tag>}.into_any()
        };
    }
    match ctx.order {
        Some(1) => heading!(h1),
        Some(2) => heading!(h2),
        Some(3) => heading!(h3),
        Some(4) => heading!(h4),
        Some(5) => heading!(h5),
        Some(6) => heading!(h6),
        _ => button.into_any(),
    }
}

#[component]
pub fn AccordionPanel(children: Children) -> impl IntoView {
    let ctx = expect_context::<AccordionState>();
    let key = expect_context::<AccordionKey>();
    let styles = ctx.styles.get_value();
    let panel_styles = Styles::default()
        .class("root", styles.classes("panel", acc::PANEL))
        .style("root", styles.css("panel", ""));
    view! {<Collapse expanded=Signal::derive(move||key.active(ctx)) duration=ctx.duration styles=panel_styles
        attr:role="region" attr:id=key.part(ctx,"panel") attr:aria-labelledby=key.part(ctx,"control")>
        <div class=styles.classes("content",acc::CONTENT) style=styles.css("content","")>{children()}</div>
    </Collapse>}
}

#[component]
pub fn NavLink(
    #[prop(into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] href: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] active: Signal<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] opened: Option<RwSignal<bool>>,
    #[prop(optional)] default_opened: bool,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional)] no_wrap: bool,
    #[prop(optional)] disable_right_section_rotation: bool,
    #[prop(optional, into)] children_offset: String,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let opened = opened.unwrap_or_else(|| RwSignal::new(default_opened));
    let nested = children.is_some();
    let id = id("nav");
    let style = if color.is_empty() && variant.is_empty() {
        String::new()
    } else {
        use_theme()
            .variant(
                &color,
                if variant.is_empty() {
                    "light"
                } else {
                    &variant
                },
                None,
            )
            .css("nl")
    };
    let right = right_section.map(|v| v.run()).or_else(|| {
        nested.then(|| view! {<span class=nl::CHEVRON><AccordionChevron/></span>}.into_any())
    });
    let mut vars = String::new();
    set(&mut vars, "--nl-offset", &spacing(&children_offset));
    let toggle = move || {
        opened.update(|v| *v = !*v);
        if let Some(f) = on_change {
            f.run(opened.get_untracked());
        }
    };
    let button = href.is_empty();
    view! {
        <a href=opt(href) class=styles.classes("root",&join(&["mantine-focus-auto",nl::ROOT,c::unstyled_button::ROOT]))
            style=styles.css("root",&style) role=button.then_some("button") tabindex=button.then_some(0)
            data-active=move||flag(active.get()) data-variant=opt(variant) aria-disabled=move||flag(disabled.get())
            data-disabled=move||flag(disabled.get()) aria-controls=nested.then(||id.clone())
            aria-expanded=move||nested.then(||opened.get().to_string())
            on:click=move|ev|{
                if disabled.get_untracked()||nested{ev.prevent_default();}
                if !disabled.get_untracked()&&nested{toggle();}
            }
            on:keydown=move|ev|if button&&matches!(ev.key().as_str(),"Enter"|" "){
                ev.prevent_default();
                if !disabled.get_untracked(){event_target::<web_sys::HtmlElement>(&ev).click();}
            }>
            {left_section.map(|v|view!{<span class=nl::SECTION data-position="left">{v.run()}</span>})}
            <div class=nl::BODY data-no-wrap=flag(no_wrap)>
                <span class=nl::LABEL>{label}</span>
                {opt(description).map(|s|view!{<span class=nl::DESCRIPTION data-active=move||flag(active.get())>{s}</span>})}
            </div>
            {right.map(|v|view!{<span class=nl::SECTION data-position="right"
                data-rotate=move||flag(!disable_right_section_rotation&&opened.get())>{v}</span>})}
        </a>
        {children.map(|f|view!{<Collapse expanded=opened attr:id=id><div class=nl::CHILDREN style=vars>{f()}</div></Collapse>})}
    }
}

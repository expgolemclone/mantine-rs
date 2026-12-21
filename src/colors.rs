use crate::{
    ActionIcon,
    classes::{
        self as c, color_input as ci, color_picker as cp, color_swatch as cs, color_wheel as cw,
    },
    dom::Drag,
    floating::{FLOAT_CSS, Floating},
    input::Field,
    theme::*,
};
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsva {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: f64,
}
impl Default for Hsva {
    fn default() -> Self {
        Self {
            h: 0.,
            s: 0.,
            v: 0.,
            a: 1.,
        }
    }
}
fn round3(x: f64) -> f64 {
    (x * 1000.).round() / 1000.
}
impl Hsva {
    pub fn from_rgb([r, g, b]: [f64; 3], a: f64) -> Self {
        let max = r.max(g).max(b);
        let diff = max - r.min(g).min(b);
        let sector = if diff == 0. {
            0.
        } else if r == max {
            (g - b) / diff
        } else if g == max {
            2. + (b - r) / diff
        } else {
            4. + (r - g) / diff
        };
        Self {
            h: round3(60. * sector.rem_euclid(6.)),
            s: if max == 0. {
                0.
            } else {
                round3(diff * 100. / max)
            },
            v: round3(max * 100. / 255.),
            a,
        }
    }
    pub fn rgb(self) -> [u8; 3] {
        let h = self.h.rem_euclid(360.) / 60.;
        let s = self.s.clamp(0., 100.) / 100.;
        let v = self.v.clamp(0., 100.) / 100.;
        let channel = |n: f64| {
            let k = (n + h).rem_euclid(6.);
            ((v - v * s * k.min(4. - k).clamp(0., 1.)) * 255.).round() as u8
        };
        [channel(5.), channel(3.), channel(1.)]
    }
    pub fn format(self, format: &str) -> String {
        let [r, g, b] = self.rgb();
        let alpha = self.a.clamp(0., 1.);
        let a = (alpha * 100.).round() / 100.;
        match format {
            "hexa" => format!("#{r:02x}{g:02x}{b:02x}{:02x}", (alpha * 255.).round() as u8),
            "rgb" => format!("rgb({r}, {g}, {b})"),
            "rgba" => format!("rgba({r}, {g}, {b}, {a})"),
            "hsl" | "hsla" => {
                let h = self.h.round();
                let width = (200. - self.s) * self.v / 100.;
                let den = width.min(200. - width);
                let s = if den > 0. {
                    (self.s * self.v / den).round()
                } else {
                    0.
                };
                let l = (width / 2.).round();
                if format == "hsl" {
                    format!("hsl({h}, {s}%, {l}%)")
                } else {
                    format!("hsla({h}, {s}%, {l}%, {a})")
                }
            }
            _ => format!("#{r:02x}{g:02x}{b:02x}"),
        }
    }
}
pub fn parse_color(text: &str) -> Option<Hsva> {
    let text = text.trim().to_ascii_lowercase();
    if text == "transparent" {
        return Some(Hsva {
            a: 0.,
            ..Default::default()
        });
    }
    if !text.contains('(') {
        let hex = text.strip_prefix('#').unwrap_or(&text);
        let channels = parse_hex(&format!("#{hex}"))?;
        let alpha = match hex.len() {
            4 => u8::from_str_radix(&hex[3..], 16).ok()? * 17,
            8 => u8::from_str_radix(&hex[6..], 16).ok()?,
            _ => 255,
        };
        return Some(Hsva::from_rgb(
            channels.map(f64::from),
            round3(f64::from(alpha) / 255.),
        ));
    }
    let (name, args) = text.strip_suffix(')')?.split_once('(')?;
    let args = args
        .split([',', ' ', '\t', '/'])
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    if !matches!(args.len(), 3 | 4) {
        return None;
    }
    let num = |s: &str| s.parse::<f64>().ok().filter(|n| n.is_finite());
    let unit = |s: &str, max: f64| {
        if let Some(p) = s.strip_suffix('%') {
            num(p).map(|n| max * n / 100.)
        } else {
            num(s)
        }
        .filter(|n| (0.0..=max).contains(n))
    };
    let a = if args.len() == 4 {
        unit(args[3], 1.)?
    } else {
        1.
    };
    match name {
        "rgb" | "rgba" => Some(Hsva::from_rgb(
            [
                unit(args[0], 255.)?,
                unit(args[1], 255.)?,
                unit(args[2], 255.)?,
            ],
            a,
        )),
        "hsl" | "hsla" => {
            let (degrees, scale) = [
                ("deg", 1.),
                ("turn", 360.),
                ("grad", 0.9),
                ("rad", 180. / std::f64::consts::PI),
            ]
            .into_iter()
            .find_map(|(unit, k)| args[0].strip_suffix(unit).map(|v| (v, k)))
            .unwrap_or((args[0], 1.));
            let h = (num(degrees)? * scale).rem_euclid(360.);
            let lightness = unit(args[2], 100.)?;
            let delta = unit(args[1], 100.)? * lightness.min(100. - lightness) / 100.;
            let v = lightness + delta;
            Some(Hsva {
                h,
                s: if v == 0. { 0. } else { 200. * delta / v },
                v,
                a,
            })
        }
        _ => None,
    }
}

#[component]
pub fn ColorSwatch(
    #[prop(into)] color: Signal<String>,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(default = true)] with_shadow: bool,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] on_click: Option<Callback<web_sys::MouseEvent>>,
    #[prop(optional, into)] aria_label: String,
    #[prop(default = true)] focusable: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("ColorSwatch");
    let mut vars = String::new();
    set(&mut vars, "--cs-size", &length(&size));
    set(&mut vars, "--cs-radius", &crate::radius(&radius));
    let content = view! {
        <span class=styles.classes("alphaOverlay",cs::ALPHA_OVERLAY)></span>
        {with_shadow.then(||view!{<span class=styles.classes("shadowOverlay",cs::SHADOW_OVERLAY)></span>})}
        <span class=styles.classes("colorOverlay",cs::COLOR_OVERLAY) style:background-color=move||color.get()></span>
        <span class=styles.classes("childrenOverlay",cs::CHILDREN_OVERLAY)>{children.map(|f|f())}</span>
    };
    let class = styles.classes("root", &join(&["mantine-focus-auto", cs::ROOT]));
    let style = styles.css("root", &vars);
    match on_click{
        Some(action)=>view!{<button type="button" class=class style=style aria-label=opt(aria_label) tabindex=if focusable{0}else{-1} on:click=move|e|action.run(e)>{content}</button>}.into_any(),
        None=>view!{<div class=class style=style>{content}</div>}.into_any()
    }
}

#[derive(Clone, Copy)]
struct ColorAxis {
    value: Signal<f64>,
    change: Callback<f64>,
    end: Option<Callback<f64>>,
    disabled: Signal<bool>,
}
impl ColorAxis {
    fn finish(self) {
        if let Some(cb) = self.end {
            cb.run(self.value.get_untracked());
        }
    }
    fn controlled(
        value: Option<RwSignal<f64>>,
        default_value: f64,
        on_change: Option<Callback<f64>>,
        end: Option<Callback<f64>>,
        disabled: Signal<bool>,
    ) -> Self {
        let value = value.unwrap_or_else(|| RwSignal::new(default_value));
        let change = Callback::new(move |v| {
            value.set(v);
            if let Some(f) = on_change {
                f.run(v);
            }
        });
        Self {
            value: value.into(),
            change,
            end,
            disabled,
        }
    }
    fn render(
        self,
        component: &'static str,
        size: String,
        label: String,
        focusable: bool,
        alpha: Option<Signal<String>>,
        styles: Styles,
    ) -> AnyView {
        let is_alpha = alpha.is_some();
        let max = if is_alpha { 1. } else { 360. };
        let class = |part: &str, base: &str| {
            styles.classes(
                part,
                &base.replace("mantine-ColorPicker-", &format!("mantine-{component}-")),
            )
        };
        let value = self.value;
        let disabled = self.disabled;
        let update = move |f: f64| {
            self.change.run(if is_alpha {
                round3(f.clamp(0., 1.))
            } else {
                (f * max).round().clamp(0., max)
            })
        };
        let drag = Drag::new(
            disabled,
            move |pt| update(pt.ratio(false)),
            Some(Callback::new(move |_| self.finish())),
        );
        let key = move |e: web_sys::KeyboardEvent| {
            if disabled.get_untracked() {
                return;
            }
            let x = value.get_untracked() / max;
            let p = match e.key().as_str() {
                "ArrowLeft" | "ArrowDown" => x - 0.05,
                "ArrowRight" | "ArrowUp" => x + 0.05,
                "Home" => 0.,
                "End" => 1.,
                _ => return,
            };
            e.prevent_default();
            update(p);
            self.finish();
        };
        let overlay = class("sliderOverlay", cp::SLIDER_OVERLAY);
        let pattern = if let Some(base) = alpha {
            let unit = rem(4.);
            let inv = rem(-4.);
            let side = rem(8.);
            let checkers = format!(
                "background-image:linear-gradient(45deg,var(--slider-checkers) 25%,transparent 25%),linear-gradient(-45deg,var(--slider-checkers) 25%,transparent 25%),linear-gradient(45deg,transparent 75%,var(--slider-checkers) 75%),linear-gradient(-45deg,var(--mantine-color-body) 75%,var(--slider-checkers) 75%);background-size:{side} {side};background-position:0 0,0 {unit},{unit} {inv},{inv} 0"
            );
            view!{<div class=overlay.clone() style=checkers></div><div class=overlay.clone() style:background-image=move||format!("linear-gradient(90deg,transparent,{})",base.get())></div>}.into_any()
        } else {
            view!{<div class=overlay.clone() style="background-image:linear-gradient(to right,hsl(0,100%,50%),hsl(60,100%,50%),hsl(120,100%,50%),hsl(170,100%,50%),hsl(240,100%,50%),hsl(300,100%,50%),hsl(360,100%,50%))"></div>}.into_any()
        };
        let vars = format!(
            "touch-action:none;--cp-thumb-size:{};",
            size_var("cp-thumb-size", &size)
        );
        view!{<div node_ref=drag.node class=class("slider",cp::SLIDER) style=styles.css("slider",&vars) data-size=size data-focus-ring="auto"
            data-hue=flag(!is_alpha) data-alpha=flag(is_alpha) role="slider" aria-label=opt(label)
            aria-valuenow=move||value.get() aria-valuemax=max aria-valuemin="0" aria-disabled=move||flag(disabled.get())
            tabindex=move||if focusable&&!disabled.get(){0}else{-1} on:keydown=key
            on:pointerdown=move|e|drag.down(e) on:pointermove=move|e|drag.moved(e,false)
            on:pointerup=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)>
            {pattern}
            <div class=overlay style:box-shadow=format!("rgba(0,0,0,.1) 0 0 0 {} inset, rgba(0,0,0,.15) 0 0 {} inset",rem(1.),rem(4.))></div>
            <div class=class("thumb",cp::THUMB) style=styles.css("thumb",&format!("top:{};--thumb-y-offset:0%",rem(1.)))
                style:background=move||if is_alpha{"transparent".into()}else{format!("hsl({},100%,50%)",value.get())}
                style:--thumb-x-offset=move||format!("{}%",value.get()/max*100.)></div>
        </div>}.into_any()
    }
}

#[component]
pub fn HueSlider(
    #[prop(optional)] value: Option<RwSignal<f64>>,
    #[prop(default = 0.)] default_value: f64,
    #[prop(optional)] on_change: Option<Callback<f64>>,
    #[prop(optional)] on_change_end: Option<Callback<f64>>,
    #[prop(default="md".into(),into)] size: String,
    #[prop(default="Hue".into(),into)] aria_label: String,
    #[prop(default = true)] focusable: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    ColorAxis::controlled(value, default_value, on_change, on_change_end, disabled).render(
        "HueSlider",
        size,
        aria_label,
        focusable,
        None,
        styles.resolve("HueSlider"),
    )
}

#[component]
pub fn AlphaSlider(
    #[prop(into)] color: Signal<String>,
    #[prop(optional)] value: Option<RwSignal<f64>>,
    #[prop(default = 1.)] default_value: f64,
    #[prop(optional)] on_change: Option<Callback<f64>>,
    #[prop(optional)] on_change_end: Option<Callback<f64>>,
    #[prop(default="md".into(),into)] size: String,
    #[prop(default="Alpha".into(),into)] aria_label: String,
    #[prop(default = true)] focusable: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    ColorAxis::controlled(value, default_value, on_change, on_change_end, disabled).render(
        "AlphaSlider",
        size,
        aria_label,
        focusable,
        Some(color),
        styles.resolve("AlphaSlider"),
    )
}

#[component]
pub fn ColorWheel(
    #[prop(optional)] value: Option<RwSignal<f64>>,
    #[prop(default = 0.)] default_value: f64,
    #[prop(default = 1.)] step: f64,
    #[prop(default = 180.)] size: f64,
    #[prop(default = 24.)] thickness: f64,
    #[prop(optional)] thumb_size: Option<f64>,
    #[prop(default = 100.)] saturation: f64,
    #[prop(default = 50.)] lightness: f64,
    #[prop(default = true)] with_thumb_indicator: bool,
    #[prop(optional)] on_change: Option<Callback<f64>>,
    #[prop(optional)] on_change_end: Option<Callback<f64>>,
    #[prop(default="Hue".into(),into)] aria_label: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let axis = ColorAxis::controlled(value, default_value, on_change, on_change_end, disabled);
    let value = axis.value;
    let step = step.clamp(0.001, 360.);
    let last = ((360. / step).ceil() - 1.) * step;
    let thumb = NodeRef::new();
    let drag = Drag::new(
        disabled,
        move |pt| {
            pt.focus_on_start(thumb);
            let nearest = (pt.angle() / step).round() * step;
            axis.change
                .run(if nearest >= 360. { 0. } else { round3(nearest) });
        },
        Some(Callback::new(move |_| axis.finish())),
    );
    let key = move |ev: web_sys::KeyboardEvent| {
        if disabled.get_untracked() {
            return;
        }
        let v = value.get_untracked();
        let next = match ev.key().as_str() {
            "ArrowLeft" | "ArrowDown" => {
                if v < step {
                    last
                } else {
                    v - step
                }
            }
            "ArrowRight" | "ArrowUp" => {
                if v + step >= 360. {
                    0.
                } else {
                    v + step
                }
            }
            "Home" => 0.,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        axis.change.run(round3(next));
        axis.finish();
    };
    let shade = move |h: f64| format!("hsl({h},{saturation}%,{lightness}%)");
    let stops = (0..=12)
        .map(|i| shade(f64::from(i * 30)))
        .collect::<Vec<_>>()
        .join(",");
    let mut vars = format!(
        "touch-action:none;--cw-size:{};--cw-thickness:{};--cw-ring-background:conic-gradient(from 0deg,{stops});",
        rem(size),
        rem(thickness)
    );
    if let Some(t) = thumb_size {
        set(&mut vars, "--cw-thumb-size", &rem(t));
    }
    let styles = styles.resolve("ColorWheel");
    view! {<div node_ref=drag.node class=styles.classes("root",&join(&["mantine-focus-auto",cw::ROOT])) style=styles.css("root",&vars)
        data-disabled=move||flag(disabled.get())
        on:pointerdown=move|e|drag.down(e) on:pointermove=move|e|drag.moved(e,false)
        on:pointerup=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)>
        <div node_ref=thumb role="slider" tabindex=move||if disabled.get(){-1}else{0} aria-valuemin="0" aria-valuemax="360" aria-valuenow=move||value.get()
            aria-valuetext=move||format!("{}°",value.get()) aria-label=aria_label aria-disabled=move||flag(disabled.get())
            class=styles.classes("thumb",cw::THUMB) style=styles.css("thumb","") on:keydown=key data-hidden=flag(!with_thumb_indicator)
            style:background-color=move||shade(value.get()) style:transform=move||format!("rotate({}deg) translateY(calc(-1 * var(--cw-thumb-offset)))",value.get())></div>
        <input type="hidden" name=opt(name) value=move||value.get()/>
    </div>}
}

#[derive(Clone, Copy)]
struct PickColor {
    text: RwSignal<String>,
    hsva: RwSignal<Hsva>,
    written: StoredValue<String>,
    format: &'static str,
    change: Option<Callback<String>>,
    end: Option<Callback<String>>,
    disabled: Signal<bool>,
}
impl PickColor {
    fn write(self, hsva: Hsva) {
        let text = hsva.format(self.format);
        self.hsva.set(hsva);
        self.written.set_value(text.clone());
        self.text.set(text.clone());
        if let Some(cb) = self.change {
            cb.run(text);
        }
    }
    fn finish(self) {
        if let Some(cb) = self.end {
            cb.run(self.text.get_untracked());
        }
    }
    fn axis(self, alpha: bool) -> ColorAxis {
        ColorAxis {
            disabled: self.disabled,
            value: Signal::derive(move || self.hsva.with(|c| if alpha { c.a } else { c.h })),
            change: Callback::new(move |v| {
                let mut c = self.hsva.get_untracked();
                if alpha {
                    c.a = v
                } else {
                    c.h = v
                };
                self.write(c);
            }),
            end: Some(Callback::new(move |_| self.finish())),
        }
    }
    fn saturation(self, focusable: bool, label: String, styles: &Styles) -> AnyView {
        let hsv = self.hsva;
        let update = move |s: f64, v: f64| {
            self.write(Hsva {
                s: s.clamp(0., 100.).round(),
                v: v.clamp(0., 100.).round(),
                ..hsv.get_untracked()
            })
        };
        let drag = Drag::new(
            self.disabled,
            move |pt| update(100. * pt.x(), 100. * (1. - pt.y())),
            Some(Callback::new(move |_| self.finish())),
        );
        let key = move |e: web_sys::KeyboardEvent| {
            if self.disabled.get_untracked() {
                return;
            }
            let Hsva { s, v, .. } = hsv.get_untracked();
            match e.key().as_str() {
                "ArrowRight" => update(s + 5., v),
                "ArrowLeft" => update(s - 5., v),
                "ArrowUp" => update(s, v + 5.),
                "ArrowDown" => update(s, v - 5.),
                _ => return,
            }
            e.prevent_default();
            self.finish();
        };
        let overlay = styles.classes("saturationOverlay", cp::SATURATION_OVERLAY);
        view!{<div class=styles.classes("saturation",cp::SATURATION) style=styles.css("saturation","touch-action:none;")
                role="slider" aria-label=label aria-valuemin="0" aria-valuemax="1" aria-valuenow=move||hsv.get().s/100.
                aria-valuetext=move||hsv.get().format("rgba") tabindex=move||if focusable&&!self.disabled.get(){0}else{-1}
                node_ref=drag.node on:keydown=key on:pointerdown=move|e|drag.down(e) on:pointermove=move|e|drag.moved(e,false)
                on:pointerup=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)>
            <div class=overlay.clone() style:background-color=move||format!("hsl({},100%,50%)",hsv.get().h)></div>
            <div class=overlay.clone() style="background-image:linear-gradient(90deg,#fff,transparent)"></div>
            <div class=overlay style="background-image:linear-gradient(0deg,#000,transparent)"></div>
            <div class=styles.classes("thumb",cp::THUMB) style=styles.css("thumb","") style:background-color=move||hsv.get().format("hex")
                style:--thumb-y-offset=move||format!("{}%",100.-hsv.get().v) style:--thumb-x-offset=move||format!("{}%",hsv.get().s)></div>
        </div>}.into_any()
    }
}

#[component]
pub fn ColorPicker(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(default="#ffffff".into(),into)] default_value: String,
    #[prop(default = "hex")] format: &'static str,
    #[prop(default="md".into(),into)] size: String,
    #[prop(optional)] full_width: bool,
    #[prop(optional)] swatches: Vec<String>,
    #[prop(default = 7)] swatches_per_row: usize,
    #[prop(default = true)] with_picker: bool,
    #[prop(default = true)] focusable: bool,
    #[prop(default="Saturation and brightness".into(),into)] saturation_label: String,
    #[prop(default="Hue".into(),into)] hue_label: String,
    #[prop(default="Alpha".into(),into)] alpha_label: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] on_change_end: Option<Callback<String>>,
    #[prop(optional)] on_color_swatch_click: Option<Callback<String>>,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let text = value.unwrap_or_else(|| RwSignal::new(default_value));
    let written = StoredValue::new(text.get_untracked());
    let hsva = RwSignal::new(parse_color(&written.get_value()).unwrap_or_default());
    Effect::new(move |_| {
        let value = text.get();
        if value != written.get_value() {
            if let Some(c) = parse_color(&value) {
                hsva.set(c);
            }
            written.set_value(value);
        }
    });
    let color = PickColor {
        text,
        hsva,
        written,
        format,
        change: on_change,
        end: on_change_end,
        disabled,
    };
    let styles = styles.resolve("ColorPicker");
    let alpha = matches!(format, "hexa" | "rgba" | "hsla");
    let mut vars = format!(
        "--cp-body-spacing:{};--cp-swatch-size:{}%;",
        spacing(&size),
        100. / swatches_per_row.max(1) as f64
    );
    for var in [
        "cp-preview-size",
        "cp-width",
        "cp-thumb-size",
        "cp-saturation-height",
    ] {
        set(&mut vars, &format!("--{var}"), &size_var(var, &size));
    }
    let picker=with_picker.then(||{
        let saturation=color.saturation(focusable,saturation_label,&styles);
        let hue=color.axis(false).render("ColorPicker",size.clone(),hue_label,focusable,None,styles.clone());
        let opacity=alpha.then(||color.axis(true).render("ColorPicker",size.clone(),alpha_label,focusable,
            Some(Signal::derive(move||hsva.get().format("hex"))),styles.clone()));
        let preview=alpha.then(||view!{<ColorSwatch color=text radius="sm" size="var(--cp-preview-size)" styles=Styles::default().class("root",styles.classes("preview",cp::PREVIEW))/>});
        view!{{saturation}
            <div class=styles.classes("body",cp::BODY) style=styles.css("body","")>
                <div class=styles.classes("sliders",cp::SLIDERS) style=styles.css("sliders","")>{hue}{opacity}</div>
                {preview}
            </div>
        }
    });
    let buttons=(!swatches.is_empty()).then(||view!{
        <div class=styles.classes("swatches",cp::SWATCHES) style=styles.css("swatches","")>
            {swatches.into_iter().map(|swatch|{
                let shade=parse_color(&swatch);
                let choose=Callback::new(move|_|{
                    if !disabled.get_untracked()&&let Some(c)=shade{
                        color.write(c);color.finish();
                        if let Some(f)=on_color_swatch_click{f.run(text.get_untracked());}
                    }
                });
                view!{<ColorSwatch color=swatch.clone() aria_label=swatch radius="sm" focusable on_click=choose
                    styles=Styles::default().class("root",styles.classes("swatch",cp::SWATCH)).style("root",styles.css("swatch",""))
                    attr:data-swatch="true" attr:disabled=move||disabled.get()/>}
            }).collect_view()}
        </div>
    });
    view! {<div class=styles.classes("wrapper",cp::WRAPPER) style=styles.css("wrapper",&vars)
        data-size=size data-full-width=flag(full_width) data-disabled=move||flag(disabled.get())>
        {opt(name).map(|name|view!{<input type="hidden" name=name value=move||text.get()/>})}
        {picker}{buttons}
    </div>}
}

#[wasm_bindgen]
extern "C" {
    type EyeDropper;
    #[wasm_bindgen(constructor, catch)]
    fn new() -> Result<EyeDropper, JsValue>;
    #[wasm_bindgen(method, catch)]
    async fn open(this: &EyeDropper) -> Result<JsValue, JsValue>;
}

#[component]
pub fn ColorInput(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(default = "hex")] format: &'static str,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] on_change_end: Option<Callback<String>>,
    #[prop(default = true)] fix_on_blur: bool,
    #[prop(optional)] disallow_input: bool,
    #[prop(default = true)] with_preview: bool,
    #[prop(default = true)] with_eye_dropper: bool,
    #[prop(default = true)] with_picker: bool,
    #[prop(optional)] swatches: Vec<String>,
    #[prop(default = 7)] swatches_per_row: usize,
    #[prop(optional)] close_on_color_swatch_click: bool,
    #[prop(optional)] full_width: bool,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let valid = StoredValue::new(String::new());
    Effect::new(move |_| {
        let text = value.get();
        if text.trim().is_empty() || parse_color(&text).is_some() {
            valid.set_value(text);
        }
    });
    let commit = move |text: String| {
        if !value.is_disposed() {
            value.set(text.clone());
            if let Some(f) = on_change {
                f.run(text.clone());
            }
            if let Some(f) = on_change_end
                && let Some(c) = parse_color(&text)
            {
                f.run(c.format(format));
            }
        }
    };
    let mut styles = styles.resolve("ColorInput");
    set(
        styles.styles.entry("wrapper".into()).or_default(),
        "--input-left-section-pointer-events",
        "none",
    );
    let field = Field {
        name: "ColorInput",
        id: id.unwrap_or_else(|| crate::theme::id("color")),
        label,
        description,
        error,
        size: size.clone(),
        variant,
        radius,
        required,
        disabled,
        styles: styles.clone(),
        ..Default::default()
    };
    let preview = with_preview.then(|| {
        let color = Signal::derive(move || {
            value.with(|s| {
                if parse_color(s).is_some() {
                    s.clone()
                } else {
                    "#fff".into()
                }
            })
        });
        let styles = Styles::default()
            .class("root", styles.classes("colorPreview", ci::COLOR_PREVIEW))
            .var("--ci-preview-size", &size_var("ci-preview-size", &size));
        view! {<ColorSwatch color size="var(--ci-preview-size)" styles/>}.into_any()
    });
    let dropper=(with_eye_dropper&&js_sys::Reflect::has(&window(),&"EyeDropper".into()).unwrap_or(false)).then(||{
        let button=Styles::default().class("root",styles.classes("eyeDropperButton",ci::EYE_DROPPER_BUTTON)).var("--ci-button-size",&size_var("ci-button-size",&size));
        let choose=move|_|{
            if let Ok(dropper)=EyeDropper::new(){
                spawn_local(async move{
                    if let Ok(pick)=dropper.open().await
                        &&let Ok(raw)=js_sys::Reflect::get(&pick,&"sRGBHex".into())
                        &&let Some(c)=raw.as_string().and_then(|s|parse_color(&s)){
                        commit(c.format(format));
                    }
                });
            }
        };
        let icon_size=size_var("ci-eye-dropper-icon-size",&size);
        let icon_class=styles.classes("eyeDropperIcon",ci::EYE_DROPPER_ICON);
        (move||(!disabled.get()&&!readonly.get()).then(||{
            let icon_class=icon_class.clone();
            let icon_size=icon_size.clone();
            view!{<ActionIcon variant="subtle" color="gray" styles=button.clone() attr:aria-label="Pick color from screen" on:click=choose>
                <svg class=icon_class.clone() style=format!("--ci-eye-dropper-icon-size:{icon_size};width:var(--ci-eye-dropper-icon-size);height:var(--ci-eye-dropper-icon-size)") viewBox="0 0 24 24"
                    stroke-width="1.5" stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round">
                    {["M0 0h24v24H0z","M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0","M12 3l0 4","M12 21l0 -3","M3 12l4 0","M21 12l-3 0","M12 12l0 .01"]
                        .into_iter().enumerate().map(|(i,d)|view!{<path d=d stroke=(i==0).then_some("none")/>}).collect_view()}
                </svg>
            </ActionIcon>}
        })).into_any()
    });
    let opened = RwSignal::new(false);
    let can_open = with_picker || !swatches.is_empty();
    let open = move || {
        if can_open && !disabled.get_untracked() && !readonly.get_untracked() {
            opened.set(true)
        }
    };
    let blur = move || {
        opened.set(false);
        if fix_on_blur && value.get_untracked() != valid.get_value() {
            commit(valid.get_value());
        }
    };
    let input = view! {
        <input class=field.class("input",c::input::INPUT) id=field.id.clone() name=opt(name) placeholder=opt(placeholder)
            autocomplete="off" spellcheck="false" required=required disabled=move||disabled.get() readonly=move||disallow_input||readonly.get()
            aria-expanded=move||opened.get().to_string() aria-describedby=field.described() data-variant=field.variant.clone()
            data-error=move||flag(!error.with(String::is_empty)) prop:value=move||value.get()
            on:focus=move|_|open() on:click=move|_|open() on:blur=move|_|blur()
            on:input=move|ev|commit(event_target_value(&ev))/>
    };
    let node = NodeRef::new();
    let mut config = Floating::at(format!("{}-wrapper", field.id), "bottom-start");
    if !full_width {
        config.width.clear();
    }
    config.max_height = f64::INFINITY;
    config.attach(
        node,
        opened.into(),
        Callback::new(move |_| opened.set(false)),
    );
    let control = field.wrap(input.into_any(), preview, dropper, false, disallow_input);
    let dropdown = move || {
        opened.get().then(||view!{
        <div node_ref=node popover="manual" style=styles.css("dropdown",FLOAT_CSS) class=styles.classes("dropdown",&join(&[c::popover::DROPDOWN,ci::DROPDOWN]))
            on:mousedown=move|e|e.prevent_default()>
            <ColorPicker value format size=size.clone() swatches=swatches.clone() swatches_per_row with_picker full_width focusable=false
                on_change=Callback::new(move|s|if let Some(f)=on_change{f.run(s);})
                on_change_end=Callback::new(move|s|if let Some(f)=on_change_end{f.run(s);})
                on_color_swatch_click=Callback::new(move|_|if close_on_color_swatch_click{opened.set(false);})/>
        </div>
    })
    };
    view! {{control}{dropdown}}
}

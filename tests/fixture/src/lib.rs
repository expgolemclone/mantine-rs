use leptos::prelude::*;
use mantine::*;
use wasm_bindgen::prelude::*;

#[component]
fn Examples() -> impl IntoView {
    let data = vec![
        TreeNode::new("a", "Folder").branch(vec![
            TreeNode::new("b", "First"),
            TreeNode::new("c", "Second"),
        ]),
        TreeNode::new("d", "Other"),
    ];
    let scheme = if document()
        .document_element()
        .unwrap()
        .get_attribute("data-mantine-color-scheme")
        .as_deref()
        == Some("dark")
    {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    let drawer = RwSignal::new(false);
    let schedule_day = date(2024, 2, 14);
    let at = move |t: &str| schedule_day.and_time(parse_time(t).unwrap());
    let appointments = vec![
        ScheduleEventData::new("a", "Review", at("10:00"), at("11:30"), "blue").resource("1"),
        ScheduleEventData::new("b", "Design", at("10:30"), at("11:45"), "green").resource("1"),
        ScheduleEventData::all_day("c", "Workshop", schedule_day, "red").resource("2"),
        ScheduleEventData::new("d", "Busy", at("10:00"), at("11:30"), "blue")
            .background()
            .resource("2"),
    ];
    let month_events = RwSignal::new(vec![appointments[0].clone(), appointments[3].clone()]);
    let mut theme = Theme {
        auto_contrast: true,
        ..Default::default()
    };
    theme.components.insert(
        "Center".into(),
        Styles::default().style("root", "padding:7px"),
    );
    let gallery = create_lightbox();
    let picture = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==";
    let emojis = || {
        EmojiData::default().group(
            "nature",
            "Nature",
            vec![
                Emoji {
                    keywords: vec!["feline".into()],
                    ..Emoji::new("cat", "Cat", "🐈")
                },
                Emoji {
                    keywords: vec!["hound".into()],
                    ..Emoji::new("dog", "Dog", "🐕")
                },
            ],
        )
    };
    let palette = create_spotlight();
    let command = RwSignal::new("");
    let manager = ModalsStore::default();
    let decision = RwSignal::new("idle");
    let confirm = Callback::new(move |_| decision.set("yes"));
    let cancel = Callback::new(move |_| decision.set("no"));
    let notices = create_notifications_store();
    let drop_text = RwSignal::new(String::new());
    let progress = create_nprogress();
    let guided = RwSignal::new(false);
    let dialogs = use_modals_stack();
    let nested_theme = Theme {
        components: [(
            "Center".into(),
            Styles::default().style("root", "border:2px solid red"),
        )]
        .into(),
        ..Default::default()
    };
    let folders = || {
        vec![TreeNode::new("branch", "Animals").branch(vec![
            TreeNode::new("leaf", "Lynx"),
            TreeNode::new("second", "Owl"),
        ])]
    };
    view! {
        <MantineProvider color_scheme=scheme>
            <main id="rust">
                <div><Button>"Action"</Button></div>
                <div><Button color="red" variant="subtle" size="md" radius="xl" left_section=||"L">"Action"</Button></div>
                <div><Button variant="outline" color="teal" size="compact-sm" disabled=true>"Locked"</Button></div>
                <div><ActionIcon variant="subtle" size="xl" attr:aria-label="Open" on:click=move|_|drawer.set(true)>"+"</ActionIcon></div>
                <div><CloseButton attr:aria-label="Close"/></div>
                <div><Toggle>"Toggle"</Toggle></div>
                <div><TextInput size="md" input_type="search" left_section=||"?" placeholder="Search" label="Query"/></div>
                <div><TextInput label="Field" required=true description="Help" error="Error"/></div>
                <div><Textarea rows=3 label="Bio"/></div>
                <div><PasswordInput label="Secret" radius="xl"/></div>
                <div><PasswordInput label="Key" right_section=||"!" error=String::from("Required") left_section=||"#"/></div>
                <div><NativeSelect label="Pick" data=choices(["One","Two"]) error=String::from("Invalid") styles=Styles::default().style("wrapper","width:188px").style("input","font-weight:600")/></div>
                <div><Tree data controller=TreeController::new() select_on_click=true level_offset="md" attr:aria-label="Tree"/></div>
                <div><Progress value=42.0 size="sm"/></div>
                <div><Loader kind="dots"/></div>
                <div><Paper with_border=true padding="md" radius="md">"Card"</Paper></div>
                <div><ProgressRoot size="xl" auto_contrast=true styles=Styles::default().style("section","border-radius:4px").style("label","font-size:12px")>
                    <ProgressSection value=56.0 color="yellow"><ProgressLabel>"56%"</ProgressLabel></ProgressSection>
                </ProgressRoot></div>
                <div><RingProgress sections=vec![RingSection::new(30.,"blue")]/></div>
                <div><RingProgress size=150.0 thickness=6.0 round_caps=true start_angle=135.0
                    sections=vec![RingSection::new(15.,"blue"),RingSection::new(25.,"red"),RingSection::new(40.,"green")]/></div>
                <div><SemiCircleProgress value=40.0/></div>
                <div><SemiCircleProgress value=0.0 down=true clockwise=true>"0%"</SemiCircleProgress></div>
                <div><Burger opened=true attr:aria-label="Menu"/></div>
                <div><Anchor href="#">"Link"</Anchor></div>
                <div><Text size="sm" inline=true>"Text"</Text></div>
                <div><Title order=3>"Heading"</Title></div>
                <div><Code block=true>"let i = 0;"</Code></div>
                <div><Kbd>"Ctrl"</Kbd></div>
                <div><Blockquote cite="Author">"Quote"</Blockquote></div>
                <div><Mark>"Key"</Mark></div>
                <div><List><ListItem>"Item"</ListItem></List></div>
                <div><Typography>"Body"</Typography></div>
                <div><Highlight text=String::from("Hello there") highlight=vec![String::from("lo")] /></div>
                <div><Badge color="cyan" variant="light">"Word"</Badge></div>
                <div><ThemeIcon>"x"</ThemeIcon></div>
                <div><Avatar name="Ben White"/></div>
                <div><Indicator label="3">"Test"</Indicator></div>
                <div><Pill>"Red"</Pill></div>
                <div><Card padding="md"><CardSection>"Inside"</CardSection></Card></div>
                <div><Alert title="Title">"Body"</Alert></div>
                <div><Notification title="Title">"Message"</Notification></div>
                <div><Skeleton height="48px"/></div>
                <div><Table striped=true with_table_border=true><TableThead><TableTr><TableTh>"Key"</TableTh></TableTr></TableThead><TableTbody><TableTr><TableTd>"Value"</TableTd></TableTr></TableTbody></Table></div>
                <div><DataList><DataListItem><DataListItemLabel>"Key"</DataListItemLabel><DataListItemValue>"Value"</DataListItemValue></DataListItem></DataList></div>
                <div><Group gap="xs" grow=true><span>"One"</span><span>"Two"</span></Group></div>
                <div><Stack gap="md"><div>"a"</div><div>"b"</div></Stack></div>
                <div><Flex gap="sm" align="center"><span>"One"</span><span>"Two"</span></Flex></div>
                <div><Space height="md"/></div>
                <div><Divider label="Or" styles=Styles::default().style("label", "opacity:.85;color:var(--mantine-color-bright)")/></div>
                <div data-autosize-test="true"><Textarea label="Message" autosize=true rows=5 max_rows=10/></div>
                <div><Textarea autosize=true placeholder="Short"/></div>
                <div><div style="height:80px;position:relative"><Overlay color="#123456" opacity=0.65 background_opacity=0.4/></div></div>
                <div><Button variant="gradient">"Start"</Button></div>
                <div><Center>"Middle"</Center></div>
                <div><Container size="sm">"Pane"</Container></div>
                <div><SimpleGrid cols=2><div>"1"</div><div>"2"</div></SimpleGrid></div>
                <div><Grid><GridCol span=4>"1"</GridCol><GridCol span=8>"2"</GridCol></Grid></div>
                <div><Checkbox label="React" description="Info" default_checked=true/></div>
                <div><Checkbox label="Select all" indeterminate=true size="lg" description="Some selected" error=String::from("Select every item") styles=Styles::default().style("label","font-weight:700")/></div>
                <div><Radio label="Radio" color="red" size="md" default_checked=true/></div>
                <div><Switch label="Switch" on_label="1" off_label="0" size="md" default_checked=true/></div>
                <div><Chip default_checked=true>"Chip"</Chip></div>
                <div><Fieldset legend="Field">"Body"</Fieldset></div>
                <div><SegmentedControl data=choices(["A","B","C"])
                    styles=Styles::default().style("root","border:1px solid transparent")/></div>
                <div><CheckboxCard default_checked=true><CheckboxIndicator/></CheckboxCard></div>
                <div><Tabs default_value="a"><TabsList><TabsTab value="a">"One"</TabsTab><TabsTab value="b">"Two"</TabsTab></TabsList><TabsPanel value="a">"Panel A"</TabsPanel><TabsPanel value="b">"Panel B"</TabsPanel></Tabs></div>
                <div><Accordion variant="separated" default_value=vec![String::from("a")]><AccordionItem value="a"><AccordionControl>"One"</AccordionControl><AccordionPanel>"Text"</AccordionPanel></AccordionItem></Accordion></div>
                <div><NavLink active=true label="Link" href="#" description="Desc"/></div>
                <div><Spoiler show_label="More" hide_label="Less">"content"</Spoiler></div>
                <div><Pagination total=9 default_value=3/></div>
                <div><Timeline active=0><TimelineItem title="Download">"Today"</TimelineItem><TimelineItem title="Next">"Tomorrow"</TimelineItem></Timeline></div>
                <div><Toolbar><ToolbarGroup><ToolbarToggle>"B"</ToolbarToggle></ToolbarGroup><ToolbarDivider/></Toolbar></div>
                <div><Stepper active=1usize><StepperStep slot label="One" description="First">"A"</StepperStep><StepperStep slot label="Two">"B"</StepperStep><StepperStep slot label="Three">"C"</StepperStep></Stepper></div>
                <div><NumberInput label="Number" default_value=42.0/></div>
                <div><Stat label="Profit" value=45.0 diff=20.0/></div>
                <div><RollingNumber value=123.0/></div>
                <div><Slider default_value=30.0 marks=vec![SliderMark::new(20.,"a")]
                    styles=Styles::default().style("track","height:6px").style("bar","background-color:teal").style("markLabel","font-weight:700")/></div>
                <div><RangeSlider default_value=[10.,70.]/></div>
                <div><AngleSlider default_value=45.0 styles=Styles::default().style("label","font-size:11px")/></div>
                <div><CompareSlider before=||"Left" after=||"Right" default_position=32.5 transition_duration=120
                    styles=Styles::default().style("root","height:96px").style("divider","opacity:0.75").style("handle","border-radius:4px")/></div>
                <div><Rating default_value=1.0 count=3/></div>
                <div><Select data=choices(["A","B"]) default_value="B" label="Pick one" styles=Styles::default().style("input","border-radius:15px")/></div>
                <div><Select label="City" size="md" data=choices([
                    Choice::new("par","Paris").group("Europe"), Choice::new("rom","Rome").group("Europe"),
                    Choice::new("osl","Oslo").group("Europe").disabled(), Choice::new("tyo","Tokyo").group("Asia"),
                ]) default_value="rom" name="city" searchable=true clearable=true with_aligned_labels=true max_dropdown_height=100./></div>
                <div><MultiSelect styles=Styles::default().style("pill","font-weight:700") data=choices([Choice::new("a","Able"),Choice::new("b","Baker").disabled()])
                    default_value=vec!["b".to_string()] placeholder="Choose" clearable=true/></div>
                <div><Autocomplete data=choices([Choice::new("r","Rust"),Choice::new("j","Java")]) placeholder="Type here" clearable=true/></div>
                <div><TagsInput label="Tags"/></div>
                <div><MultiSelect data=choices(["A","B"]) default_value=vec!["B".to_string()]/></div>
                <div><FileInput label="Upload" placeholder="Choose"/></div>
                <div><MaskInput label="Code" mask="99-AAA"/></div>
                <div><PinInput length=4 default_value="123"/></div>
                <div><PhoneInput label="Phone" default_country="us"/></div>
                <div><ColorSwatch color=String::from("#aabbcc") size="22"/></div>
                <div><HueSlider default_value=120.0/></div>
                <div><AlphaSlider color=String::from("red") default_value=0.4/></div>
                <div><ColorWheel default_value=48.0/></div>
                <div><ColorPicker format="hexa" default_value="#228be6" swatches=vec!["#f00".into(),"#0f0".into()]/></div>
                <div><ColorInput label="Color" default_value="#228be6"/></div>
                <div><Carousel with_indicators=true><CarouselSlide>"One"</CarouselSlide><CarouselSlide>"Two"</CarouselSlide><CarouselSlide>"Three"</CarouselSlide></Carousel></div>
                <div data-scroll-test=""><ScrollArea height="80" kind="auto"><div style="height:280px">"Test"</div></ScrollArea></div>
                <div><ScrollAreaAutosize max_height="80">"Small"</ScrollAreaAutosize></div>
                <div><Scroller>"Content"</Scroller></div>
                <div><Marquee repeat=2>"Sample"</Marquee></div>
                <div><Tilt with_glare=true><TiltLayer>"Layer"</TiltLayer></Tilt></div>
                <div><OverflowList data=vec!["One","Two","Three"] max_visible_items=2 render_item=Callback::new(|(value,_):(&'static str,usize)|view!{<span>{value}</span>}.into_any()) render_overflow=Callback::new(|values:Vec<&'static str>|view!{<button>{values.len()}</button>}.into_any())/></div>
                <div><Splitter><SplitterPane slot default_size=40.0 min=20.0>"Left"</SplitterPane><SplitterPane slot default_size=60.0>"Right"</SplitterPane></Splitter></div>
                <div><FloatingWindow within_portal=false dimensions=WindowDimensions{initial_width:Some(200.),initial_height:Some(80.),..Default::default()} with_border=true>"Window"<FloatingWindowResizeHandle/></FloatingWindow></div>
                <div><TreeSelect data=folders() label="Folder" default_value="leaf" error=String::from("Choose another") styles=Styles::default().style("input","font-weight:700")/></div>
                <div><Cascader data=folders() label="Destination"/></div>
                <div><Mentions label="Chat" default_value="Hello @[Ada](1)" name="chat"><Mention slot data=choices([Choice::new("1","Ada"),Choice::new("2","Alice")])/></Mentions></div>
                <div><Mentions single_line=true placeholder="Write here"/></div>
                <div><Button attr:id="start-tour" on:click=move|_|guided.set(true)>"Start"</Button><Tour active=guided within_portal=false><TourStep slot title="Welcome">"First step"</TourStep><TourStep slot title="Finish" target="#rust .mantine-Toggle-root">"Last step"</TourStep></Tour></div>
                <div><Persona name="Ada Byron" secondary="Writer" status="available"/></div>
                <div><EmptyState title="Empty" description="Note" indicator=||"!"><EmptyStateActions>"Actions"</EmptyStateActions></EmptyState></div>
                <div><InputLabel required=true size="md">"Subject"</InputLabel><InputDescription>"Note"</InputDescription><InputError size="sm">"Oops"</InputError><InputSuccess>"Great"</InputSuccess><InputPlaceholder>"Hint"</InputPlaceholder><InputClearButton/></div>
                <div><Toolbar><ToolbarToggleGroup><ToolbarToggleItem value="a">"A"</ToolbarToggleItem><ToolbarToggleItem value="b">"B"</ToolbarToggleItem></ToolbarToggleGroup></Toolbar></div>
                <div><NavigationProgress store=progress within_portal=false initial_progress=30.0 step_interval=150/><button id="start-progress" on:click=move|_|progress.start()>"Start progress"</button><button id="end-progress" on:click=move|_|progress.complete()>"Complete"</button></div>
                <div><Dropzone accept="image/png" max_size=3.0 on_drop_any=Callback::new(move|files:DroppedFiles|drop_text.set(format!("{}/{}",files.accepted.len(),files.rejected.len())))><DropzoneIdle>"Choose"</DropzoneIdle><DropzoneAccept>"Drop"</DropzoneAccept><DropzoneReject>"Reject"</DropzoneReject></Dropzone><span id="drops">{move||drop_text.get()}</span></div>
                <div><Notifications within_portal=false store=notices limit=1 auto_close=0 transition_duration=0/></div>
                <div><EmojiPicker data=emojis()/></div>
                <div><EmojiPickerInput data=emojis() label="Emoji" placeholder="Pick" clearable=true/></div>
                <div><CodeHighlight code="\n  let x = 1;\n  let y = 2;\n" language="ts" with_line_numbers=true with_border=true with_first_line_indentation=true/></div>
                <div><InlineCodeHighlight code=" const x = 5; " language="ts" radius="sm"/></div>
                <div><CodeHighlight code="\n  let x = 1;\n  let y = 2;\n" with_expand_button=true default_expanded=false max_collapsed_height="28" with_copy_button=false/></div>
                <div><CodeHighlightTabs code=vec![CodeFile::new("app.rs","rust","fn main() {}"),CodeFile::new("test.rs","rust","assert!(true);")] with_copy_button=false/></div>
                <div><Diff previous_value="a\nb\nlet x = 1;\nend\nz" current_value="a\nb\nlet x = 2;\nend\nz" context_lines=1/></div>
                <div><Diff previous_value="hi\nold line" current_value="hi\nnew line\nadded" mode="split" diff_method="chars" with_line_numbers=false/></div>
                <div><JsonViewer value=serde_json::json!({"title":"box","items":[1,2],"opts":{"enabled":true}}) with_line_numbers=true with_controls=true with_chevrons=true/></div>
                <div><JsonViewer value=serde_json::json!([true,{"key":"text","n":3},null]) root_name="root" with_key_quotes=true with_types=true with_size=true with_border=true with_copy_button=true default_expand_depth=2/></div>
                <div><JsonViewer value=serde_json::json!({"data":[1,2,3,4,5],"sample":"A😀Z"}) collapse_strings_after_length=2 group_arrays_after_length=2 default_expand_depth=2 with_copy=true/></div>
                <div><Day date=date(2024,2,11) weekend=true selected=true size="md"/></div>
                <div><PickerControl in_range=true size="lg">"2016"</PickerControl></div>
                <div><CalendarHeader label="February" previous_disabled=true size="sm"/></div>
                <div><Month default_date=date(2024,2,1) with_week_numbers=true hide_outside_dates=true/></div>
                <div><YearsList default_date=date(2024,2,1) size="md"/></div>
                <div><MonthsList default_date=date(2024,2,1) size="md"/></div>
                <div><QuartersList default_date=date(2024,2,1) size="md"/></div>
                <div><MiniCalendar default_date=date(2024,2,1) min_date=date(2024,2,1) number_of_days=5/></div>
                <div><Calendar default_date=date(2024,2,1) with_native_level_select=true years_select_range=[2023,2026] size="xs"/></div>
                <div><DatePicker default_date=date(2024,2,1) min_date=date(2024,2,1) max_date=date(2024,3,14) default_value=[date(2024,2,8),date(2024,2,14)] kind="range"/></div>
                <div><WeekPicker default_date=date(2024,2,1) default_value=date(2024,2,12) first_day_of_week=1/></div>
                <div><MonthPicker default_date=date(2024,2,1) default_value=vec![date(2024,2,1),date(2024,4,1)] kind="multiple"/></div>
                <div><QuarterPicker default_date=date(2024,2,1) default_value=date(2024,1,1) size="md"/></div>
                <div><YearPicker default_date=date(2024,2,1) default_value=date(2024,1,1) size="xs" min_date=date(2021,1,1)/></div>
                <div><DatePicker default_date=date(2024,2,1) size="xs" hide_weekdays=true presets=vec![DatePreset::new("Leap day",date(2024,2,29))]/></div>
                <div><TimeValue value="07:05:02" format="12h" with_seconds=true/></div>
                <div><TimeInput default_value="14:38:45" min_time="08:45:00" max_time="18:00:00" with_seconds=true label="Time"/></div>
                <div><TimeGrid data=vec!["08:45".to_string(),"12:00".into(),"14:15".into()] min_time="09:00" format="12h" default_value="14:15" allow_deselect=true/></div>
                <div><TimePicker default_value="15:34:22" with_seconds=true format="12h" label="Time" with_dropdown=true clearable=true minutes_step=5/></div>
                <div><TimePicker default_value="05:45" format="12h" label="Start"/></div>
                <div><TimePicker default_value="125:30" kind="duration" label="Duration"/></div>
                <div><MaskedDateInput label="Date" with_time=true with_seconds=true default_value="2024-02-29 07:32:10"/></div>
                <div><MaskedDateInput label="Month" with_dropdown=false fields_order=[DateField::Year,DateField::Month,DateField::Day]/></div>
                <div><DatePickerInput label="Birthday" clearable=true name="birthday" default_value=date(2024,2,29)/></div>
                <div><WeekPickerInput label="Week" placeholder="Pick week"/></div>
                <div><MonthPickerInput default_value=vec![date(2024,3,1),date(2024,5,1)] kind="multiple"/></div>
                <div><QuarterPickerInput default_value=date(2024,5,1) label="Quarter"/></div>
                <div><YearPickerInput default_value=[date(2023,1,1),date(2024,1,1)] kind="range" name="annual" clearable=true/></div>
                <div><DateInput default_value=date(2024,2,10) label="Date" name="d" value_format="DD/MM/YYYY"/></div>
                <div><InlineDateTimePicker default_value=date(2024,2,29).and_hms_opt(13,32,47).unwrap() with_seconds=true/></div>
                <div><InlineDateTimePicker kind="range" default_value=[date(2024,2,20).and_hms_opt(7,45,0).unwrap(),date(2024,2,26).and_hms_opt(18,30,0).unwrap()] full_width=false allow_single_date_in_range=true/></div>
                <div><DateTimePicker name="meeting" label="Meeting" clearable=true with_seconds=true default_value=date(2024,2,25).and_hms_opt(10,30,5).unwrap() min_date=date(2024,2,22).and_hms_opt(9,0,0).unwrap()/></div>
                <div><DateTimePicker name="period" placeholder="Pick a period" kind="range" default_time_value="08:30" default_date=date(2024,2,15)/></div>
                <div><DatesProvider settings=DatesSettings{consistent_weeks:true,..Default::default()}><DatePicker default_date=date(2024,2,1) number_of_columns=2 first_day_of_week=0 with_week_numbers=true size="xs"/></DatesProvider></div>
                <div><MonthPickerInput default_value=date(2024,8,1) dropdown_type="modal" label="Month" name="modal-month"/></div>
                <div><TimePicker label="Presets" with_dropdown=true presets=vec![TimePresetGroup{label:"Afternoon".into(),times:vec!["13:45".into(),"16:30".into()]}] options=SpinOptions{close_dropdown_on_preset_select:true,..Default::default()}/></div>
                <div><DateInput name="stamp" label="Stamp" with_time=true value_format="DD/MM/YYYY HH:mm:ss" default_value=date(2024,5,2) default_time=parse_time("15:35:22").unwrap()/></div>
                <div><MaskedDateInput name="bounds" default_value="2024-01-02" min_date=date(2024,1,1) max_date=date(2024,2,29) date_separator="." with_dropdown=false/></div>
                <div><DatePickerInput label="Range" name="readonly-range" readonly=true clearable=true default_value=[date(2024,6,2),date(2024,6,7)] kind="range" label_separator="to"/></div>
                <div><WeekPickerInput label="Week" name="weekly" first_day_of_week=0 default_value=date(2024,6,2)/></div>
                <div><ScheduleEvent event=appointments[0].clone() with_resize=true/></div>
                <div><ScheduleEvent event=appointments[1].clone().variant("filled") auto_size=true nowrap=true size="md" hanging="end" radius="md"/></div>
                <div><ScheduleBackgroundEvent event=appointments[3].clone() interactive=true/></div>
                <div><MoreEvents events=appointments[..3].to_vec() more_events_count=2/></div>
                <div><ScheduleHeader><ScheduleHeaderPrevious/><ScheduleHeaderToday/><ScheduleHeaderNext/></ScheduleHeader></div>
                <div><ScheduleHeaderViewSelect value=ScheduleViewLevel::Week/></div>
                <div><ScheduleHeaderMonthYearSelect default_date=schedule_day start_year=2022 end_year=2026/></div>
                <div><div style="height:120px;position:relative"><CurrentTimeIndicator get_current_time=Some(Callback::new(move|_|schedule_day.and_hms_opt(11,30,0).unwrap()))/></div></div>
                <div><TableScrollContainer min_width="700"><Table><TableTbody><TableTr><TableTd>"Wide"</TableTd></TableTr></TableTbody></Table></TableScrollContainer></div>
                <div style="width:390px"><ResourcesWeekView default_date=schedule_day events=appointments[2..3].to_vec()
                    resources=vec![ScheduleResourceData::new("2","Room 2")] groups=vec![ScheduleResourceGroup::new("Team",["2"])]
                    start_time="09:00:00" end_time="14:00:00" slot_label_format="hh:mm A"
                    options=ScheduleOptions{
                        callbacks:ScheduleCallbacks{get_current_time:Some(Callback::new(move|_|at("10:20"))),..Default::default()},
                        ..Default::default()
                    }/></div>
                <div data-resize-month="" style="width:390px">
                    <ResourcesMonthView default_date=schedule_day events=month_events
                        resources=vec![ScheduleResourceData::new("1","Room 1"),ScheduleResourceData::new("2","Room 2")]
                        with_event_resize=true on_event_resize=Callback::new(move |p: SchedulePlacement| {
                            month_events.update(|events| events[0] = p.candidate)
                        })/>
                </div>
                <div><DayView default_date=schedule_day events=appointments start_time="09:00:00" end_time="14:00:00"
                    with_current_time_indicator=true highlight_business_hours=true slot_label_interval=30
                    event_overlap_mode="cascade" with_events_drag_and_drop=true event_drag_interval=5 prevent_event_overlap=true
                    with_event_resize=true event_resize_interval=15 on_event_resize=Callback::new(|_|{})
                    on_event_drop=Callback::new(|_|{}) options=ScheduleOptions{
                        callbacks:ScheduleCallbacks{get_current_time:Some(Callback::new(move|_|date(2024,3,22).and_hms_opt(10,20,0).unwrap())),..Default::default()},
                        ..Default::default()
                    }/></div>
                <div style="width:390px"><MobileMonthView default_date=schedule_day with_week_numbers=true with_weekend_days=false/></div>
                <div><ButtonGroup>
                    <Button color="white" auto_contrast=true>"Save"</Button>
                    <ButtonGroupSection size="lg" color="red" variant="light">"or"</ButtonGroupSection>
                    <Button color="hsl(60, 100%, 80%)" auto_contrast=true>"Cancel"</Button>
                </ButtonGroup></div>
                <div><List icon=||"+" with_padding=true><ListItem><Text color="blue" font_size="sm">"Details"</Text></ListItem></List></div>
                <div><MantineThemeProvider theme>
                    <MantineThemeProvider theme=nested_theme><Center><Button color="yellow">"Yes"</Button></Center></MantineThemeProvider>
                </MantineThemeProvider></div>
            </main>
            <aside id="actions">
                <button id="gallery-open" on:click=move|_|gallery.open(vec![
                    LightboxItem::image(picture,"First").caption("One"),
                    LightboxItem::image(picture,"Second").caption("Two"),
                    LightboxItem{media:LightboxMedia::Custom(Callback::new(move|_|view!{<input aria-label="Notes"/>}.into_any())),..Default::default()}
                ],0)>"Open gallery"</button>
                <LightboxProviderComponent store=gallery with_thumbnails=true with_zoom=true with_download=true transition_duration=0/>
                <button id="open-search" on:click=move|_|palette.open()>"Search"</button>
                <span id="command">{move||command.get()}</span>
                <Spotlight store=palette actions=vec![
                    SpotlightEntry{label:"Home".into(),description:"Find notes".into(),..Default::default()},
                    SpotlightEntry{label:"Notes".into(),keywords:vec!["memo".into()],group:"Pages".into(),on_trigger:Some(Callback::new(move|_|command.set("notes"))),..Default::default()},
                    SpotlightEntry{label:"Files".into(),group:"Pages".into(),..Default::default()}
                ] highlight_query=true duration=0/>
                <button id="queue-notices" on:click=move|_|{
                    notices.show(NotificationData{id:"notice1".into(),message:"waiting".into(),..Default::default()});
                    notices.show(NotificationData{id:"notice2".into(),message:"important".into(),priority:1,..Default::default()});
                    notices.show(NotificationData{id:"notice1".into(),message:"duplicate".into(),priority:2,..Default::default()});
                }>"Queue"</button>
                <button id="edit-notice" on:click=move|_|notices.update("notice1",|n|n.message="updated".into())>"Update"</button>
                <button id="short-notice" on:click=move|_|{
                    notices.show(NotificationData{message:"timeout".into(),auto_close:Some(170),with_auto_close_progress:Some(true),..Default::default()});
                }>"Short"</button>
                <ModalsProvider store=manager>
                    <button id="confirm-modal" on:click=move|_|{
                        manager.open_confirm(ModalOptions::new("Remove",||"Proceed?"),ConfirmOptions{on_confirm:Some(confirm),on_cancel:Some(cancel),..Default::default()});
                    }>"Show confirmation"</button>
                    <span id="decision">{move||decision.get()}</span>
                </ModalsProvider>
                <button on:click=move|_|dialogs.open("parent")>"First modal"</button>
                <ModalStack>
                    <ModalRoot opened=dialogs.opened("parent") stack_id="parent" on_close=dialogs.on_close("parent") duration=0>
                        <ModalOverlay/>
                        <ModalContent><ModalHeader><ModalTitle>"Tasks"</ModalTitle><ModalCloseButton/></ModalHeader>
                            <ModalBody><button on:click=move|_|dialogs.open("child")>"Second modal"</button></ModalBody></ModalContent>
                    </ModalRoot>
                    <Modal opened=dialogs.opened("child") stack_id="child" on_close=dialogs.on_close("child") title="Details" duration=0>"More"</Modal>
                </ModalStack>
                <Menubar>
                    <MenubarMenu>
                        <MenubarTarget>"File"</MenubarTarget>
                        <MenubarDropdown><MenuSub><MenuSubTarget><MenuSubItem>"Open"</MenuSubItem></MenuSubTarget>
                            <MenuSubDropdown><MenuItem>"Recent"</MenuItem></MenuSubDropdown>
                        </MenuSub></MenubarDropdown>
                    </MenubarMenu>
                    <MenubarMenu><MenubarTarget>"Edit"</MenubarTarget>
                        <MenubarDropdown><MenuCheckboxGroup><MenuCheckboxItem value="on">"Option"</MenuCheckboxItem></MenuCheckboxGroup></MenubarDropdown>
                    </MenubarMenu>
                </Menubar>
                <Menu><MenuContextMenu><button id="custom-context">"Context"</button></MenuContextMenu>
                    <MenuDropdown><MenuItem>"Command"</MenuItem></MenuDropdown></Menu>
            </aside>
            <Drawer opened=drawer on_close=Callback::new(move|_|drawer.set(false)) title="Dialog" duration=0>
                "Dialog content"
            </Drawer>
        </MantineProvider>
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(|| view! { <Examples/> });
}

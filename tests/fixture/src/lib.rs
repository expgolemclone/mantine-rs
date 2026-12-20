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
                <div><PasswordInput label="Secret"/></div>
                <div><NativeSelect label="Pick" data=choices(["One","Two"])/></div>
                <div><Tree data controller=TreeController::new() select_on_click=true level_offset="md" attr:aria-label="Tree"/></div>
                <div><Progress value=42.0 size="sm"/></div>
                <div><Loader kind="dots"/></div>
                <div><Paper with_border=true padding="md" radius="md">"Card"</Paper></div>
                <div><RingProgress sections=vec![RingSection::new(30.,"blue")]/></div>
                <div><SemiCircleProgress value=40.0/></div>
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
                <div><Divider label="Or"/></div>
                <div><Center>"Middle"</Center></div>
                <div><Container size="sm">"Pane"</Container></div>
                <div><SimpleGrid cols=2><div>"1"</div><div>"2"</div></SimpleGrid></div>
                <div><Grid><GridCol span=4>"1"</GridCol><GridCol span=8>"2"</GridCol></Grid></div>
                <div><Checkbox label="React" description="Info" default_checked=true/></div>
                <div><Radio label="Radio" color="red" size="md" default_checked=true/></div>
                <div><Switch label="Switch" on_label="1" off_label="0" size="md" default_checked=true/></div>
                <div><Chip default_checked=true>"Chip"</Chip></div>
                <div><Fieldset legend="Field">"Body"</Fieldset></div>
                <div><SegmentedControl data=choices(["A","B","C"])/></div>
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
                <div><Slider default_value=30.0 marks=vec![SliderMark::new(20.,"a")]/></div>
                <div><RangeSlider default_value=[10.,70.]/></div>
                <div><AngleSlider default_value=45.0/></div>
                <div><CompareSlider before=||"Left" after=||"Right"/></div>
                <div><Rating default_value=1.0 count=3/></div>
                <div><Select data=choices(["A","B"]) default_value="B" label="Pick one"/></div>
                <div><MultiSelect data=choices(["A","B"]) default_value=vec!["B".to_string()]/></div>
                <div><Autocomplete data=choices(["A","B"]) placeholder="Type here"/></div>
                <div><TagsInput label="Tags"/></div>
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
            </main>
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

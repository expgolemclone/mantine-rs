import React from 'react';
import { createRoot } from 'react-dom/client';
import { flushSync } from 'react-dom';
import * as M from '@mantine/core';
import { AgendaView, CurrentTimeIndicator, ScheduleEvent, MoreEvents, ScheduleBackgroundEvent, ScheduleHeader, DayView, MobileMonthView, MonthView, WeekView, YearView, Schedule, ResourcesDayView, ResourcesWeekView, ResourcesMonthView, ResourcesSchedule } from '@mantine/schedule';
import { DatesProvider, Day, PickerControl, CalendarHeader, Month, MonthsList, QuartersList, YearsList, MiniCalendar, Calendar, DatePicker, WeekPicker, MonthPicker, QuarterPicker, YearPicker, TimeValue, TimeInput, TimeGrid, TimePicker, MaskedDateInput, DatePickerInput, MonthPickerInput, QuarterPickerInput, YearPickerInput, WeekPickerInput, DateInput, InlineDateTimePicker, DateTimePicker } from '@mantine/dates';
import { CodeHighlight, InlineCodeHighlight, CodeHighlightTabs, Diff, JsonViewer } from '@mantine/code-highlight';
import { EmojiPicker, EmojiPickerInput } from '@mantine/emoji';
import { Notifications } from '@mantine/notifications';
import { NavigationProgress } from '@mantine/nprogress';
import { Dropzone } from '@mantine/dropzone';
import { Carousel } from '@mantine/carousel';

const folders = [{ value: 'branch', label: 'Animals', children: [{ value: 'leaf', label: 'Lynx' }, { value: 'second', label: 'Owl' }] }];
const emojis={categories:[{id:"nature",label:"Nature",emojis:["cat","dog"]}],emojis:{cat:{id:"cat",emoji:"🐈",name:"Cat",keywords:["feline"]},dog:{id:"dog",emoji:"🐕",name:"Dog",keywords:["hound"]}}};
const scheduleDay='2024-02-14';
const appointments=[
  {id:'a',title:'Review',color:'blue',start:'2024-02-14 10:00:00',end:'2024-02-14 11:30:00',resourceId:'1'},
  {id:'b',title:'Design',color:'green',start:'2024-02-14 10:30:00',end:'2024-02-14 11:45:00',resourceId:'1'},
  {id:'c',title:'Workshop',color:'red',start:'2024-02-14 00:00:00',end:'2024-02-15 00:00:00',resourceId:'2'},
  {id:'d',title:'Busy',color:'blue',start:'2024-02-14 10:00:00',end:'2024-02-14 11:30:00',display:'background',resourceId:'2'},
];
function ResizableMonth() {
  const [events, setEvents] = React.useState([appointments[0], appointments[3]]);
  return <ResourcesMonthView date={scheduleDay} events={events}
    resources={[{id:'1',label:'Room 1'},{id:'2',label:'Room 2'}]} withEventResize
    onEventResize={({ newStart, newEnd }) => setEvents([{ ...events[0], start: newStart, end: newEnd }, events[1]])}/>;
}
const data = [
  { value: 'a', label: 'Folder', children: [{ value: 'b', label: 'First' }, { value: 'c', label: 'Second' }] },
  { value: 'd', label: 'Other' },
];
export function reference(element, scheme) {
  const root = createRoot(element);
  flushSync(() => root.render(
    <M.MantineProvider forceColorScheme={scheme} withCssVariables={false} withGlobalClasses={false}>
      <div><M.Button>Action</M.Button></div>
      <div><M.Button color="red" variant="subtle" size="md" radius="xl" leftSection="L">Action</M.Button></div>
      <div><M.Button variant="outline" color="teal" size="compact-sm" disabled>Locked</M.Button></div>
      <div><M.ActionIcon variant="subtle" size="xl" aria-label="Open">+</M.ActionIcon></div>
      <div><M.CloseButton aria-label="Close"/></div>
      <div><M.Toggle>Toggle</M.Toggle></div>
      <div><M.TextInput size="md" type="search" leftSection="?" placeholder="Search" label="Query"/></div>
      <div><M.TextInput label="Field" required description="Help" error="Error"/></div>
      <div><M.Textarea rows={3} label="Bio"/></div>
      <div><M.PasswordInput label="Secret" radius="xl"/></div>
      <div><M.PasswordInput label="Key" rightSection="!" error="Required" leftSection="#"/></div>
      <div><M.NativeSelect label="Pick" data={['One','Two']} error="Invalid" styles={{wrapper:{width:188},input:{fontWeight:600}}}/></div>
      <div><M.Tree data={data} selectOnClick levelOffset="md" aria-label="Tree"/></div>
      <div><M.Progress value={42} size="sm"/></div>
      <div><M.Loader type="dots"/></div>
      <div><M.Paper withBorder p="md" radius="md">Card</M.Paper></div>
      <div><M.Progress.Root size="xl" autoContrast styles={{section:{borderRadius:4},label:{fontSize:12}}}>
        <M.Progress.Section value={56} color="yellow"><M.Progress.Label>56%</M.Progress.Label></M.Progress.Section>
      </M.Progress.Root></div>
      <div><M.RingProgress sections={[{ value: 30, color:'blue' }]}/></div>
      <div><M.RingProgress size={150} thickness={6} roundCaps startAngle={135}
        sections={[{value:15,color:'blue'}, {value:25,color:'red'}, {value:40,color:'green'}]}/></div>
      <div><M.SemiCircleProgress value={40}/></div>
      <div><M.SemiCircleProgress value={0} label="0%" orientation="down" fillDirection="right-to-left"/></div>
      <div><M.Burger opened aria-label="Menu"/></div>
      <div><M.Anchor href="#">Link</M.Anchor></div>
      <div><M.Text size="sm" inline>Text</M.Text></div>
      <div><M.Title order={3}>Heading</M.Title></div>
      <div><M.Code block>let i = 0;</M.Code></div>
      <div><M.Kbd>Ctrl</M.Kbd></div>
      <div><M.Blockquote cite="Author">Quote</M.Blockquote></div>
      <div><M.Mark>Key</M.Mark></div>
      <div><M.List><M.ListItem>Item</M.ListItem></M.List></div>
      <div><M.Typography>Body</M.Typography></div>
      <div><M.Highlight highlight="lo">Hello there</M.Highlight></div>
      <div><M.Badge color="cyan" variant="light">Word</M.Badge></div>
      <div><M.ThemeIcon>x</M.ThemeIcon></div>
      <div><M.Avatar name="Ben White"/></div>
      <div><M.Indicator label="3">Test</M.Indicator></div>
      <div><M.Pill>Red</M.Pill></div>
      <div><M.Card padding="md"><M.CardSection>Inside</M.CardSection></M.Card></div>
      <div><M.Alert title="Title">Body</M.Alert></div>
      <div><M.Notification title="Title" withCloseButton={false}>Message</M.Notification></div>
      <div><M.Skeleton height="48px"/></div>
      <div><M.Table striped withTableBorder><M.TableThead><M.TableTr><M.TableTh>Key</M.TableTh></M.TableTr></M.TableThead><M.TableTbody><M.TableTr><M.TableTd>Value</M.TableTd></M.TableTr></M.TableTbody></M.Table></div>
      <div><M.DataList><M.DataListItem><M.DataListItemLabel>Key</M.DataListItemLabel><M.DataListItemValue>Value</M.DataListItemValue></M.DataListItem></M.DataList></div>
      <div><M.Group gap="xs" grow><span>One</span><span>Two</span></M.Group></div>
      <div><M.Stack gap="md"><div>a</div><div>b</div></M.Stack></div>
      <div><M.Flex gap="sm" align="center"><span>One</span><span>Two</span></M.Flex></div>
      <div><M.Space h="md"/></div>
      <div><M.Divider label="Or" styles={{label:{opacity:0.85,color:'var(--mantine-color-bright)'}}}/></div>
      <div data-autosize-test><M.Textarea label="Message" autosize minRows={5} maxRows={10}/></div>
      <div><M.Textarea autosize placeholder="Short"/></div>
      <div><div style={{height:80,position:"relative"}}><M.Overlay color="#123456" opacity={0.65} backgroundOpacity={0.4}/></div></div>
      <div><M.Button variant="gradient">Start</M.Button></div>
      <div><M.Center>Middle</M.Center></div>
      <div><M.Container size="sm">Pane</M.Container></div>
      <div><M.SimpleGrid cols={2}><div>1</div><div>2</div></M.SimpleGrid></div>
      <div><M.Grid><M.GridCol span={4}>1</M.GridCol><M.GridCol span={8}>2</M.GridCol></M.Grid></div>
      <div><M.Checkbox label="React" description="Info" defaultChecked/></div>
      <div><M.Checkbox label="Select all" indeterminate size="lg" description="Some selected" error="Select every item" styles={{label:{fontWeight:700}}}/></div>
      <div><M.Radio label="Radio" color="red" size="md" defaultChecked/></div>
      <div><M.Switch label="Switch" onLabel="1" offLabel="0" size="md" defaultChecked/></div>
      <div><M.Chip defaultChecked>Chip</M.Chip></div>
      <div><M.Fieldset legend="Field">Body</M.Fieldset></div>
      <div><M.SegmentedControl data={['A','B','C']} styles={{root:{border:'1px solid transparent'}}}/></div>
      <div><M.CheckboxCard checked><M.CheckboxIndicator/></M.CheckboxCard></div>
      <div><M.Tabs defaultValue="a" keepMounted><M.TabsList><M.TabsTab value="a">One</M.TabsTab><M.TabsTab value="b">Two</M.TabsTab></M.TabsList><M.TabsPanel value="a">Panel A</M.TabsPanel><M.TabsPanel value="b">Panel B</M.TabsPanel></M.Tabs></div>
      <div><M.Accordion variant="separated" defaultValue="a"><M.AccordionItem value="a"><M.AccordionControl>One</M.AccordionControl><M.AccordionPanel>Text</M.AccordionPanel></M.AccordionItem></M.Accordion></div>
      <div><M.NavLink active label="Link" href="#" description="Desc"/></div>
      <div><M.Spoiler showLabel="More" hideLabel="Less">content</M.Spoiler></div>
      <div><M.Pagination total={9} defaultValue={3}/></div>
      <div><M.Timeline active={0}><M.TimelineItem title="Download">Today</M.TimelineItem><M.TimelineItem title="Next">Tomorrow</M.TimelineItem></M.Timeline></div>
      <div><M.Toolbar><M.ToolbarGroup><M.ToolbarToggle>B</M.ToolbarToggle></M.ToolbarGroup><M.ToolbarDivider/></M.Toolbar></div>
      <div><M.Stepper active={1}><M.StepperStep label="One" description="First">A</M.StepperStep><M.StepperStep label="Two">B</M.StepperStep><M.StepperStep label="Three">C</M.StepperStep></M.Stepper></div>
      <div><M.NumberInput label="Number" defaultValue={42}/></div>
      <div><M.Stat label="Profit" value={45} diff={20}/></div>
      <div><M.RollingNumber value={123}/></div>
      <div><M.Slider defaultValue={30} marks={[{value:20,label:'a'}]} styles={{
        track: { height: 6 }, bar: { backgroundColor: 'teal' }, markLabel: { fontWeight: 700 },
      }}/></div>
      <div><M.RangeSlider defaultValue={[10,70]}/></div>
      <div><M.AngleSlider defaultValue={45} styles={{ label: { fontSize: 11 } }}/></div>
      <div><M.CompareSlider before="Left" after="Right" defaultPosition={32.5} transition={120}
        styles={{ root: { height: 96 }, divider: { opacity: 0.75 }, handle: { borderRadius: 4 } }}/></div>
      <div><M.Rating defaultValue={1} count={3}/></div>
      <div><M.Select data={['A','B']} defaultValue="B" label="Pick one" styles={{input:{borderRadius:15}}}/></div>
      <div><M.Select label="City" size="md" data={[
        {group:'Europe',items:[{value:'par',label:'Paris'},{value:'rom',label:'Rome'},{value:'osl',label:'Oslo',disabled:true}]},
        {group:'Asia',items:[{value:'tyo',label:'Tokyo'}]},
      ]} defaultValue="rom" name="city" searchable clearable withAlignedLabels maxDropdownHeight={100}/></div>
      <div><M.MultiSelect styles={{pill:{fontWeight:700}}} data={[{value:'a',label:'Able'},{value:'b',label:'Baker',disabled:true}]}
        defaultValue={['b']} placeholder="Choose" clearable/></div>
      <div><M.Autocomplete data={[{value:'r',label:'Rust'},{value:'j',label:'Java'}]} placeholder="Type here" clearable/></div>
      <div><M.TagsInput label="Tags"/></div>
      <div><M.MultiSelect data={['A','B']} defaultValue={['B']}/></div>
      <div><M.FileInput label="Upload" placeholder="Choose"/></div>
      <div><M.MaskInput label="Code" mask="99-AAA"/></div>
      <div><M.PinInput length={4} defaultValue="123"/></div>
      <div><M.PhoneInput label="Phone" defaultCountry="us"/></div>
      <div><M.ColorSwatch color="#aabbcc" size={22}/></div>
      <div><M.HueSlider value={120}/></div>
      <div><M.AlphaSlider color="red" value={0.4}/></div>
      <div><M.ColorWheel defaultValue={48}/></div>
      <div><M.ColorPicker format="hexa" defaultValue="#228be6" swatches={['#f00','#0f0']}/></div>
      <div><M.ColorInput label="Color" defaultValue="#228be6"/></div>
      <div><Carousel withIndicators><Carousel.Slide>One</Carousel.Slide><Carousel.Slide>Two</Carousel.Slide><Carousel.Slide>Three</Carousel.Slide></Carousel></div>
      <div data-scroll-test=""><M.ScrollArea h={80} type="auto"><div style={{height:280}}>Test</div></M.ScrollArea></div>
      <div><M.ScrollArea.Autosize mah={80}>Small</M.ScrollArea.Autosize></div>
      <div><M.Scroller>Content</M.Scroller></div>
      <div><M.Marquee repeat={2}>Sample</M.Marquee></div>
      <div><M.Tilt withGlare><M.Tilt.Layer>Layer</M.Tilt.Layer></M.Tilt></div>
      <div><M.OverflowList data={["One","Two","Three"]} maxVisibleItems={2} renderItem={v=><span>{v}</span>} renderOverflow={v=><button>{v.length}</button>}/></div>
      <div><M.Splitter><M.Splitter.Pane defaultSize={40} min={20}>Left</M.Splitter.Pane><M.Splitter.Pane defaultSize={60}>Right</M.Splitter.Pane></M.Splitter></div>
      <div><M.FloatingWindow withinPortal={false} dimensions={{initialWidth:200,initialHeight:80}} withBorder>Window<M.FloatingWindow.ResizeHandle/></M.FloatingWindow></div>
      <div><M.TreeSelect data={folders} label="Folder" defaultValue="leaf" error="Choose another" styles={{input:{fontWeight:700}}}/></div>
      <div><M.Cascader data={folders} label="Destination"/></div>
      <div><M.Mentions label="Chat" defaultValue="Hello @[Ada](1)" name="chat"><M.Mention trigger="@" data={[{id:"1",display:"Ada"},{id:"2",display:"Alice"}]}/></M.Mentions></div>
      <div><M.Mentions singleLine placeholder="Write here"/></div>
      <div><M.Button>Start</M.Button><M.Tour active={false} withinPortal={false}><M.Tour.Step title="Welcome">First step</M.Tour.Step><M.Tour.Step title="Finish" target="#react .mantine-Toggle-root">Last step</M.Tour.Step></M.Tour></div>
      <div><M.Persona name="Ada Byron" secondaryText="Writer" presence="available"/></div>
      <div><M.EmptyState title="Empty" description="Note" icon="!"><M.EmptyState.Actions>Actions</M.EmptyState.Actions></M.EmptyState></div>
      <div><M.InputLabel required size="md">Subject</M.InputLabel><M.InputDescription>Note</M.InputDescription><M.InputError size="sm">Oops</M.InputError><M.InputSuccess>Great</M.InputSuccess><M.InputPlaceholder>Hint</M.InputPlaceholder><M.InputClearButton/></div>
      <div><M.Toolbar><M.Toolbar.ToggleGroup type="single"><M.Toolbar.ToggleItem value="a">A</M.Toolbar.ToggleItem><M.Toolbar.ToggleItem value="b">B</M.Toolbar.ToggleItem></M.Toolbar.ToggleGroup></M.Toolbar></div>
      <div><NavigationProgress withinPortal={false} initialProgress={30} stepInterval={150}/><button>Start progress</button><button>Complete</button></div>
      <div><Dropzone accept={['image/png']} maxSize={3} onDrop={() => {}}><Dropzone.Idle>Choose</Dropzone.Idle><Dropzone.Accept>Drop</Dropzone.Accept><Dropzone.Reject>Reject</Dropzone.Reject></Dropzone><span/></div>
      <div><Notifications withinPortal={false} limit={1} autoClose={false} transitionDuration={0}/></div>
      <div><EmojiPicker data={emojis}/></div>
      <div><EmojiPickerInput data={emojis} label="Emoji" placeholder="Pick" clearable/></div>
      <div><CodeHighlight code={"\n  let x = 1;\n  let y = 2;\n"} language="ts" withLineNumbers withBorder withFirstLineIndentation/></div>
      <div><InlineCodeHighlight code=" const x = 5; " language="ts" radius="sm"/></div>
      <div><CodeHighlight code={"\n  let x = 1;\n  let y = 2;\n"} withExpandButton defaultExpanded={false} maxCollapsedHeight={28} withCopyButton={false}/></div>
      <div><CodeHighlightTabs code={[{fileName:"app.rs",language:"rust",code:"fn main() {}"},{fileName:"test.rs",language:"rust",code:"assert!(true);"}]} withCopyButton={false}/></div>
      <div><Diff previousValue={"a\nb\nlet x = 1;\nend\nz"} currentValue={"a\nb\nlet x = 2;\nend\nz"} contextLines={1}/></div>
      <div><Diff previousValue={"hi\nold line"} currentValue={"hi\nnew line\nadded"} mode="split" diffMethod="chars" withLineNumbers={false}/></div>
      <div><JsonViewer value={{title:"box",items:[1,2],opts:{enabled:true}}} withLineNumbers withControls withChevrons/></div>
      <div><JsonViewer value={[true,{key:"text",n:3},null]} rootName="root" withKeyQuotes withTypes withSize withBorder withCopyButton defaultExpandDepth={2}/></div>
      <div><JsonViewer value={{data:[1,2,3,4,5],sample:"A😀Z"}} collapseStringsAfterLength={2} groupArraysAfterLength={2} defaultExpandDepth={2} withCopy/></div>
      <div><Day date="2024-02-11" weekend selected size="md"/></div>
      <div><PickerControl inRange size="lg">2016</PickerControl></div>
      <div><CalendarHeader label="February" previousDisabled size="sm"/></div>
      <div><Month month='2024-02-01' withWeekNumbers hideOutsideDates/></div>
      <div><YearsList decade='2024-02-01' size="md"/></div>
      <div><MonthsList year='2024-02-01' size="md"/></div>
      <div><QuartersList year='2024-02-01' size="md"/></div>
      <div><MiniCalendar defaultDate='2024-02-01' minDate='2024-02-01' numberOfDays={5}/></div>
      <div><Calendar defaultDate='2024-02-01' withNativeLevelSelect yearsSelectRange={[2023,2026]} size="xs"/></div>
      <div><DatePicker defaultDate='2024-02-01' minDate='2024-02-01' maxDate="2024-03-14" defaultValue={["2024-02-08","2024-02-14"]} type="range"/></div>
      <div><WeekPicker defaultDate='2024-02-01' defaultValue="2024-02-12" firstDayOfWeek={1}/></div>
      <div><MonthPicker defaultDate='2024-02-01' defaultValue={["2024-02-01","2024-04-01"]} type="multiple"/></div>
      <div><QuarterPicker defaultDate='2024-02-01' defaultValue="2024-01-01" size="md"/></div>
      <div><YearPicker defaultDate='2024-02-01' defaultValue="2024-01-01" size="xs" minDate="2021-01-01"/></div>
      <div><DatePicker defaultDate='2024-02-01' size="xs" hideWeekdays presets={[{label:"Leap day",value:"2024-02-29"}]}/></div>
      <div><TimeValue value="07:05:02" format="12h" withSeconds/></div>
      <div><TimeInput defaultValue="14:38:45" minTime="08:45:00" maxTime="18:00:00" withSeconds label="Time"/></div>
      <div><TimeGrid data={["08:45","12:00","14:15"]} minTime="09:00" defaultValue="14:15" format="12h" allowDeselect/></div>
      <div><TimePicker defaultValue="15:34:22" withSeconds format="12h" label="Time" withDropdown clearable minutesStep={5}/></div>
      <div><TimePicker defaultValue="05:45" format="12h" label="Start"/></div>
      <div><TimePicker defaultValue="125:30" type="duration" label="Duration"/></div>
      <div><MaskedDateInput label="Date" withTime withSeconds defaultValue="2024-02-29 07:32:10"/></div>
      <div><MaskedDateInput label="Month" withDropdown={false} fieldsOrder={["year","month","day"]}/></div>
      <div><DatePickerInput label="Birthday" clearable name="birthday" defaultValue="2024-02-29"/></div>
      <div><WeekPickerInput label="Week" placeholder="Pick week"/></div>
      <div><MonthPickerInput defaultValue={["2024-03-01","2024-05-01"]} type="multiple"/></div>
      <div><QuarterPickerInput defaultValue="2024-05-01" label="Quarter"/></div>
      <div><YearPickerInput defaultValue={["2023-01-01","2024-01-01"]} type="range" name="annual" clearable/></div>
      <div><DateInput defaultValue="2024-02-10" label="Date" name="d" valueFormat="DD/MM/YYYY"/></div>
      <div><InlineDateTimePicker defaultValue="2024-02-29 13:32:47" withSeconds/></div>
      <div><InlineDateTimePicker type="range" defaultValue={["2024-02-20 07:45:00","2024-02-26 18:30:00"]} fullWidth={false} allowSingleDateInRange/></div>
      <div><DateTimePicker name="meeting" label="Meeting" clearable withSeconds defaultValue="2024-02-25 10:30:05" minDate="2024-02-22 09:00:00"/></div>
      <div><DateTimePicker name="period" placeholder="Pick a period" type="range" defaultTimeValue="08:30" defaultDate="2024-02-15"/></div>
      <div><DatesProvider settings={{consistentWeeks:true}}><DatePicker defaultDate="2024-02-01" numberOfColumns={2} firstDayOfWeek={0} withWeekNumbers size="xs"/></DatesProvider></div>
      <div><MonthPickerInput defaultValue="2024-08-01" dropdownType="modal" label="Month" name="modal-month"/></div>
      <div><TimePicker label="Presets" withDropdown presets={[{label:"Afternoon",values:["13:45","16:30"]}]} closeDropdownOnPresetSelect/></div>
      <div><DateInput name="stamp" label="Stamp" withTime valueFormat="DD/MM/YYYY HH:mm:ss" defaultValue="2024-05-02 15:35:22"/></div>
      <div><MaskedDateInput name="bounds" defaultValue="2024-01-02" minDate="2024-01-01" maxDate="2024-02-29" dateSeparator="." withDropdown={false}/></div>
      <div><DatePickerInput label="Range" name="readonly-range" readOnly clearable defaultValue={["2024-06-02","2024-06-07"]} type="range" labelSeparator="to"/></div>
      <div><WeekPickerInput label="Week" name="weekly" firstDayOfWeek={0} defaultValue="2024-06-02"/></div>
      <div><ScheduleEvent event={appointments[0]} withResize/></div>
      <div><ScheduleEvent event={{...appointments[1],variant:"filled"}} autoSize nowrap size="md" hanging="end" radius="md"/></div>
      <div><ScheduleBackgroundEvent event={appointments[3]} interactive/></div>
      <div><MoreEvents events={appointments.slice(0,3)} moreEventsCount={2}/></div>
      <div><ScheduleHeader><ScheduleHeader.Previous/><ScheduleHeader.Today/><ScheduleHeader.Next/></ScheduleHeader></div>
      <div><ScheduleHeader.ViewSelect value="week"/></div>
      <div><ScheduleHeader.MonthYearSelect yearValue={2024} monthValue={1} startYear={2022} endYear={2026}/></div>
      <div><div style={{height:120,position:"relative"}}><CurrentTimeIndicator getCurrentTime={()=>"2024-02-14 11:30:00"}/></div></div>
      <div><M.Table.ScrollContainer minWidth={700}><M.Table><M.Table.Tbody><M.Table.Tr><M.Table.Td>Wide</M.Table.Td></M.Table.Tr></M.Table.Tbody></M.Table></M.Table.ScrollContainer></div>
      <div style={{width:390}}><ResourcesWeekView date={scheduleDay} events={[appointments[2]]}
        resources={[{id:'2',label:'Room 2'}]} groups={[{label:'Team',resourceIds:['2']}]}
        startTime="09:00:00" endTime="14:00:00" slotLabelFormat="hh:mm A"
        getCurrentTime={() => '2024-02-14 10:20:00'}/></div>
      <div data-resize-month="" style={{width:390}}><ResizableMonth/></div>
      <div><DayView date={scheduleDay} events={appointments} startTime="09:00:00" endTime="14:00:00"
        withCurrentTimeIndicator getCurrentTime={() => '2024-03-22 10:20:00'} highlightBusinessHours slotLabelInterval={30}
        eventOverlapMode="cascade" withEventsDragAndDrop eventDragInterval={5} preventEventOverlap onEventDrop={() => {}}
        withEventResize eventResizeInterval={15} onEventResize={() => {}}/></div>
      <div style={{ width: 390 }}><MobileMonthView date={scheduleDay} withWeekNumbers withWeekendDays={false}/></div>
      <div><M.Button.Group>
        <M.Button color="white" autoContrast>Save</M.Button>
        <M.Button.GroupSection size="lg" color="red" variant="light">or</M.Button.GroupSection>
        <M.Button color="hsl(60, 100%, 80%)" autoContrast>Cancel</M.Button>
      </M.Button.Group></div>
      <div><M.List icon="+" withPadding><M.List.Item><M.Text c="blue" fz="sm">Details</M.Text></M.List.Item></M.List></div>
      <div><M.MantineThemeProvider theme={{autoContrast:true, components:{Center:{styles:{root:{padding:7}}}}}}>
        <M.MantineThemeProvider theme={{components:{Center:{styles:{root:{border:'2px solid red'}}}}}}><M.Center><M.Button color="yellow">Yes</M.Button></M.Center></M.MantineThemeProvider>
      </M.MantineThemeProvider></div>
    </M.MantineProvider>
  ));
}

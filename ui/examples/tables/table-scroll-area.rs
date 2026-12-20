use leptos::prelude::*;
use mantine::*;

#[component]
pub fn TableScrollArea() -> impl IntoView {
    let employees = [
        (
            "Athena Weissnat",
            "Elouise.Prohaska@yahoo.com",
            "Little - Rippin",
        ),
        (
            "Deangelo Runolfsson",
            "Kadin_Trantow87@yahoo.com",
            "Greenfelder - Krajcik",
        ),
        ("Danny Carter", "Marina3@hotmail.com", "Kohler and Sons"),
        (
            "Trace Tremblay PhD",
            "Antonina.Pouros@yahoo.com",
            "Crona, Aufderhar and Senger",
        ),
        ("Derek Dibbert", "Abagail29@hotmail.com", "Gottlieb LLC"),
        (
            "Viola Bernhard",
            "Jamie23@hotmail.com",
            "Funk, Rohan and Kreiger",
        ),
        ("Austin Jacobi", "Genesis42@yahoo.com", "Botsford - Corwin"),
        (
            "Hershel Mosciski",
            "Idella.Stehr28@yahoo.com",
            "Okuneva, Farrell and Kilback",
        ),
        ("Mylene Ebert", "Hildegard17@hotmail.com", "Kirlin and Sons"),
        (
            "Lou Trantow",
            "Hillard.Barrows1@hotmail.com",
            "Parisian - Lemke",
        ),
        (
            "Dariana Weimann",
            "Colleen80@gmail.com",
            "Schowalter - Donnelly",
        ),
        (
            "Dr. Christy Herman",
            "Lilyan98@gmail.com",
            "VonRueden - Labadie",
        ),
        (
            "Katelin Schuster",
            "Erich_Brekke76@gmail.com",
            "Jacobson - Smitham",
        ),
        ("Melyna Macejkovic", "Kylee4@yahoo.com", "Schuster LLC"),
        (
            "Pinkie Rice",
            "Fiona.Kutch@hotmail.com",
            "Wolf, Trantow and Zulauf",
        ),
        ("Brain Kreiger", "Rico98@hotmail.com", "Lueilwitz Group"),
        (
            "Myrtice McGlynn",
            "Julius_Tremblay29@hotmail.com",
            "Feest, Beahan and Johnston",
        ),
        (
            "Chester Carter PhD",
            "Jensen_McKenzie@hotmail.com",
            "Gaylord - Labadie",
        ),
        (
            "Mrs. Ericka Bahringer",
            "Lisandro56@hotmail.com",
            "Conn and Sons",
        ),
        (
            "Korbin Buckridge Sr.",
            "Leatha9@yahoo.com",
            "Mraz, Rolfson and Predovic",
        ),
        (
            "Dr. Daisy Becker",
            "Keaton_Sanford27@gmail.com",
            "Carter - Mueller",
        ),
        ("Derrick Buckridge Sr.", "Kay83@yahoo.com", "O'Reilly LLC"),
        (
            "Ernie Hickle",
            "Americo.Leffler89@gmail.com",
            "Terry, O'Reilly and Farrell",
        ),
        (
            "Jewell Littel",
            "Hester.Hettinger9@hotmail.com",
            "O'Connell Group",
        ),
        ("Cyrus Howell", "Rick0@gmail.com", "Windler, Yost and Fadel"),
        ("Dr. Orie Jast", "Anna56@hotmail.com", "Hilll - Pacocha"),
        ("Luisa Murphy", "Christine32@yahoo.com", "Turner and Sons"),
        ("Lea Witting", "Ford_Kovacek4@yahoo.com", "Hodkiewicz Inc"),
        ("Kelli Runolfsson", "Dimitri87@yahoo.com", "Feest - O'Hara"),
        (
            "Brook Gaylord",
            "Immanuel77@gmail.com",
            "Conn, Huel and Nader",
        ),
    ];
    let scrolled = RwSignal::new(false);
    view! {
        <div
            style="height:300px;overflow:auto"
            on:scroll=move |event| {
                scrolled.set(event_target::<web_sys::HtmlElement>(&event).scroll_top() != 0)
            }
        >
            <Table styles=Styles::default()
                .style("table", "min-width:700px")
                .class("thead", "table-scroll-area-header")>
                <TableThead attr:data-scrolled=move || scrolled.get().then_some("")>
                    <TableTr>
                        <TableTh>"Name"</TableTh>
                        <TableTh>"Email"</TableTh>
                        <TableTh>"Company"</TableTh>
                    </TableTr>
                </TableThead>
                <TableTbody>
                    {employees
                        .into_iter()
                        .map(|(name, email, company)| {
                            view! {
                                <TableTr>
                                    <TableTd>{name}</TableTd>
                                    <TableTd>{email}</TableTd>
                                    <TableTd>{company}</TableTd>
                                </TableTr>
                            }
                        })
                        .collect_view()}
                </TableTbody>
            </Table>
        </div>
    }
}

use cursive::{
    align::HAlign,
    theme::Theme,
    view::{Nameable, Resizable},
    views::{Button, Dialog, EditView, LinearLayout, TextView},
};

use crate::{cli, config};

pub fn run_tui() -> Result<(), Box<dyn std::error::Error>> {
    let mut siv = cursive::default();
    siv.add_global_callback('q', |s| {
        s.quit();
    });
    siv.add_global_callback('n', |s| {
        s.add_layer(
            Dialog::new()
                .title("Add New Source")
                .content(
                    LinearLayout::vertical()
                        .child(TextView::new("Source Name"))
                        .child(EditView::new().with_name("source_name"))
                        .child(TextView::new("Source URL"))
                        .child(EditView::new().with_name("source_url")),
                )
                .button("Cancel", |s| {
                    s.pop_layer();
                })
                .button("Submit", |s| {
                    // @TODO Add source
                    let source_url =
                        s.call_on_name("source_url", |view: &mut EditView| view.get_content());
                    if source_url.is_none() || source_url.clone().unwrap().is_empty() {
                        s.add_layer(
                            Dialog::around(TextView::new("Url may not be empty!"))
                                .title("INPUT ERROR")
                                .button("Ok", |s| {
                                    s.pop_layer();
                                }),
                        );
                        return;
                    }
                    let source_url = source_url.unwrap().to_string();
                    let source_name =
                        s.call_on_name("source_name", |view: &mut EditView| view.get_content());
                    let source_name_str: String = match source_name {
                        Some(name) => name.to_string(),
                        None => source_url.clone(),
                    };

                    cli::add_source(&Some(source_url), &Some(source_name_str))
                        .expect("Error adding source :(");
                    s.pop_layer();
                }),
        );
    });
    // let mut select_view = SelectView::new().h_align(HAlign::Center);
    let sources_list = config::sources::read_sources()?;
    //
    let mut linear_layout = LinearLayout::vertical();
    for (name, source) in sources_list.sources {
        linear_layout.add_child(
            LinearLayout::horizontal()
                .child(TextView::new(name).fixed_width(10))
                .child(TextView::new(source.url.to_string()).fixed_width(100))
                .child(
                    TextView::new(source.indexed_str())
                        .h_align(HAlign::Right)
                        .fixed_width(4),
                )
                .child(TextView::new("  "))
                .child(Button::new("Open", |_s| {})),
        );
    }

    siv.add_layer(
        LinearLayout::vertical()
            .child(TextView::new(
                "Aloha, This is DvDocs, press 'n' to add a source, press q to quit",
            ))
            .child(linear_layout),
    );
    siv.set_theme(Theme::terminal_default());
    siv.run();
    Ok(())
}

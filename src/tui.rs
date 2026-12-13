use cursive::{
    align::HAlign,
    event::Key,
    reexports::log,
    theme::Theme,
    view::{Nameable, Resizable, ScrollStrategy},
    views::{Button, Dialog, EditView, LinearLayout, Panel, ScrollView, TextView},
};
use cursive_hjkl::HjklToDirectionWrapperView;

use crate::{cli, config, index};

pub fn run_tui() -> Result<(), Box<dyn std::error::Error>> {
    let mut siv = cursive::default();
    cursive::logger::init();
    siv.add_global_callback('q', |s| {
        s.quit();
    });
    siv.add_global_callback(Key::Esc, |s| {
        if s.screen().len() > 1 {
            s.pop_layer();
        } else {
            s.quit();
        }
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
                    refresh_main_view(s);
                }),
        );
    });
    siv.add_layer(make_main_view()?);
    siv.set_theme(Theme::terminal_default());
    siv.run();
    Ok(())
}

fn make_main_view() -> Result<
    HjklToDirectionWrapperView<cursive::views::ResizedView<LinearLayout>>,
    Box<dyn std::error::Error + 'static>,
> {
    Ok(HjklToDirectionWrapperView::new(
        LinearLayout::vertical()
            .child(TextView::new(
                "Aloha, This is DvDocs, press 'n' to add a source, press q to quit",
            ))
            .child(get_sources_layout()?)
            .full_screen(),
    ))
}

fn get_sources_layout() -> Result<LinearLayout, Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    let mut linear_layout = LinearLayout::vertical();
    let col1_width = 10;
    let col2_width = 70;
    let col3_width = 8;
    // Header
    linear_layout.add_child(
        LinearLayout::horizontal()
            .child(TextView::new("Source").fixed_width(col1_width))
            .child(TextView::new("URL").fixed_width(col2_width))
            .child(
                TextView::new("Indexed?")
                    .h_align(HAlign::Right)
                    .fixed_width(col3_width),
            ),
    );
    // Body
    for (name, source) in sources_list.sources {
        let mut row = LinearLayout::horizontal()
            .child(TextView::new(&name).fixed_width(col1_width))
            .child(TextView::new(source.url.to_string()).fixed_width(col2_width))
            .child(
                TextView::new(source.indexed_str())
                    .h_align(HAlign::Right)
                    .fixed_width(col3_width),
            )
            .child(TextView::new("  "));

        let cloned_name = name.clone();
        if source.is_indexed() {
            row.add_child(Button::new("Open", move |s| {
                s.add_layer(HjklToDirectionWrapperView::new(Panel::new(
                    ScrollView::new(make_source_view(cloned_name.clone())),
                )));
            }))
        } else {
            let cloned_name = name.clone();
            row.add_child(Button::new("Index", move |s| {
                print!("Indexing {cloned_name}, this may take some time");
                let done_sink = s.cb_sink().clone();
                let log_sink = s.cb_sink().clone();
                let cloned_name = cloned_name.clone();
                tokio::spawn(async move {
                    let binding = Some(cloned_name);
                    let cloned_sink = log_sink.clone();
                    let result = cli::index_source_custom_logger(&binding, move |name_arg, url_arg| {
                            //let cloned_sink = cloned_sink.clone();
                            let cloned_name = name_arg.to_string().clone();
                            let url_cloned = url_arg.to_string().clone();
                            cloned_sink.send(
                                Box::new(move |s| {
                                    s.call_on_name("index-log", move |view: &mut TextView| {
                                        view.append(format!("Indexing {cloned_name}: {url_cloned}\n"))
                                    });
                                })
                            ).expect("Hopefully the log sync worked :D");
                    }).await;
                    if result.is_err() {
                        log::error!("Error indexing sources: '{}'", result.err().unwrap())
                    } else {
                        done_sink.send(Box::new(
                            |s| {
                                refresh_main_view(s);
                            }
                        )).expect("IDK why this would be an err... but I guess it was if your seeings this.");
                    }
                });
                let mut scrollview = ScrollView::new(TextView::new("").with_name("index-log"));
                scrollview.set_scroll_strategy(ScrollStrategy::StickToBottom);
                s.add_layer(
                    Panel::new(
                        LinearLayout::vertical()
                            .child(TextView::new(
                                "Indexing, may take some time. Go get your self a coffee    "
                            ))
                            .child(
                                scrollview
                            )
                    )
                );
            }))
        }
        linear_layout.add_child(row);
    }
    Ok(linear_layout)
}

fn refresh_main_view(s: &mut cursive::Cursive) {
    while s.screen().len() > 1 {
        s.pop_layer();
    }
    s.add_layer(make_main_view().unwrap());
}

fn make_source_view(name: String) -> LinearLayout {
    let src_vec = index::list_source_index(name.clone()).expect("Should return something :(");
    let mut linear_layout = LinearLayout::vertical();
    // Add header
    let page_size = 5;
    let source_size = 20;
    let title_size = 30;
    let url_size = 100;
    linear_layout.add_child(
        LinearLayout::horizontal()
            .child(TextView::new("page").fixed_width(page_size))
            .child(TextView::new("source").fixed_width(source_size))
            .child(TextView::new("title").fixed_width(title_size))
            .child(TextView::new("url").fixed_width(url_size)),
    );
    for i in src_vec.iter().rev() {
        let mut h_layout = LinearLayout::horizontal();
        h_layout.add_child(TextView::new(i.page_index.to_string()).fixed_width(page_size));
        h_layout.add_child(TextView::new(i.source.clone()).fixed_width(source_size));
        h_layout.add_child(TextView::new(i.title.clone()).fixed_width(title_size));
        h_layout.add_child(TextView::new(i.url.to_string()).fixed_width(url_size));

        let cloned_src = i.source.clone();
        let cloned_index = i.page_index;

        h_layout.add_child(Button::new("Open", move |_s| {
            cli::open_source(&cloned_src, &Some(cloned_index)).expect("Failed to open source :(");
        }));
        linear_layout.add_child(h_layout);
    }
    linear_layout
}

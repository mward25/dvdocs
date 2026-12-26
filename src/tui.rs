use std::process::Stdio;

use cursive::{
    align::HAlign,
    event::Key,
    reexports::log,
    theme::Theme,
    view::{Nameable, Resizable, ScrollStrategy},
    views::{
        Button, Dialog, EditView, LinearLayout, OnEventView, Panel, ResizedView, ScrollView,
        TextView,
    },
};
use cursive_aligned_view::{Alignable, AlignedView};
use cursive_hjkl::HjklToDirectionWrapperView;
use cursive_syntax_view::SyntaxView;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
};
use tokio_stream::{StreamExt, wrappers::LinesStream};

use crate::{
    cli::{self},
    config, index,
};

pub fn input_view<T>(view: T) -> HjklToDirectionWrapperView<T> {
    HjklToDirectionWrapperView::new(view)
}

pub fn run_tui() -> Result<(), Box<dyn std::error::Error>> {
    let mut siv = cursive::default();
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
        s.add_layer(new_source_dialog());
    });
    siv.add_global_callback('r', |s| {
        s.clear();
    });
    siv.add_layer(make_main_view()?);
    siv.set_theme(Theme::terminal_default());
    siv.run();
    Ok(())
}

fn new_source_dialog() -> Dialog {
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
            let source_url = s.call_on_name("source_url", |view: &mut EditView| view.get_content());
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
        })
}

type MainViewType = HjklToDirectionWrapperView<ResizedView<AlignedView<ScrollView<LinearLayout>>>>;

fn make_main_view() -> Result<MainViewType, Box<dyn std::error::Error + 'static>> {
    Ok(input_view(
        ScrollView::new(
            LinearLayout::vertical()
                .child(TextView::new(
                    "Aloha, This is DvDocs, press 'n' to add a source, press q to quit",
                ))
                .child(get_sources_layout()?),
        )
        .align_center()
        .full_screen(),
    ))
}

fn get_sources_layout() -> Result<OnEventView<LinearLayout>, Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    let mut linear_layout = LinearLayout::vertical();
    let col1_width = 25;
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
                    make_source_view_for_source(cloned_name.clone()),
                )));
            }))
        } else {
            row.add_child(Button::new("Index", move |s| {
                let cloned_name = name.clone();
                index_page(s, cloned_name);
            }))
        }
        linear_layout.add_child(row);
    }
    Ok(OnEventView::new(linear_layout).on_event('/', move |s| {
        add_search_layer(&None, s);
    }))
}
fn clone_source(s: &mut cursive::Cursive, name: String) {
    let done_sink = s.cb_sink().clone();
    let log_sink = s.cb_sink().clone();
    let cloned_name = name.clone();
    tokio::spawn(async move {
        let cloned_sink = log_sink.clone();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["-s", "clone", &cloned_name])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();

        let out = LinesStream::new(BufReader::new(child.stdout.take().unwrap()).lines());
        let err = LinesStream::new(BufReader::new(child.stderr.take().unwrap()).lines());

        let mut merged = out.merge(err);

        let pump = tokio::spawn(async move {
            while let Some(Ok(line)) = merged.next().await {
                cloned_sink
                    .clone()
                    .send(Box::new(move |s| {
                        s.call_on_name("clone-log", |view: &mut TextView| {
                            view.append(format!("clone > {}\n", line));
                        })
                        .expect("Should succeed");
                    }))
                    .expect("Should send");
            }
        });
        let result = child.wait().await;
        pump.await.expect("Shouldn't fail");
        if result.is_err() {
            log::error!("Error indexing sources: '{}'", result.err().unwrap())
        } else {
            done_sink
                .send(Box::new(|s| {
                    refresh_main_view(s);
                }))
                .expect("IDK why this would be an err... but I guess it was if your seeings this.");
        }
    });
    let mut scrollview = ScrollView::new(TextView::new("").with_name("clone-log"));
    scrollview.set_scroll_strategy(ScrollStrategy::StickToBottom);
    s.add_layer(Panel::new(
        LinearLayout::vertical()
            .child(TextView::new(
                format!("Cloning {name}, may take some time. Go get your self a coffee     (NOTE: Log may not update very often. This is normal.)"),
            ))
            .child(scrollview),
    ));
}

fn index_page(s: &mut cursive::Cursive, cloned_name: String) {
    let done_sink = s.cb_sink().clone();
    let log_sink = s.cb_sink().clone();
    let cloned_name = cloned_name.clone();
    tokio::spawn(async move {
        let binding = Some(cloned_name);
        let cloned_sink = log_sink.clone();
        let result = cli::index_source_custom_logger(&binding, move |name_arg, url_arg| {
            let cloned_name = name_arg.to_string().clone();
            let url_cloned = url_arg.to_string().clone();
            cloned_sink
                .send(Box::new(move |s| {
                    s.call_on_name("index-log", move |view: &mut TextView| {
                        view.append(format!("Indexing {cloned_name}: {url_cloned}\n"))
                    });
                }))
                .expect("Hopefully the log sync worked :D");
        })
        .await;
        if result.is_err() {
            log::error!("Error indexing sources: '{}'", result.err().unwrap())
        } else {
            done_sink
                .send(Box::new(|s| {
                    refresh_main_view(s);
                }))
                .expect("IDK why this would be an err... but I guess it was if your seeings this.");
        }
    });
    let mut scrollview = ScrollView::new(TextView::new("").with_name("index-log"));
    scrollview.set_scroll_strategy(ScrollStrategy::StickToBottom);
    s.add_layer(Panel::new(
        LinearLayout::vertical()
            .child(TextView::new(
                "Indexing, may take some time. Go get your self a coffee    ",
            ))
            .child(scrollview),
    ));
}

fn refresh_main_view(s: &mut cursive::Cursive) {
    while s.screen().len() > 1 {
        s.pop_layer();
    }
    s.add_layer(make_main_view().unwrap());
}

fn make_source_view_for_source(name: String) -> OnEventView<LinearLayout> {
    let src_vec = index::list_source_index(&name, Some(20)).expect("Should return something :(");
    // Duplicate for search event clojure capture
    let name2 = name.clone();
    let name3 = name.clone();
    OnEventView::new(
        LinearLayout::vertical()
            .child(TextView::new(
                "Source View, Navigate up & down. Press i to re-index. Press '/' to search.",
            ))
            .child(make_source_view(src_vec)),
    )
    .on_event('i', move |s| {
        index_page(s, name.clone());
    })
    .on_event('c', move |s| {
        clone_source(s, name2.clone());
    })
    .on_event('/', move |s| {
        add_search_layer(&Some(name3.clone()), s);
    })
}

fn add_search_layer(name: &Option<String>, s: &mut cursive::Cursive) {
    let name2 = name.clone();
    s.add_layer(input_view(search_view(name2)));
}

fn search_view(
    name: Option<String>,
) -> cursive::views::ResizedView<Panel<cursive::views::NamedView<LinearLayout>>> {
    Panel::new(
        LinearLayout::vertical()
            .child(TextView::new("Search view"))
            .child(
                EditView::new()
                    .on_edit(move |s, field, _field_size| {
                        s.call_on_name("source_query_layout", |layout: &mut LinearLayout| {
                            let sources_query_idx =
                                layout.find_child_from_name("sources_query_list");
                            if let Some(sources_query_idx) = sources_query_idx {
                                layout.remove_child(sources_query_idx);
                            }

                            layout.add_child(
                                make_source_view(
                                    index::search_source(&name.clone(), field, 20).unwrap(),
                                )
                                .with_name("sources_query_list"),
                            );
                        });
                    })
                    .with_name("source_query"),
            )
            .with_name("source_query_layout"),
    )
    .full_width()
}
fn make_source_view(src_vec: Vec<index::SourceIndex>) -> Panel<ScrollView<LinearLayout>> {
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

        let page_index = i.page_index;

        h_layout.add_child(Button::new("Open", move |s| {
            let cloned_src = cloned_src.clone();
            let cloned_src2 = cloned_src.clone();
            let cloned_src3 = cloned_src.clone();
            let mut view = Dialog::around(TextView::new(format!("Open source {cloned_src}")))
                .button("Inline", add_inline_page(page_index, cloned_src3));
            // Messy inline & double read... oh well... it was quick
            if config::sources::read_sources()
                .expect("Sources list should exist")
                .get_source(cloned_src.as_ref())
                .expect("Should exist")
                .is_offline()
            {
                view = view.button("Offline", move |s| {
                    cli::open_source(&cloned_src2, &Some(cloned_index), false)
                        .expect("Source should open");
                    s.pop_layer();
                });
            }
            view = view.button("Online", move |s| {
                cli::open_source(&cloned_src, &Some(cloned_index), true)
                    .expect("Source should open");
                s.pop_layer();
            });
            s.add_layer(input_view(view));
        }));

        linear_layout.add_child(h_layout);
    }
    Panel::new(ScrollView::new(linear_layout))
}

fn add_inline_page(page_index: u32, cloned_src3: String) -> impl Fn(&mut cursive::Cursive) {
    move |s| {
        let text = cli::render_source_to_str(&cloned_src3, page_index);
        if text.is_err() {
            log::error!("Error! {}", text.as_ref().err().unwrap())
        }
        let text = text.unwrap_or("Error reading. Page may not exist.".to_string());
        s.add_layer(input_view(ScrollView::new(SyntaxView::new(
            text,
            "md".to_owned(),
            None,
        ))));
    }
}
